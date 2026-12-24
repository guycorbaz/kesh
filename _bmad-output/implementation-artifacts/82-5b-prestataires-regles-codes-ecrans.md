# Story 82-5b : Prestataires et règles de rapprochement codés — écrans

Status: done

<!-- Fille de `82-5-prestataires-regles-codes.md` (mère `split`, 2026-12-05, choix C-82-5-1). Les lignes citées valent
     à `4b904e8f6` (branche `epic/82-saisie-recodage`). Ce qui n'existe pas encore se cite par la fiche qui le
     promet. -->

**Epic** : 82 — Saisie assistée et recodage (`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md` ;
conception § 12, ligne TVA-2.5). **Branche** : `story/82-5b-prestataires-regles-codes-ecrans`, partie de
`epic/82-saisie-recodage` **après la fusion de 82-5a**. **Issue** : refs #1605. **Migration** : aucune.

**Modules touchés : deux** — `frontend` (page commune de revue des prestataires, types et constructeurs de corps PayPal,
Stripe, Wise, propositions du rapprochement bancaire, texte de la confirmation d’annulation — validation P6), `kesh-i18n` (catalogues des quatre locales). Aucun fichier Rust de
production (les gardes Rust qui lisent les catalogues ou le manuel sont des tests existants, non modifiés).

## Dépendances

| Story | État au 2026-12-05 | Ce que cette fiche en attend |
|---|---|---|
| **82-5a** — serveur | fiche ouverte (`drafted`) | champ `vat` (`VatProposalView` : `status`, `vatCodeId`, `code`, `label`, `source`, `method`, `taxLine { accountId, amount, computed }`, `explicitChoiceRequired`, `nonDeductibleAmount`, `baseAmount`, **`category`** (catégorie de taux du code, omise sans catégorie) **et `role`** (`VatPayable` | `VatRecoverable`, le rôle du compte de TVA que le plan exige, mêmes valeurs que `details.role` du refus ; omis sans ligne de TVA) *(82-5a, C-82-5-29, validation P5 de 82-5a)* ; `computed` : la TVA est **calculée du montant payé**, non lue d'une pièce ; `explicitChoiceRequired` : `true` ou omis, plan à ligne d'impôt préalable que le serveur n'écrit que sur un `vatCodeId` explicite, C-82-5-22) des propositions de la revue (`fee`, `rule`, `card_group`) et des candidats de règle (AC-7 de sa fiche ; **omis**, jamais `null`, quand rien n'est proposé et pour les candidats de type facture) ; `vatCodeId` à trois états des corps `fee`, `rule`, `card_group` et du `rule` bancaire (AC-5), **toujours omis dans la revue** (la proposition se lit dans `vat`, jamais dans ce champ) ; codes de refus par proposition (AC-6), dont le refus nommé du compte de TVA (décision C-82-0-5 : compte **désigné** dans les réglages de facturation, contrôlé par son rôle — `CONFIGURATION_REQUIRED`, `details { role, reason }`, `reason` parmi `not_configured`, `wrong_role`, `account_unusable` ; code et `details` relus à T0) ; `warnings` des acceptées (AC-8) ; lignes de **frais** et d'écart de change d'un `card_group` **sans code** (C-82-5-12 révisé à sa P1) |
| **81-1b** — écran des codes | **fusionnée** | feature `frontend/src/lib/features/vat-codes/` (types, `listVatCodes(date?)` de `GET /api/v1/vat-codes`, `vat-codes.api.ts:29` ; `codeLabel`, `vat-codes-labels.ts:85`) : la liste des codes actifs du choix ; **employée**, non recopiée |
| **81-1c** — codes lisibles | **fusionnée** | jeu suisse aux codes lisibles (`TVA`, `IPM`, `IPI`…, `JEU_SUISSE`, `crates/kesh-core/src/accounting/vat_codes.rs:431`), `jurisdiction`, `GET /vat-codes?date=` et `atDate` ; les anciens noms (`VN`, `400N`…) n'existent plus : **aucun test ne les écrit** |
| **81-1d** — sélecteur de code | **fusionnée** | `VatCodeSelect.svelte` (`frontend/src/lib/features/vat-codes/`, props `:39-66`, `data-testid` `:261`), `libelleOption` (`vat-code-select.ts:162`), `texteDeValeur` (`:264`) : **le choix du code** (AC-2) et le libellé d'un code (AC-1) |
| **81-5a** — formulaire | fiche ouverte (`drafted`) | ce que 81-5a pose de réutilisable, **relu à T0 et employé, non recopié** : `codeLabel` (libellé d'un code : la valeur de `label` d'un code est une clé `vat-code-std-…` du jeu ou un texte libre, jamais un texte prêt à afficher) ; `showVatCodeField({ carriesCode, hasActiveCode, registration })` (déjà au code, `vat-code-visibility.ts:36`, posé avec 81-5b ; AC-1 de la fiche 81-5a) ; `vat-entry-warnings.ts` (table code → libellé des avertissements `VAT_AMOUNT_DEVIATION`, `VAT_RATE_MISSING_AT_DATE`) ; `vat-refusals.ts` et la garde de `docs/api-external.md` § 10 (`AUTRES_CODES_VAT`, AC-8 de sa fiche) ; `methodLabel` de `vat-settings-labels.ts` (déjà au code, `:84`) — | 
| 81-3 — réglages | fusionnée | rien de plus que la `method` rendue par 82-5a |

## Story

En tant qu'**utilisateur qui revoit les propositions d'un compte PayPal, Stripe ou Wise, ou les propositions de règle
du rapprochement bancaire**,
je veux voir, **avant d'accepter**, le code TVA que Kesh posera et la ligne de TVA qu'il écrira, et pouvoir **choisir un
autre code ou aucun**,
afin que rien ne soit codé sans que je l'aie vu (« un appariement propose, il ne crée jamais »).

## Contexte

- La revue des prestataires est une page commune, `frontend/src/lib/features/provider/ProviderReviewPage.svelte`
  (759 lignes) : tableau des propositions (`:562-603`), colonne « Ce qui sera fait » (`provider-col-action`, `:571`)
  rendue par le snippet `proposalAction` de chaque page (`frontend/src/routes/(app)/reconciliation/paypal/+page.svelte:179-199`,
  `…/stripe/+page.svelte:154`, `…/wise/+page.svelte:109` — ces deux derniers ne reçoivent que `p`, non la clé) ; les corps
  d'acceptation se construisent par `acceptBodies` (`ProviderReviewPage.svelte:99`, appel `:348`), dont les trois
  constructeurs de page (`selectedBodies` de `paypal-review.ts`, `stripeSelectedBodies`, `wiseSelectedBodies`) ne
  prennent aujourd'hui que `(proposals, selected)` — PayPal y ajoute son état local `withdrawalAccounts`
  (`paypal/+page.svelte:78`, remis à zéro par `onReviewLoaded`, `:250`), que la page commune appelle à chaque relecture
  de la revue (`reload()`, `ProviderReviewPage.svelte:250`, `selected = new Set()` puis `onReviewLoaded?.()`, `:266-267`).
  ⚠️ **La page commune ne charge pas les comptes du plan** : chaque page de prestataire les charge (`fetchAccounts`,
  `wise/+page.svelte:58-68`, de même Stripe et PayPal) et les passe à son seul `proposalAction`. Précédent d'un choix **dans la ligne** : le
  compte de destination d'un retrait PayPal (`paypal/+page.svelte:180-195`, `<select>` par proposition).
- Le compte rendu d'acceptation de la page commune (`ProviderReviewPage.svelte:509-526`) ne retient que **le nombre**
  d'acceptées (`report.accepted += res.accepted.length`, `:358`) et la liste des refus, libellés par le `failedLabel`
  de la page (`paypalFailedLabel`, `stripeFailedLabel`, `wiseFailedLabel`), qui délèguent à `providerFailedLabel`
  (`provider-labels.ts:36`) puis, par défaut, à `failedProposalLabel` : un libellé posé dans `failedProposalLabel`
  sert donc les trois prestataires **et** le rapprochement bancaire (`ReconciliationProposals.svelte:1101`).
- Les propositions du rapprochement bancaire : `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte`
  (candidat de règle `:830-853`, corps `rule` `:607-613`, tableau `accounts` chargé `:132`) ; l'acceptation y part d'un
  lot de transactions cochées (`selected` : ensemble d'identifiants de transaction), le candidat de tête seul étant accepté.
- Un code TVA ne se lit jamais tel quel à l'écran : `VatCodeResponse.label` est une clé `vat-code-std-…` du jeu ou un
  texte libre (`crates/kesh-api/src/routes/vat_codes.rs:116-135`) ; le libellé affiché passe par `codeLabel` de la
  feature `vat-codes` (81-1b, employé par 81-5a). `GET /api/v1/vat-codes` est ouvert à tous les rôles
  (`crates/kesh-api/src/lib.rs:1385`, dans `authenticated_routes` ; commentaire `:364`) : le Comptable qui accepte peut
  lire la liste. La désignation des comptes de TVA (`default_vat_payable_account_id`, `default_vat_recoverable_account_id`)
  se règle à l'écran *Administration → Facturation* (`frontend/src/routes/(app)/settings/invoicing/+page.svelte`), par un
  administrateur (`PUT /api/v1/company/invoice-settings`, `admin_routes`, `lib.rs:352`). *Libellé du lieu (validation
  P6, C-82-5-43)* : le chemin du menu, comme 82-1b écrit *Paramètres → TVA* — entrée `nav-invoicing` « Facturation » du
  groupe `nav-administration` « Administration » (`frontend/src/routes/(app)/+layout.svelte:191`, `adminOnly`), page
  titrée « Paramètres — Facturation » (`settings-invoicing-title`, `settings/invoicing/+page.svelte:447`, `:451`) ; c'est
  la forme des messages existants (`failed-proposal-label.ts:570`, `:601`, `:720` ; `error-default-invoice-accounts-unavailable`)
  et du manuel (`facturation.tex:244`). Toutes les phrases neuves de cette fiche (avis, libellés, manuel) l'écrivent ainsi.

## Acceptance Criteria

**AC-1 — La revue des prestataires montre le code proposé.** Pour une proposition `fee`, `rule` ou `card_group` dont
`vat` est présent, la colonne « Ce qui sera fait » ajoute, **sous** le texte actuel, une ligne rendue par le composant
partagé (T2) ; le libellé du code vient de `libelleOption` de 81-1d (`vat-code-select.ts:162`, qui lit `codeLabel` ;
jamais `vat.label` brut, sauf par `codeLabel` quand le code n'est pas dans la liste (première puce) ; liste lue sans date, donc « nom clair (CODE · chiffre posé) » sans taux, C-82-5-46) et la méthode, quand elle est dite,
de `methodLabel` (`vat-settings-labels.ts:84`) :
- **Le code et sa provenance s'écrivent une fois** *(validation PA1, C-82-5-48)* : quand le choix est offert (AC-2), c'est
  le champ du sélecteur qui les dit (« Selon compte : nom (CODE · chiffre) », « Selon compte, équivalent pour la méthode : … »,
  `texteDeValeur`, `vat-code-select.ts:264`) et la ligne **ne répète pas** « TVA : *code — libellé* » : elle commence aux
  montants ; **code absent de la liste** — que le choix soit offert ou non *(validation PA2)* : la liste des codes
  illisible (`[]`, seul cas où une ligne de statut `coded`, `rate_missing` ou `vat_account_missing` est montrée sans
  choix, AC-2), ou un code supprimé entre la lecture de la liste et celle de la revue (le champ du sélecteur dit alors
  « #*id* », `texteDeValeur`, `vat-code-select.ts:274`) —, la ligne porte « TVA : *nom* (*CODE*) » avec le nom de
  `codeLabel({ label: vat.label })` (la clé du jeu résolue, un texte libre tel quel, jamais la valeur brute) et `vat.code`,
  sans chiffre ni provenance (la provenance n'est pas dite dans ce cas dégradé, **aucune clé neuve de provenance**) —
  `libelleOption` ne s'appelle que sur un code de la liste, et `texteDeValeur` n'est pas appelé par la ligne (sur une
  liste vide il ne rend que « #*id* ») ;
- `coded` avec une ligne de TVA (`taxLine` présent, méthode effective) : « dont TVA
  *montant* (compte *numéro nom*) » (précédée, code absent de la liste, de la ligne « TVA : … » ci-dessus) — le numéro et le nom se lisent dans la liste des comptes que chaque page de
  prestataire charge déjà (`accounts`) et **passe à la page commune par une prop neuve `accounts`** (la page commune n'en
  a pas, voir Contexte ; aucune seconde lecture), non dans la réponse ; compte absent de la liste : `#id` (patron de
  `ReconciliationProposals.svelte`, `#${…counterpartyAccountId}`) ; une part non déductible (`nonDeductibleAmount`) : « dont *montant*
  non déductible, porté à la charge » ; la provenance : voir la première puce, un seul lieu *(adaptation à 81-1d,
  validation PA1)* ; **`taxLine.computed`** : la ligne dit que la TVA est « calculée du montant payé » (non lue d'une
  pièce) ; **`explicitChoiceRequired`** (achat : ligne d'impôt préalable) : avis en `role="status"` « TVA déductible calculée
  du montant payé — à comparer à la pièce : elle n'est écrite que si vous choisissez ce code » (AC-2, choix C-82-5-36 ;
  jamais écrite par la seule acceptation) ; **code non offert par le sélecteur** *(validation PA3 : l'invitation
  « choisissez ce code » serait impossible à suivre ; critère unifié en validation PA6)* — le code proposé est **absent de
  la liste `codes` passée au sélecteur** (le critère même de la ligne « TVA : *nom* (*CODE*) », première puce) : liste
  illisible (aucun sélecteur) ou code supprimé entre deux lectures. Un code proposé présent dans `codes` y est toujours
  offert : la proposition du serveur est active et valide pour la méthode (`proposer_code`,
  `crates/kesh-core/src/accounting/vat_lines.rs:239-262` ; ni code saisi ni code d'article n'y entrent, `saisi: None, article: None`,
  `crates/kesh-db/src/repositories/vat_lines.rs:218-220`), et `codes` ne garde que des codes suisses que le serveur
  accepte (AC-2, *Réglages du sélecteur*), si bien qu'aucun filtre d'`optionsDuSelecteur` (`vat-code-select.ts:114-120`)
  ne l'écarte — : le même avis sans l'invitation — « … à
  comparer à la pièce : elle ne sera pas écrite, ce code n'est pas offert ; rechargez la revue » (une clé sœur de celle
  de l'avis, préfixe `provider-vat-`, AC-5 ; une clé littérale par variante) ; **une fois ce code choisi dans le sélecteur** *(validation P5)*, la ligne
  dit « dont TVA déductible *montant* CHF (compte *numéro nom*), calculée du montant payé — à comparer à la pièce », sans
  la mention « n'est écrite que si vous choisissez » (qui deviendrait fausse) ; tant que « Sans code » est le choix effectif, la ligne ne dit pas « dont
  TVA » : elle montre la proposition comme telle (AC-2, « Ce que la ligne montre suit le choix effectif ») ;
- **montants en CHF, devise dite** *(validation P4)* : `baseAmount`, `taxLine.amount` et `nonDeductibleAmount` sont des
  montants **CHF** (82-5a AC-7, C-82-5-27 : une transaction en devise sur une contrepartie en CHF est codée sur le CHF de
  sa ligne, au cours mensuel ; un `card_group` sur `merchant_chf`), alors que la colonne du montant de la page affiche
  la devise de la transaction (`ProviderReviewPage.svelte:591`, `{p.transaction.amount} {p.transaction.currency}`) :
  chaque montant de la ligne porte « CHF », et, **pour un `fee` ou une `rule`** dont `p.transaction.currency` n'est pas
  `CHF`, la ligne ajoute « au cours du mois du paiement » (82-5a : cours mensuel du mois de `payment_date`; aucun cours
  affiché : la vue n'en porte pas) ; **jamais pour un `card_group`** *(validation P5)* : sa base CHF est le montant du
  marchand (`merchantAmount`, `merchant_chf` du jugement `CardGroupJudgement::Valid`, `crates/kesh-api/src/routes/wise.rs:287-289` ; validation P6 : la ligne `:364` citée en P5 est hors sujet), non un cours du
  mois — même quand la ligne principale du groupe n'est pas en CHF ;
- `coded` sans ligne de TVA : le texte dépend de ce que le serveur dit, **sans rien déduire d'autre** :
  `method` = `net_tax_rate` ou `flat_rate` → « TVA comprise, sans ligne de TVA (*méthode*) » ; `method` absente
  (société non assujettie à la date, année non réglée comprise) ou code hors champ → « Sans ligne de TVA » seulement. Le
  texte « TVA comprise » n'est jamais dit d'un code hors champ ni d'une société non assujettie ; le genre du code (hors
  champ : `outside`) se lit dans la liste des codes (AC-2) — liste illisible : « Sans ligne de TVA », le texte prudent ;
- `vat` absent (aucun code proposé) : aucune ligne ajoutée — l'écran d'une société sans défaut ne change pas ;
- `foreign_counterparty`, `kind_not_automated` : « Sans code TVA (*motif*) — à recoder » ;
- `rate_missing` : avis « Aucun taux à cette date pour la catégorie *x* : l'acceptation sera refusée ; choisissez
  « Aucune » ou réglez le taux » — la catégorie se lit dans **`vat.category`** *(validation P5 : 82-5a la porte, C-82-5-29 ;
  plus de lecture de la liste des codes)* et s’affiche par le libellé de catégorie de l’Epic 81 s’il existe (relu à T0), sinon telle quelle *(validation P4)* ;
  `vat.category` omise : l'avis sans catégorie (« Aucun taux à cette date pour ce code : … ») ;
- `vat_account_missing` : avis « Aucun compte de TVA *(TVA due | impôt préalable)* utilisable n'est désigné : l'acceptation
  sera refusée ; choisissez « Aucune », ou un administrateur désigne le compte dans *Administration → Facturation* » (décision
  C-82-0-5 : le compte est celui des réglages de facturation, contrôlé par son rôle ; le côté se dit en clair, un libellé
  par côté — la vue ne dit pas le motif, non désigné, de mauvais rôle ou archivé, que seul le refus porte ; choix C-82-5-35).
  Le côté vient de **`vat.role`** *(validation P5 : 82-5a le porte, C-82-5-29 ; plus de déduction par le genre du code)* :
  `VatPayable` → TVA due, `VatRecoverable` → impôt préalable ; `role` omis ou d'une autre valeur : l'avis sans côté
  (« Aucun compte de TVA utilisable n'est désigné : … ») (C-82-5-37, tranchée par C-82-5-29 de 82-5a).
Les avis (`rate_missing`, `vat_account_missing`) sont dans un élément `role="status"` ; la ligne ne repose jamais sur la
seule couleur (texte). Montants à la forme suisse (`formatSwissAmount(new Big(x))`, `features/journal-entries/balance.ts:244`, apostrophe des
milliers ; les montants de la colonne actuelle de la page sont affichés tels que reçus, `ProviderReviewPage.svelte:591` — la
ligne neuve n'en hérite pas, *validation PA1*) ; clés i18n neuves dans un bloc propre (AC-5).

**AC-2 — Choisir un autre code, ou aucun, avant d'accepter.**
*Quand le choix est offert.* Le **sélecteur partagé de 81-1d**, `VatCodeSelect` (`VatCodeSelect.svelte:39-66`), étiqueté
« Code TVA » — **aucune liste déroulante ni fonction de libellé propre à la story** ; le `<select>` du retrait PayPal
(`paypal/+page.svelte:180-195`) ne reste le patron que pour la place du choix dans la ligne *(adaptation à 81-1d)* — est
offert **pour les statuts `coded`, `rate_missing`, `vat_account_missing`** — la proposition porte déjà un code :
`showVatCodeField({ carriesCode: true, … })` (`vat-code-visibility.ts:36`) est vrai sans lire l'inscription, y compris pour
une société non assujettie à qui un défaut hors champ est proposé (voir plus bas) — **à la condition que la liste des
codes ait été lue** : `showVatCodeField` rend vrai d'office sous `carriesCode: true` (`:37`), sans regarder la liste ;
la page ajoute donc la condition « la liste des codes n'est pas vide » (un code est proposé, la liste lue en porte au
moins un : `[]` est une lecture en échec, ou le cas dégradé d'une liste dont le seul code proposé a été supprimé,
traité de même) ; une lecture en échec (`[]`, lot tolérant ci-dessous) n'offre donc aucun choix, la ligne de TVA restant affichée (AC-1,
code absent de la liste) *(validation PA2)* *(validation PA1 : la rédaction
précédente passait `carriesCode: false` aussi à ces statuts, ce qui cachait le choix à la société non inscrite que la
fiche dit vouloir le montrer)* — et, **sur toute proposition `fee`, `rule` ou `card_group` sans `vat`**, **seulement si**
`showVatCodeField({ carriesCode: false, hasActiveCode, registration })` (déjà au code, `vat-code-visibility.ts:36`, posé avec l'écran des
comptes de 81-5b ; 81-5a l'emploie) est vrai : la société a un code actif (`listVatCodes()` rend aussi les inactifs : `some(c => c.active)`)
**et** n'est pas déclarée non inscrite à la date de la proposition. *Source de
`registration`* *(validation P4, C-82-5-38 ; la rédaction précédente lisait `GET /api/v1/vat-settings/status` une fois
par date distincte, soit des centaines de requêtes au chargement de la revue d'un exercice)* : **une** lecture de
`GET /api/v1/vat-settings` (`getVatSettings()`, `vat-settings.api.ts:29`, route ouverte à tous les rôles, `lib.rs:1395`)
par chargement de la revue, dans le même lot tolérant que la liste des codes ; pour chaque date, `'registered'` si une
inscription de `registrations` la couvre (`registeredFrom ≤ date` et `registeredTo` nul ou `≥ date` — le prédicat même
de `status_at_on`, `crates/kesh-db/src/repositories/vat_settings.rs:112-116`, dont le motif `not_registered` est l'absence
d'une telle inscription ; une année non réglée reste `'registered'`, comme `year_not_set` chez 81-5a), sinon
`'not_registered'` ; lecture en échec → `'unknown'` (le choix est offert) ; en vol → `'pending'`. Fonction pure, à côté
de `showVatCodeField` dans `vat-code-visibility.ts` (feature `vat-codes`), testée sur les bornes (premier et dernier
jour, inscription ouverte, deux inscriptions) ; même correspondance de valeurs que 81-5a AC-1, dont seule la source
diffère (81-5b emploie déjà les `registrations`, fiche 81-5a AC-1). La date est celle que prend l'écriture : `transaction.date`
d'une proposition de prestataire (`ProviderReviewTransaction.date`, date de paiement), `transaction.valueDate ??
transaction.bookingDate` d'un candidat du rapprochement (`ReconciliationProposals.svelte`, patron de `AccountLink at`).
Une société non inscrite ne voit **aucun** contrôle neuf (choix C-82-5-18, amendé : voir sa ligne) **sauf là où le
serveur propose un code** : une société non assujettie dont un compte de contrepartie porte un code **hors champ** par
défaut reçoit `vat` (`coded`, `method` absente, base seule : 82-5a AC-4, « défaut hors champ → base seule ») et
l'acceptation l'écrirait ; la ligne (« Sans ligne de TVA ») et le choix s'affichent donc pour cette proposition — rien
n'est codé sans avoir été montré —, et, **`vat.method` absente, seuls les codes admis sans assujettissement sont offerts** :
`outside`, et `sale` sans catégorie de taux (exportation…) — le prédicat du serveur, `exige_l_assujettissement`
(`crates/kesh-core/src/accounting/vat_lines.rs:145-154`), qui laisse aussi proposer un tel code de vente à une société non
assujettie (`:239-245`) ; un code qui l'exige serait refusé, `VAT_CODE_NOT_REGISTERED` *(validation P4 ; validation PA6 :
« `outside` seuls » écartait de `codes` un défaut d'exportation que le serveur propose, montré « #*id* » au champ)*. Les statuts
`foreign_counterparty` et `kind_not_automated` n'offrent aucun choix, **ni une proposition sans `vat` dont le compte de
contrepartie est tenu en devise** *(validation P5, C-82-5-40 ; 82-5a C-82-5-30)* : une contrepartie en devise sans défaut
n'a pas de `vat` (aucun code proposé), et un code qu'on y choisirait serait refusé
(`VALIDATION_ERROR`, `vat_code_on_foreign_counterparty`) — le choix n'est donc pas offert, et le corps porte `null`. Le
compte de contrepartie est celui que la proposition porte (`counterpartyAccountId` d'une `rule` et d'un `card_group`,
`feeAccountId` d'un `fee`, relus à T0), cherché dans la prop `accounts` et jugé par `isForeignCurrencyAccount`
(`accounts.types.ts:130`, le prédicat unique de la 37-3b) ; compte absent de la liste ou liste illisible : le choix est
offert, et le refus du serveur, libellé (AC-4), dit le remède. (Le rapprochement bancaire n'a pas ce cas : ses règles ne
s'appliquent qu'aux transactions en CHF et refusent un compte en devise.)
*Ce que le choix offre.* Le code proposé (présélectionné, sauf si `vat.explicitChoiceRequired` : « Sans code » l'est alors, l'acceptation seule n'écrivant jamais l'impôt préalable calculé, C-82-5-36), les autres codes **actifs** de la société — de la liste
`GET /api/v1/vat-codes` (`listVatCodes()` de 81-1b, lue une fois par chargement de la revue, **sans date**, dans un lot
tolérant : un échec rend `[]` et la page reste utilisable, sans choix ; C-82-5-46) — **dont le genre est `sale`,
`purchase` ou `outside`** (un code `acquisition` ou `correction` est refusé d'avance par le serveur,
`VAT_CODE_KIND_NOT_AUTOMATED`, C-82-5-8 : il n'est pas offert) **et, quand `vat.method` est connue, valide pour cette
méthode** (`methods` du code) — **`vat` présent sans `method`** (société non assujettie à la date, année non réglée
comprise) : codes admis sans assujettissement seuls (`outside`, `sale` sans catégorie de taux, voir plus haut) — ; et « Sans code ». **Réglages du sélecteur** *(adaptation à 81-1d, C-82-5-46)* :
`codes` = la liste lue **privée de ce que le serveur refuserait** : les codes d'une autre juridiction (`jurisdiction`
posée et différente de `'CH'` ; absente vaut `'CH'`, comme `juridictionDe`, `vat-code-select.ts:66-68`) *(validation PA6,
C-82-5-47)*, les genres `acquisition` et `correction`, et, `vat` présent sans `method`, les codes qui exigent
l'assujettissement (tout genre autre que `outside`, et `sale` porteur d'une catégorie de taux) — un filtre de la liste,
non une seconde règle d'offre ; une seule fonction pure, testée ; `method` =
`vat.method ?? null` (le sélecteur n'offre que les codes valables pour elle, `optionsDuSelecteur`, `vat-code-select.ts:109`) ;
`jurisdiction` = `'CH'` *(validation PA1, 81-1c, C-82-5-47)* : les revues de prestataire et les règles écrivent le décompte suisse, et le
sélecteur (`vat-code-select.ts:119`) n'offre aucun code d'une autre juridiction ; `codes` n'en portant aucun, un code étranger n'est pas même gardé comme valeur (`:135` ne le trouve pas) : il n'est offert nulle part, sans exception *(validation PA6 : l'exception de la PA5, la valeur étrangère gardée en tête, tombe ; aucun code étranger ne se crée, C-1c-13, et 82-5a n'en propose aucun)* ;
`accountType` = type du compte de contrepartie (prop `accounts`, `null` s'il n'y est pas : aucun filtre de tête), les
autres genres admis sous « Autres codes… » ; `value` = le choix effectif (tableau ci-dessous : le code proposé, ou `null`
sur `explicitChoiceRequired`, tant qu'il n'y a pas de choix) ; `provenance` = `vat.source` (`account`, `equivalence`)
**tant que la valeur est le code proposé non choisi**, sinon `null` ; `accountDefault` = le défaut du compte de
contrepartie (« (défaut du compte) ») ; `stored` = `null` ; `idPrefix` = `provider-vat-<proposalKey>` (revue) ou
`reconciliation-vat-<transactionId>` (rapprochement), unique sur la page ; `label` = le nom accessible distinct par ligne
(Dev Notes, *Accessibilité*) ; `onchoose(id)` inscrit le choix dans la `Map` des choix. **« Sans code » est l'option
« Aucune » du sélecteur** (`onchoose(null)`, `vat-codes-select-none`) : dans cette fiche, « Sans code » désigne ce choix,
et les phrases neuves qui le citent à l'utilisateur écrivent « Aucune », le texte qu'il voit. Un
code non valide pour la méthode ou de mauvais côté (vente sur une charge) que le filtre ne voit pas reste refusé par le
serveur, avec son libellé (AC-4) : limite écrite, la même que celle de 81-5a. Changer le choix **ne recalcule pas** la
ligne de TVA à l'écran (le serveur la calcule ; la phrase devient « TVA calculée à l'acceptation » : le code choisi est dans le champ, C-82-5-48) —
choix C-82-5-17.
*Ce que la ligne montre suit le choix effectif* *(validation P4, C-82-5-39)* — le choix effectif est celui que la fonction d'envoi
(tableau ci-dessous) traduit en `vatCodeId` ; la ligne ne montre **jamais** une ligne de TVA que le corps n'écrira pas :
- choix effectif = le code proposé (`vat.vatCodeId`) : la présentation de l'AC-1 (sur `explicitChoiceRequired`, une fois
  le code choisi : la forme « dont TVA déductible … à comparer à la pièce » de l'AC-1, *validation P5*) ;
- un autre code : « TVA calculée à l'acceptation » (C-82-5-17 ; le code choisi est dit par le champ du sélecteur, une fois, C-82-5-48) ;
- « Sans code » (choisi, ou présélectionné sur `explicitChoiceRequired`) : « Aucun code TVA — écrite sans ligne de TVA » (la phrase reprend le mot du champ, « Aucune », non « Sans code ») ;
  sur `explicitChoiceRequired`, la proposition reste lisible **comme proposition, non comme ce qui sera écrit** :
  « Proposé : *libellé du code* (`libelleOption`, ou la forme « *nom* (*CODE*) » d'un code absent de la liste, AC-1), TVA déductible *montant* CHF calculée du montant payé — à comparer à la pièce ; choisissez
  ce code pour l'écrire » — **sans la fin « choisissez ce code pour l'écrire » quand le code n'est pas offert par le sélecteur** (critère de l'AC-1, *validation PA4*) *(validation PA3 :
  il n'est pas offert ; l'avis de l'AC-1 dit alors que la TVA ne sera pas écrite)* — (l'avis de l'AC-1, en `role="status"`, remplace alors la phrase « dont TVA … » : rien n'est
  dit « dont TVA » tant que le code n'est pas choisi, C-82-5-36).
Une seule fonction pure (choix, `vat` → forme de la ligne) porte ces trois cas, à côté de la fonction d'envoi, testée
avec elle (AC-8) : les deux ne peuvent pas diverger.
*Ce que le corps envoie* (C-82-5-11 : ce qui est écrit est ce qui a été montré). Une seule fonction pure du composant
fixe `vatCodeId` pour une proposition `fee`, `rule`, `card_group` :

| Ce que l'écran montre | `vatCodeId` envoyé |
|---|---|
| un choix a été fait dans le sélecteur (`onchoose`) | le code choisi, ou `null` pour « Sans code » (« Aucune ») |
| pas de choix ; `vat` de statut `coded`, `rate_missing` ou `vat_account_missing`, sans `explicitChoiceRequired` | `vat.vatCodeId` (le code affiché) |
| pas de choix ; `vat` avec `explicitChoiceRequired` (impôt préalable calculé du montant payé) | `null` (même si le sélecteur n'est pas offert : liste illisible) — l'impôt préalable ne s'écrit que sur le code **choisi** par l'utilisateur, jamais par l'acceptation seule (C-82-5-22, C-82-5-36) |
| pas de choix ; `vat` de statut `foreign_counterparty` ou `kind_not_automated` | `null` (le serveur n'écrit aucun code ; **jamais** le code proposé, que le serveur refuserait en `VAT_CODE_KIND_NOT_AUTOMATED`) |
| pas de choix ; `vat` absent | `null` |

Le champ est donc **toujours présent** dans ces trois genres (jamais « absent » : la proposition du serveur à
l'acceptation est réservée aux clients d'API qui l'omettent) ; les autres genres (`link_entry`, `conversion`,
`withdrawal`, `payout`) n'ont pas le champ. Pour une société sans code, le corps porte donc `vatCodeId: null` — ce que le
serveur traite comme l'écriture d'avant (82-5a AC-5 : `null` = sans code) ; les tests de corps existants des trois
constructeurs sont mis à jour en conséquence (un seul changement de forme, listé à T1).
*Où vit l'état.* Le choix se garde **dans la page commune** (`ProviderReviewPage.svelte`), par clé de proposition
(`proposalKey`) — un `Map<string, number | null>` : **clé absente = aucun choix**, `null` = « Sans code » *(validation P5 :
sans cette distinction, la ligne « pas de choix » du tableau et « Sans code » choisi se confondent ; *validation P6* : un `SvelteMap` de `svelte/reactivity`, ou une `Map` remplacée à chaque choix comme `failedTx`, `ReconciliationProposals.svelte:142-165` — une `Map` mutée en place dans un `$state` ne déclenche aucun rendu)* —, jusqu'au rechargement de la revue (remise à zéro à chaque `reload()`, `ProviderReviewPage.svelte:250`,
au même endroit que `selected = new Set()`, `:266`, comme `onReviewLoaded` pour le retrait — y compris la relecture qui
suit une acceptation, `:367`) ; la page commune rend elle-même le composant sous la sortie de `proposalAction` (une seule
fois, non dans les trois snippets), avec les comptes reçus par sa prop neuve `accounts` (AC-1), et passe les choix en
**troisième argument** de `acceptBodies(proposals, selected, vatChoices)` ; chaque constructeur de page l'applique à ses
genres codables (Stripe : `fee` seul — ses propositions sont `link_entry`, `fee`, `payout`, `stripe-review.ts:20-33` ;
PayPal : `fee`, `rule`, son lambda `paypal/+page.svelte:245` passant `withdrawalAccounts` puis les choix ; Wise : `fee`,
`rule`, `card_group`). `card_group` : un seul choix, pour la **charge** ; les lignes de **frais** et d'écart de change du
groupe sont écrites **sans code** (82-5a, C-82-5-12 révisé à sa P1 : rien ne se code sans avoir été montré) : le
composant le dit en petit sous le choix (« les frais et l'écart de change du groupe sont écrits sans code TVA ;
recodez-les au besoin »), et le manuel (AC-6) l'écrit.

**AC-3 — Propositions de règle du rapprochement bancaire.** Même composant (AC-1), même choix (AC-2), même tableau
« ce qu'envoie le corps », sous le candidat de règle de tête (`ReconciliationProposals.svelte:830-853`) ; l'état des
choix est local à la page, par identifiant de transaction (même forme que l’AC-2 : clé absente = aucun choix, `null` = « Sans code », *validation P6* ; le lot accepte plusieurs transactions cochées), remis à
zéro au rechargement des propositions (`load()`, `:194`, où `selected = new Set()`, `:224`) ; le corps `rule` (`:607-613`)
porte `vatCodeId`. Les autres candidats (factures : `vat` omis) ne changent pas. La liste des comptes (`accounts`, `:132`,
chargée `:256`) alimente le numéro du compte de TVA. Le compte rendu du lot ne retient aujourd'hui que le **nombre**
d'acceptées (`lastSuccessCount = r.accepted.length`, `:633`) : pour l'AC-4 il retient aussi les acceptées porteuses de
`warnings` (même geste que la page commune).

**AC-4 — Refus et avertissements.**
*Libellés.* Chaque code de refus de 82-5a AC-6 — `VAT_RATE_MISSING_AT_DATE` (`details` : `category`, `date`),
le refus nommé du compte de TVA (décision C-82-0-5 : compte **désigné** dans les réglages de facturation —
`default_vat_payable_account_id` à la vente, `default_vat_recoverable_account_id` à l'achat —, contrôlé par son rôle ;
non désigné, de mauvais rôle, archivé ou non imputable → refus nommé, par la fonction partagée de 82-1a et 82-5a ; la
fiche 82-5a dit `CONFIGURATION_REQUIRED` avec `details { role, reason }`, `reason` parmi `not_configured`, `wrong_role`
(ceux de 82-1a) et `account_unusable` (propre à 82-5a) : **code et `details` relus à T0 sur 82-5a fusionnée**), libellé
**par côté** (TVA due / impôt préalable, d'après `details.role`) **et par motif — un libellé par motif, les trois**
(« … n'est pas désigné » / « … désigné n'a pas le rôle de compte de TVA » / « … désigné est archivé ou n'accepte pas
d'écriture »), qui renvoie à *Administration → Facturation* (administrateur) ; motif absent ou inconnu : le libellé du côté
sans motif — `details.role` et `details.reason` se lisent par les aides existantes `failureRole` et `failureReason`
(`failed-proposal-label.ts:161`, `:151`), non par une lecture neuve *(validation P4, DRY)* ; si le code retenu est le générique `CONFIGURATION_REQUIRED`, la branche ne
lit que des `details` de TVA reconnus et laisse tout autre `CONFIGURATION_REQUIRED` au repli existant (choix C-82-5-35),
`VAT_CODE_KIND_NOT_AUTOMATED` (`details.kind`) et les dix de 81-4b, dont `VAT_CODE_NOT_FOUND`
(`VAT_CODE_INACTIVE`, `VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_TAX_LINE_NOT_ALLOWED`,
`VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`, `VAT_BASE_LINE_ON_VAT_ACCOUNT`, `VAT_SALE_CODE_ON_EXPENSE_DEBIT`,
`VAT_GROUP_MIXED_CODES`, `VAT_TAX_LINE_WITHOUT_BASE` ; liste relue à T0 sur la fiche 81-4b et sur 81-5a, AC-8) — a **un libellé dans `failedProposalLabel`**
(`failed-proposal-label.ts:279`), qui sert à la fois la page commune (par `providerFailedLabel`, défaut `:104`) et le
rapprochement (`ReconciliationProposals.svelte:1101`). **81-5a ne fournit aucun libellé de ces codes** (elle affiche le
message déjà traduit du serveur sous la ligne du formulaire, AC-8 de sa fiche) : les libellés sont donc écrits ici, en
phrases qui disent le remède (« …, choisissez Aucune ou corrigez le code du compte »). Le `details.line` / `group`
de 81-4b n'a pas de sens dans une proposition : il n'est pas lu. Clés `reconciliation-failed-vat-*` (espace de
`failed-proposal-label.ts`, ownership), écrites en toutes lettres. **Le refus `VALIDATION_ERROR` de raison
`vat_code_on_foreign_counterparty`** *(validation P5 ; 82-5a C-82-5-30, `details { reason, vatCodeId }`)* a son libellé :
la branche `case 'VALIDATION_ERROR'` de `failedProposalLabel` (aujourd'hui la clé globale `error-validation`,
`failed-proposal-label.ts:624`) lit `failureReason(details)` (l'aide existante) et, pour cette raison, rend une phrase qui
dit le remède — « Ce compte de contrepartie est tenu en devise : Kesh n'y code pas la TVA. Choisissez « Aucune » comme code TVA. » —
clé `reconciliation-failed-vat-code-on-foreign-counterparty` ; toute autre raison garde `error-validation`, et le
commentaire de tête du module (« `VALIDATION_ERROR` porte sept raisons … toutes rendues « Erreur de validation »,
`:114-119`) est amendé en conséquence (propagation : une raison n'est plus rendue ainsi), **de même que le commentaire
de `failedProposalLabel`** (« `details` n'est lu que pour … », `failed-proposal-label.ts:272-278`, qui ne cite
`VALIDATION_ERROR` qu'« avec le discriminant `group` ») : il nomme désormais `VALIDATION_ERROR` hors groupe et les codes
de TVA dont la branche lit `details` (`CONFIGURATION_REQUIRED` : `role`, `reason` ; `VAT_RATE_MISSING_AT_DATE` :
`category` ; `VAT_CODE_KIND_NOT_AUTOMATED` : `kind`) *(validation P6)*. **Ce n'est pas un code
neuf** : le total des codes (`EXPECTED_KEYS`, 53 à `:138` du test : 52 à la rédaction, + `ACCOUNT_FROZEN` de 88-1b fusionnée) ne change pas pour lui ; il a son propre cas de test (code, `details`
→ clé) et la garde i18n compte sa clé et son repli. Le test `failed-proposal-label.test.ts` (`EXPECTED_KEYS`,
`toHaveLength(53)` à `:138`, et le titre du `it` à `:137`, qui ventile le total) et le commentaire de tête du module
`failed-proposal-label.ts` (« **53 codes** », `:53-58`, avec sa ventilation) sont **recomptés** depuis la source, la
valeur greppée (`\b53\b`, total au code de `HEAD` à la validation PA2), pas la phrase ; la ventilation suit le total.
*Garde de 81-5a.* Le test de 81-5a qui relève les codes `VAT_*` du tableau de la § 10 de `docs/api-external.md` (lignes de
forme `` | statut | `VAT_…` | ``) exige que chaque code relevé soit dans `vat-refusals.ts` ou dans `AUTRES_CODES_VAT`.
**82-5a documente ses refus dans les sections d'acceptation, comme codes de `failed[]` en `200`, et non au tableau de la
§ 10** (son AC-9, C-82-5-26) : la garde ne relève donc ni `VAT_CODE_KIND_NOT_AUTOMATED` ni `VAT_RATE_MISSING_AT_DATE`
(ce dernier est déjà au tableau comme avertissement de 81-4b, classé par 81-5a) au titre de 82-5a, et 82-5b n'a **rien
à classer** tant que T0 le confirme. T0 relit la forme que la garde relève et les lignes de la § 10 sur 82-5a fusionnée :
si une ligne `VAT_*` de ces codes y figure malgré tout (repli de C-82-5-26), 82-5b les classe dans `AUTRES_CODES_VAT`
(refus de proposition, non de ligne), même commit, sans quoi `npm run test:unit` rougit ; le cas est écrit au Dev Agent
Record.
*Avertissements — texte.* Les gabarits de 81-5a portent `$line` (« Ligne n : … », rang du formulaire) : dans une
proposition il n'y a pas de formulaire, `$line` reçoit le **rang de la ligne dans l'écriture écrite**, c'est-à-dire
`line` de l'avertissement **tel quel** : il est déjà 1-based (81-4b : `LigneACoder` « rang 1-based dans la requête » ;
81-5a ne l'ajuste que pour sauter les lignes vides du formulaire, `formIndexOfServerLine`, `fx-lines.ts:502-505`, qui
lit `sentIndexes[line - 1]`) — *validation P4 : la rédaction précédente disait « rang serveur + 1 », un rang trop loin*
—, et l'avis est suivi du lien vers cette écriture ; aucun gabarit neuf **et aucun second site de gabarit** : la
résolution passe par la fonction de rendu que `vat-entry-warnings.ts` exporte (81-5a : un seul site
`journal-entries-vat-warning-${…}`) ; si 81-5a n'exporte que la table, 82-5b exporte la fonction **dans ce fichier**
(même commit, garde `SITES_GABARIT_ATTENDUS` inchangée) au lieu d'appeler le gabarit depuis `features/provider/`, que
`lint-i18n-ownership` refuserait.
*Avertissements.* Un `warnings` non vide d'une proposition acceptée est affiché dans le compte rendu d'acceptation,
**un avis par avertissement**, avec le libellé de la table de 81-5a (`vat-entry-warnings.ts` : `VAT_AMOUNT_DEVIATION`,
`VAT_RATE_MISSING_AT_DATE`) — non un texte neuf —, un code inconnu par son code, et un lien vers l'écriture
(`journalEntryIds` de l'acceptée). Pour cela la page commune **retient les acceptées** (type `ProviderAcceptResponse.accepted`
gagne `warnings?`, T3), non plus seulement leur nombre ; `ReconciliationProposals.svelte` l'affiche dans son compte
rendu de lot (`AcceptedProposal.warnings`).

**AC-5 — i18n.** Clés neuves dans un **bloc propre** (`# Story 82-5b`) des quatre catalogues
`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` : préfixe `provider-vat-` pour le composant partagé
(il vit dans la feature `provider`, que le rapprochement importe : une seule famille de clés, **aucune** clé
`reconciliation-vat-` de présentation), `reconciliation-failed-vat-` pour les libellés de refus (AC-4) ; variables
identiques dans les quatre locales (maillon 2 de `i18n-entrees-a-variables.test.ts`) ; chaque site `i18nMsg` a son repli
français égal à la valeur `fr-CH` (`i18n-un-repli-par-cle`, `i18n-repli-divergent-actif`) ; `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` (`:1517`, 4481 à la validation PA1 — valeur qui bougera) **recompté**
depuis la source (garde B), jamais incrémenté de confiance ; **`i18n-libelle-en-dur.test.ts`** : toute fonction neuve
nommée `*Label`, `*Text` ou `*Display` (aide du composant, libellé de refus) change `CANDIDATES_ATTENDUES` (`:592`, 207 à
la rédaction) **et la partition dont la somme lui est comparée** (`:1087`, `:1112`) : recomptés de la même façon, et chaque
fonction appelle `i18nMsg` ; `npm run lint-i18n-ownership` vert
(un fichier de `features/provider/` n'emploie que `provider-*` et les espaces globaux, un fichier de
`features/reconciliation/` que `reconciliation-*`). Les libellés de méthode et de code ne sont **pas** recopiés : ils
viennent de `methodLabel` et, pour le code, des fonctions du sélecteur de 81-1d (`libelleOption`, `texteDeValeur`, qui lisent `codeLabel`) : aucune clé du sélecteur (`vat-codes-select-*`) n'est recréée.
*Clé existante réécrite* *(validation P6, C-82-5-44)* : `reconciliation-cancel-confirm-vat` (les quatre catalogues,
`fr-CH` `:1057`, `de-CH`, `it-CH`, `en-CH` `:995`) et son repli (`CancelReconciliationDialog.svelte:264`, appel `i18nMsg` `:262-265`, même texte)
disent « Si cette écriture porte le compte d'impôt préalable, la TVA de sa période change » : faux dès qu'une règle écrit
une ligne de **TVA due** (vente codée, AC-1) ou une base codée. La valeur devient « Si cette écriture porte une ligne de
TVA ou un code TVA, la TVA de sa période change : … » (suite inchangée), dans les quatre locales, variables inchangées
(aucune) ; aucune clé neuve, `sitesTotal` inchangé par elle (recompté de toute façon, garde B).
*Propagation de la phrase (validation P7, C-82-5-45)* : la même phrase est épinglée ailleurs, et chaque site se met à jour dans le même commit — le test `CancelReconciliationDialog.test.ts:141-142` (AC-8), **l'E2E `frontend/tests/e2e/reconciliation-cancel.spec.ts:202-204`** (`toContainText("Si cette écriture porte le compte d'impôt préalable")`, omis jusqu'à la P6 : il rougirait à l'E2E complet du dernier commit), et le commentaire de `vatText` (`CancelReconciliationDialog.svelte:252-258`, « ne change la TVA de sa période que si l'écriture porte le compte d'impôt préalable ») ; relevé : `grep -rnF "porte le compte d'impôt préalable" frontend/ docs/manual/fr`. Texte neuf des quatre locales : fr « Si cette écriture porte une ligne de TVA ou un code TVA, la TVA de sa période change : … » ; de « Trägt diese Buchung eine MWST-Zeile oder einen MWST-Code, ändert sich die MWST ihrer Periode: … » ; it « Se questa scrittura porta una riga IVA o un codice IVA, l'IVA del suo periodo cambia: … » ; en « If this entry carries a VAT line or a VAT code, the VAT of its period changes: … » (suite de chaque locale inchangée ; vocabulaire MWST/IVA/VAT des catalogues existants relu à T4).

**AC-6 — Manuel utilisateur FR.** `docs/manual/fr/chapitres/utilisateur/import-bancaire.tex` : un paragraphe commun
aux §§ Wise (`\subsection{Comptes Wise}`, `:400`), PayPal (`:523`) et Stripe (`:583`) — ou un renvoi à un paragraphe
unique —, « Le code TVA à l'acceptation » : d'où vient le code (défaut du compte de contrepartie, équivalent pour la
méthode de l'année), ce que Kesh écrit selon la méthode (effective : ligne de TVA tirée du montant TVA comprise, la base
absorbe l'arrondi ; TDFN et taux forfaitaire : TVA comprise, sans ligne de TVA ; société non assujettie : aucun code
imposable), **que l'écriture de paiement est en rôles ordinaires même en mode « reçu »** (conception § 1.5), comment
choisir un autre code ou aucun, que ce qui est envoyé est ce qui est affiché (les frais et l'écart de change d'un
paiement par carte groupé de Wise sont écrits **sans code**), les refus (taux absent, compte de TVA non désigné ou de
mauvais rôle ou archivé — à désigner dans *Administration → Facturation*, par un administrateur —, code non valide pour la méthode), les
limites (compte de contrepartie en devise — une transaction en devise sur une contrepartie en CHF, elle, est codée sur son
montant CHF au cours du mois, montants affichés en CHF —, acquisitions et corrections, frais et écart du paiement groupé, rapprochement manuel et éclatement non
codés : recodage) ; **la TVA déductible d'un achat est calculée du montant payé, non lue d'une pièce : Kesh l'annonce « à
comparer à la pièce » et ne l'écrit que si l'utilisateur choisit le code ; un achat dont la pièce porte la TVA se passe par
la saisie assistée ou le recodage** ; `reconciliation-bancaire.tex` § « Application des règles » (`\subsubsection{Application des règles}`, `:257`) :
la même chose pour une règle, par renvoi. **Quatre phrases existantes de `import-bancaire.tex` disent « aucun code TVA » et
deviennent fausses** *(validation P5)* : la limite Wise (`:453`, « aucun code TVA »), la limite PayPal (`:577`, « Aucun code
TVA n'est posé sur les écritures de la page »), le schéma Stripe (`:619`, les frais « sans code TVA ») et la limite Stripe
(`:646`) — relevées par `grep -nE "[Aa]ucun code TVA|sans code TVA" docs/manual/fr/chapitres/utilisateur/*.tex` ; chacune est
réécrite (le code TVA se pose sur les frais et les règles, au choix de l'utilisateur ; le versement Stripe, la conversion, le
retrait et le rattachement restent sans code) et renvoie au paragraphe commun. Le **`.tex` seul** est modifié (PDF régénérés à la release, CLAUDE.md
§ *Travailler à plusieurs développeurs*) ; le prompt de revue nomme le manuel, exige son contrôle contre le code et
l'aplatissement du PDF à la release (`pdftotext … | tr '\n' ' ' | tr -s ' '`). **Une cinquième phrase devient fausse**
*(validation P6, C-82-5-44)* : l'avertissement de l'annulation d'un rapprochement (`reconciliation-bancaire.tex:305-311`,
« la TVA de la période ne change que si l'écriture porte le compte d'impôt préalable », `:309`) ignore la ligne de TVA
due et la base codée qu'une règle écrit désormais ; elle est réécrite (la TVA de la période change si l'écriture porte
une ligne de TVA ou un code TVA), comme le texte de la confirmation (AC-5, clé `reconciliation-cancel-confirm-vat`).
Relevé : `grep -n "impôt préalable" docs/manual/fr/chapitres/utilisateur/{import-bancaire,reconciliation-bancaire}.tex`.
Manuel d'administration : *(validation P8, renvoyé au développement)* la même phrase y est écrite (`docs/manual/fr/chapitres/administration/securite.tex:120`, « Le rapprochement d'une écriture propre (…) ne change la TVA que si cette écriture porte le compte d'impôt préalable ») ; le site se recontrôle et se réécrit à T0 (voir T0), comme les autres.

**AC-7 — Captures (recette visuelle).** Sur une base de démonstration, thème clair : revue PayPal avec une proposition
`rule` codée en effective (ligne de TVA annoncée), une en TDFN, une `rate_missing`, **un achat à impôt préalable calculé
(`explicitChoiceRequired`, « à comparer à la pièce », « Sans code » présélectionné)**, le sélecteur ouvert (« Autres codes… » déplié), le compte
rendu d'un refus ; propositions du rapprochement avec un candidat de règle codé ; **une société non inscrite avec codes
installés : revue sans aucun contrôle neuf** (état vide), **et la même société avec un compte à défaut hors champ : ligne « Sans ligne de TVA » et choix limité aux codes admis sans assujettissement (`outside`, ventes sans catégorie de taux)** (validation P4, PA6) ; **une proposition en devise (PayPal EUR, contrepartie CHF) : montants « CHF », « au cours du mois »** ; **le choix « Sans code » sur une proposition codée : la ligne ne dit plus « dont TVA »** ; **une règle PayPal vers un compte de contrepartie en EUR sans défaut : aucun sélecteur** (validation P5) ; **un paiement par carte Wise groupé : montants « CHF » sans « au cours du mois »** ; la liste des codes illisible (état d'erreur : ligne de TVA sans
sélecteur). Hors dépôt, sous `kesh-gate-logs/epic-82/82-5b/`, jointes au Dev Agent Record et au prompt de revue.

**AC-8 — Tests.**
- Vitest : `ProviderReviewPage.test.ts` (ligne TVA par statut, `vat` absent sans ligne ajoutée, société non inscrite sans
  choix, liste des codes illisible, choix et corps envoyé : un cas par ligne du tableau de l'AC-2, dont
  `kind_not_automated` → `null` ; remise à zéro au rechargement ; `warnings` affichés) ; les tests des trois constructeurs
  de corps (`paypal-review.test.ts`, `stripe-review.test.ts`, `wise-review.test.ts` ou leurs équivalents, relus à T0) ;
  `ReconciliationProposals.test.ts` (idem pour la règle, plusieurs transactions cochées, un choix par transaction) ;
  `CancelReconciliationDialog.test.ts` (`:141-142`, qui attend « Si cette écriture porte le compte d'impôt préalable » :
  mis à jour sur le texte neuf de `reconciliation-cancel-confirm-vat`, phrase toujours conditionnelle, *validation P6*) ; `frontend/tests/e2e/reconciliation-cancel.spec.ts:202-204` (même attente, texte neuf, *validation P7*) ;
  `failed-proposal-label.test.ts` (nouveaux codes, recompte) ; `provider-labels.test.ts` (relu : liste des codes
  communs) ; le test du composant (filtre des codes par genre et méthode, absence de texte « TVA comprise » hors TDFN et
  taux forfaitaire, et pour un code `outside` en TDFN ou une liste de codes illisible ; avis `vat_account_missing` par
  côté (côté tiré de `vat.role`, avis sans côté s'il est omis) et `rate_missing` (catégorie tirée de `vat.category`,
  avis sans catégorie à défaut), renvoi à *Administration → Facturation* ; `taxLine.computed` et
  `explicitChoiceRequired` : avis « à comparer à la pièce », « Sans code » présélectionné, corps `vatCodeId: null` sans
  choix (y compris sélecteur non offert) et le code choisi avec ; numéro du compte de TVA lu dans la prop `accounts`,
  `#id` à défaut ; texte des frais d'un `card_group` « sans code ») ; libellés du refus du compte de TVA par côté et par
  motif (`not_configured`, `wrong_role`, `account_unusable`), et un `CONFIGURATION_REQUIRED` sans `details` de TVA →
  repli inchangé ; *(validation P4)* forme de la ligne selon le choix effectif (code proposé, autre code, « Sans code »
  choisi, « Sans code » présélectionné sur `explicitChoiceRequired` : jamais « dont TVA »), testée avec la fonction
  d’envoi sur les mêmes cas ; montants suivis de « CHF » et « au cours du mois » pour une transaction en devise ;
  `vat` sans `method` : codes admis sans assujettissement seuls offerts (`outside`, `sale` sans catégorie de taux) ; `registration` tiré des inscriptions (bornes, inscription
  ouverte, échec → `'unknown'`, une seule lecture de `GET /vat-settings` par chargement, compteur d’appels) ;
  avertissement `line: 2` → « Ligne 2 » (non 3) ; *(validation P5)* `rate_missing` : catégorie lue dans `vat.category` (omise :
  avis sans catégorie), `vat_account_missing` : côté lu dans `vat.role` (`VatPayable`, `VatRecoverable`, omis : sans côté) — la
  liste des codes n'y est plus lue ; proposition sans `vat` sur un compte de contrepartie en devise (`isForeignCurrencyAccount`) :
  aucun sélecteur, corps `vatCodeId: null` (et sur un compte absent de `accounts` : sélecteur offert) ; `card_group` en
  devise : « CHF » sans « au cours du mois » ; `explicitChoiceRequired` avec le code choisi : « dont TVA déductible »
  et « à comparer à la pièce », corps = le code ; `Map` des choix : clé absente ≠ `null` ; libellé du refus
  `VALIDATION_ERROR` de raison `vat_code_on_foreign_counterparty` (clé neuve) et toute autre raison inchangée
  (`error-validation`) ; *(validation PA1)* société non inscrite à qui `vat` `coded` hors champ est proposé : le sélecteur
  est offert (`carriesCode: true`), codes admis sans assujettissement seuls, alors que la même société sans `vat` n'en voit aucun ;
  *(validation PA6)* la même société à qui un défaut `sale` **sans catégorie de taux** (fixture à chiffre posé, retrouvée
  sans nom) est proposé : le code est dans `codes`, champ « Selon compte : … », aucun « #*id* » ni ligne « TVA : nom
  (CODE) » (le test rougit sous « `outside` seuls »), et un `sale` à catégorie de taux ou un `purchase` n'est pas offert ; code
  d'une autre juridiction (fixture : `jurisdiction: 'DE'`), non proposé, offert nulle part (ni options, ni « Autres codes… ») ; code de `vat` absent de la liste (liste
  illisible) : « TVA : nom (CODE) » par `codeLabel` sans appel à `libelleOption` ; choix offert : la ligne ne répète ni le
  code ni la provenance (un seul « Selon compte » dans le rendu, fixture `vat.source = 'account'`) ; *(validation PA2)*
  liste des codes illisible sur une proposition `coded` : **aucun** sélecteur (le test rougit si l'offre ne lit que
  `showVatCodeField({ carriesCode: true })`), la ligne « TVA : nom (CODE) » présente, aucun « #*id* » dans le rendu ; liste
  lisible où le code de `vat` manque (code supprimé) : sélecteur offert et ligne « TVA : nom (CODE) » ; *(validation PA3)*
  « code absent de la liste » s'entend de la liste `codes` passée au sélecteur (`texteDeValeur` y cherche la valeur), non de
  la liste lue ; *(validation PA6, remplace le cas de la validation PA4)* la fonction qui fait `codes` écarte un code
  d'une autre juridiction (fixture `jurisdiction: 'DE'`, cas inatteignable hors fixture, C-1c-13) : **proposé**, il est
  traité comme un code supprimé — ligne « TVA : nom (CODE) », offert nulle part (ni options, ni « Autres codes… », ni en
  tête), et, sur `explicitChoiceRequired`, l'avis sans l'invitation « choisissez ce code », corps `null` ; le test rougit
  si `codes` garde le code étranger (il serait alors filtré par `vat-code-select.ts:119` sans être « absent », et
  l'invitation impossible reparaîtrait) ; sur `explicitChoiceRequired` avec un code non offert (liste illisible, code
  supprimé) : de même l'avis sans l'invitation, corps `null` ; et, **un code proposé présent dans `codes`**, sur
  `explicitChoiceRequired` (valeur `null`), il figure parmi les options et l'invitation est dite ;
  « Aucune » (jamais « Sans code ») dans les avis `rate_missing` et `vat_account_missing` et dans la phrase de refus.
- E2E Playwright. **Prérequis constatés à T0** (une base E2E partagée, `seedTestState('with-company')`, ne porte ni
  inscription TVA, ni réglage d'année, ni code, ni compte de rôle de TVA) : le scénario les pose par l'API (inscription
  et année en méthode effective de 81-3, jeu suisse de 81-1a, comptes de rôle `VatPayable` et `VatRecoverable` **et leur
  désignation** dans les réglages de facturation, `PUT /api/v1/company/invoice-settings` (C-82-0-5 ; valeurs d'avant
  relues puis **rétablies**), défaut du compte de produit posé par 81-4a/81-5b) et **les retire dans un `finally`**
  (défaut effacé, désignations rétablies, année et inscription supprimées), sans quoi toute spec suivante verrait ses
  acceptations codées. **Codes retrouvés, jamais nommés** *(adaptation à 81-1c)* : les codes posés en défaut ou choisis
  se retrouvent par l'API du catalogue (`GET /api/v1/vat-codes`) par genre, catégorie et chiffre — « vente 8,1 % » =
  genre `sale`, `rateCategory` `normal`, sans chiffre posé (`TVA` dans le jeu de 81-1c, exemple) ; « achat 8,1 % » =
  genre `purchase`, `rateCategory` `normal`, chiffre 400 (`IPM`, exemple) —, jamais par un nom écrit en dur ; le choix
  se fait par les `data-testid` du sélecteur de 81-1d (`<idPrefix>-vat-code`, `-option-<code>`, `-none`). Les tests
  Vitest tirent leurs codes de la fixture `jeu-suisse.test-helper.ts` de 81-1d ou d'une fixture propre, de même sans
  ancien nom (`VN`, `400N`…). Scénarios : (1) rapprochement : sur le
  patron de `reconciliation-priority.spec.ts` (règle, relevé synthétique, `candidate-top-1`, « Accepter » — c'est lui,
  non `reconciliation-rules.spec.ts`, qui ne couvre que la création de règles, `:37`, `:73`, `:127`), compte de produit à
  défaut « vente 8,1 % » : l'écriture porte la ligne de base et la ligne de TVA, lues par l'API ; (2) même parcours en
  « Sans code » : deux lignes, aucun code ; (3) revue de prestataire (PayPal, import CSV sur le patron de
  `paypal-import.spec.ts`) avec une proposition `rule` codée, acceptée, lignes vérifiées par l'API — c'est le seul test
  qui voit `vatCodeId` traverser la frontière HTTP, `null` compris. ⚠️ Le montage de `paypal-import.spec.ts` est un compte
  PayPal **EUR** (scénario 1, « compte PayPal EUR par l'écran », `:83`, qui pose aussi les cours). *Validation P4* :
  `foreign_counterparty` ne tient qu'à la devise **du compte de contrepartie** (82-5a AC-2, prédicat
  `contrepartie_en_devise`, `provider_accept.rs:1588`, `counterparty_foreign` : le calcul actuel de la contrepartie en devise, que 82-5a nomme `contrepartie_en_devise`, à relire à T0) ; une transaction **EUR** sur une contrepartie en CHF **est**
  codée, sur le CHF de sa ligne au cours mensuel (82-5a AC-2, AC-4 « transaction en devise, contrepartie en CHF »), et
  sans cours du mois `vat` est omis (82-5a AC-7). Le scénario (3) monte donc un compte PayPal **CHF** et un CSV en CHF
  (ou une ligne CHF du fichier, constatée à T0) pour le cas nominal, et vérifie en plus, sur le compte EUR du montage
  existant : une règle vers un compte de produit **CHF** → `vat` `coded`, montants de la ligne suivis de « CHF » et
  « au cours du mois » (AC-1) ; une règle vers un compte de contrepartie **en EUR** → « Sans code TVA (*motif*) — à
  recoder » (`foreign_counterparty`) ; (4) **achat**
  (règle sur un compte de charge à défaut « achat 8,1 % », méthode effective) : la revue annonce la ligne d'impôt
  préalable calculée (« à comparer à la pièce »), sans choix l'acceptation écrit deux lignes **sans code** (corps
  `vatCodeId: null`), et avec le code choisi dans le sélecteur elle écrit la base codée et la ligne de TVA au compte
  `VatRecoverable` (C-82-5-36).

## Tasks / Subtasks

- [ ] **T0 — Relire au code les dépendances avant de commencer** : 82-5a fusionnée (forme exacte de `vat`, de
  `vatCodeId`, des codes de refus — dont celui du compte de TVA non désigné ou de mauvais rôle, décision C-82-0-5 —, de
  `warnings`, frais du `card_group` sans code ; **`category` et `role` de `vat`** et **le refus `VALIDATION_ERROR`
  `vat_code_on_foreign_counterparty`**, validation P5 ; champs de compte de contrepartie des propositions `fee`, `rule`,
  `card_group` de chaque prestataire) ; correspondance → `registration` de 81-5a (fonction ou non ; ici tirée des inscriptions, C-82-5-38) ; fonction de rendu des avertissements exportée ou non par `vat-entry-warnings.ts` (AC-4) ; libellé d’une catégorie de taux (81-1b, 81-2b) s’il existe ; feature `vat-codes` de 81-1b (`codeLabel`, `listVatCodes`) ; 81-1d, fusionnée (`VatCodeSelect`, ses props et `data-testid`, `libelleOption`, `texteDeValeur`) ; et ce que
  81-5a a posé (`showVatCodeField`, `vat-entry-warnings.ts`, `vat-refusals.ts`, garde de la § 10, libellés
  réutilisables) ; l'état de la garde de 81-5a pour `VAT_CODE_KIND_NOT_AUTOMATED` et `VAT_RATE_MISSING_AT_DATE` ; les
  valeurs de `sitesTotal` et de `CANDIDATES_ATTENDUES` ; écarts au Change Log, ligne lue citée.
  *(Validation P8, recontrôle au plafond)* : greper la VALEUR de l'ancienne phrase — `grep -rnF "porte le compte d'impôt préalable" frontend/src frontend/tests docs/manual crates/kesh-i18n` et `grep -rnF "ne change la TVA que si" docs/manual frontend/src` — et réécrire **chaque** site rendu (relevés à la P8 : catalogue `fr-CH:1057`, repli `CancelReconciliationDialog.svelte:264`, commentaire `:251-260`, test `CancelReconciliationDialog.test.ts:140-142`, E2E `reconciliation-cancel.spec.ts:202-204`, `reconciliation-bancaire.tex:309`, **`administration/securite.tex:120`** ; les trois autres catalogues `:995` par leur clé), puis déclarer au Change Log la liste rendue, ligne lue citée.
- [ ] **T1 — Types, fonction d'envoi et constructeurs de corps** (tests d'abord) : `provider-review.types.ts`
  (`ProviderProposalBase.vat?: VatProposalView` — **facultatif, jamais `null`**, le serveur l'omet —,
  `ProviderAcceptResponse.accepted[].warnings?`), types des corps d'acceptation PayPal, Stripe, Wise (`vatCodeId: number |
  null` sur `fee`, `rule`, `card_group` des seuls types **envoyés** — `PaypalAcceptProposal`, `StripeAcceptProposal`,
  `WiseAcceptProposal` —, non sur les `*ProposalFields` servis par la revue, qui ne portent jamais ce champ ; la
  proposition se lit dans `vat`), `reconciliation.types.ts` (`ReconciliationCandidate.vat?`, `AcceptedProposal.warnings?`,
  `vatCodeId` du corps `rule`) ; prop `accounts` de la page commune ; la **fonction pure unique** du tableau de
  l'AC-2 (statut, choix → `vatCodeId`), dans le fichier du composant partagé ; `acceptBodies` gagne son troisième
  argument ; les trois constructeurs et le corps `rule` du rapprochement l'appliquent ; tests de corps existants mis à jour.
- [ ] **T2 — Présentation et choix** (AC-1 à AC-3) : composant partagé `VatProposalLine.svelte` (feature `provider`),
  rendu **une fois** par `ProviderReviewPage.svelte` sous la sortie de `proposalAction` (les trois pages ne changent pas
  leur snippet) et par `ReconciliationProposals.svelte` sous le candidat de règle ; chargement tolérant de la liste des
  codes et des inscriptions (`GET /vat-settings`, une lecture par chargement, C-82-5-38).
- [ ] **T3 — Refus et avertissements** (AC-4) ; **T4 — i18n** (AC-5) ; **T5 — manuel** (AC-6).
- [ ] **T6 — Captures** (AC-7) ; **T7 — E2E** (AC-8).
- [ ] **T8 — Gates** : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; E2E partiel des specs touchées
  par story ; E2E complet et `gate-ci` à la fin de l'epic.

## Dev Notes

- **Un seul composant** pour la présentation et le choix (DRY) : `VatProposalLine.svelte`, props `vat`, `codes`, `accounts`,
  `choice` (bindable), `testId`, `date` ; **le choix y est rendu par `VatCodeSelect` de 81-1d** (réglages : AC-2), jamais
  par une liste propre *(adaptation à 81-1d)* ; **un seul site de rendu par écran** (la page commune pour les trois
  prestataires). Il est dans `features/provider/` (la page commune l'emploie) et le rapprochement l'importe : le sens
  d'import `reconciliation` → `provider` est neuf (l'inverse existe, `provider-labels.ts:13`) ; il n'y a pas de cycle de
  modules tant que le composant n'importe rien de `reconciliation/`.
- **Accessibilité** : le nom accessible du sélecteur de 81-1d (prop `label`, son `aria-label` ; le composant ne rend pas
  de libellé visible), **distinct par ligne** (« Code TVA — transaction *identifiant* »), `idPrefix` unique ; s'il faut un
  libellé visible, un `<label for="<idPrefix>-vat-code">` **non enveloppant** (patron d'`AccountVatDefaultField.svelte`,
  81-1d AC-3) *(adaptation à 81-1d ; la version d'avant : un `<label class="sr-only">` par liste native, patron du retrait,
  `paypal/+page.svelte:181`)* ; le clavier est celui du combobox (81-1d) ; avis en `role="status"` ; navigation au
  clavier par l'ordre du DOM.
- **Pas de calcul de TVA à l'écran** : l'écran n'appelle ni `lineVatAmount` ni une fonction « TVA comprise » ; il lit
  les montants de `vat` (C-82-5-17). Seul le **numéro** du compte de TVA se lit dans la liste des comptes.
- **États vides et d'erreur** : société sans code actif, compte de contrepartie en devise sans `vat` (aucun sélecteur,
  C-82-5-40), société non inscrite, liste des codes illisible (aucun
  sélecteur, la ligne de TVA reste), statut illisible (choix offert, `'unknown'`), `vat` absent (rien).
- **Registres** : aucune route neuve ; RBAC inchangé (l'écran de revue est déjà réservé aux rôles qui acceptent ;
  `GET /vat-codes` et `GET /vat-settings` sont lus par ces rôles) ; multi-société : les lectures sont celles de la
  société de la session.
- **Fichiers communs** : `ProviderReviewPage.svelte` et pages des prestataires (Epic 74, corrections des
  prestataires) ; `ReconciliationProposals.svelte` (Epic 88 : 88-1b **fusionnée**, libellé `ACCOUNT_FROZEN` déjà dans
  `failed-proposal-label.ts` — 53 codes ; un refus `ACCOUNT_FROZEN` d'une acceptation codée est libellé, rien à ajouter ici) ; catalogues i18n (un bloc par story, `sitesTotal` et `CANDIDATES_ATTENDUES` recomptés après fusion).

## Notes de version

- Revue PayPal, Stripe et Wise, et propositions de règle du rapprochement : le **code TVA proposé** et la ligne de TVA
  qui sera écrite s'affichent avant l'acceptation ; un choix permet un autre code ou « Aucune ». Une société non
  inscrite à la TVA ne voit rien de changé, sauf le code hors champ ou de vente non imposable (exportation, exonération…) qu’un compte porterait par défaut. La TVA déductible d'un achat, calculée du montant payé, est annoncée « à
  comparer à la pièce » et n'est écrite que si le code est choisi.

## Choix autonomes et questions produit

Communs : fiche mère. Propres aux écrans :
- **C-82-5-17** — Un code choisi à la place du proposé n'est pas recalculé à l'écran (« calculée à l'acceptation ») :
  l'écran n'a pas le taux à la date ni le statut du code ; recalculer à l'écran dupliquerait la règle du serveur.
  Alternative : rappeler la revue pour ce choix (route de plus). Réversible.
- **C-82-5-18** (amendé en validation P1) — Le sélecteur est offert aussi sur une proposition codable sans `vat` quand la
  société a des codes actifs **et** n'est pas déclarée non inscrite (`showVatCodeField` de 81-5a) : l'utilisateur peut coder
  une contrepartie sans défaut, sans aller poser le défaut du compte. Sans code actif ou société non inscrite, rien ne
  s’affiche (écran inchangé) — *sauf* une proposition que le serveur code d’un défaut hors champ (82-5a AC-4), montrée avec
  un choix limité aux codes admis sans assujettissement (validation P4 ; *validation PA6* : `outside` et `sale` sans catégorie de taux, le prédicat `exige_l_assujettissement` du serveur, non `outside` seuls). *Alternative écartée* : l'offrir dès qu'un code existe (le jeu suisse, installé, rendrait le
  contrôle visible à une société non assujettie).
- **C-82-5-31** — La fonction d'envoi (tableau de l'AC-2) fait que `vatCodeId` est **toujours** présent dans les corps
  `fee`, `rule`, `card_group` (`null` à défaut) : ce qui est écrit est ce qui a été montré, même si un défaut est posé
  entre la revue et l'acceptation. *Alternative écartée* : omettre le champ sans `vat` (la proposition du serveur, non vue,
  pourrait coder). *Coût* : tests de corps existants modifiés. Réversible.
- **C-82-5-32** — Les codes offerts au choix sont filtrés par genre (`sale`, `purchase`, `outside`), par juridiction (`CH`), par
  méthode quand elle est connue et, `vat.method` absente, aux codes admis sans assujettissement (AC-2, *validation PA7*) ; pas par côté (vente / charge), que le serveur juge. *Alternative* : tous les codes actifs (comme
  81-5a) : écartée, un code `acquisition` offert serait refusé à coup sûr.
- **C-82-5-33** — L'état des choix vit dans la page commune et passe à `acceptBodies` en troisième argument ; le composant
  est rendu une fois par la page commune. *Alternative écartée* : un état par page de prestataire (trois copies, PayPal
  l'ayant déjà pour le retrait). Réversible.
- **C-82-5-34** — Libellés des refus dans `failedProposalLabel` (clés `reconciliation-failed-vat-*`) : un seul site pour
  les trois prestataires et le rapprochement ; 81-5a n'en fournit pas (elle montre le message du serveur).
- **C-82-5-35** (validation P2) — Application de la décision C-82-0-5 (compte de TVA = désignation des réglages de
  facturation, contrôlée par son rôle) aux écrans : l'avis `vat_account_missing` dit le **côté** (la vue ne porte pas le
  motif) et renvoie à *Administration → Facturation* (administrateur) ; le libellé du refus dit le côté **et** le motif
  (`not_configured` / `wrong_role` / `account_unusable`, un libellé chacun) quand `details` le porte. Si 82-5a garde le code générique `CONFIGURATION_REQUIRED`,
  sa branche ne lit que des `details` de TVA reconnus ; tout autre `CONFIGURATION_REQUIRED` garde le repli. *Alternative* :
  un code propre (patron `VAT_ASSISTANT_TAX_ACCOUNT_MISSING` de 82-1a) — à 82-5a d'en décider ; cette fiche suit le code
  fusionné (T0). Réversible.
- **C-82-5-36** (validation P3, droit) — **Un impôt préalable calculé ne s'écrit que sur un code choisi à l'écran.**
  *Contexte* : 82-5a (C-82-5-22) n'écrit la ligne d'impôt préalable que sur un `vatCodeId` explicite et la fait montrer
  (`taxLine.computed`, `explicitChoiceRequired`, « à comparer à la pièce ») ; or l'écran envoie toujours un `vatCodeId`
  (C-82-5-31), et une présélection du code proposé ferait écrire, par la case cochée et « Accepter » d'un lot, une TVA
  déduite sans pièce (art. 28 al. 1 LTVA) que l'utilisateur n'a pas choisie. *Retenu* : sur `explicitChoiceRequired`,
  « Sans code » est présélectionné, le code proposé est offert, et sans choix le corps porte `null`, sélecteur offert
  ou non. *Alternative écartée* : présélectionner le code avec l'avis (un clic d'acceptation vaudrait déduction).
  *Coût* : un clic de plus par achat à déduire. Réversible.
- **C-82-5-37** (validation P3 ; **tranchée à la validation P5** par C-82-5-29 de 82-5a) — Le côté (TVA due / impôt
  préalable) de l'avis `vat_account_missing` et la catégorie de l'avis `rate_missing` se lisent dans **`vat.role` et
  `vat.category`**, que 82-5a porte ; `role` ou `category` omis : avis sans côté, sans catégorie. *Écartée* : la lecture de
  la liste des codes (`kind`, `rateCategory`), qui était le repli tant que la vue ne les portait pas (une lecture de plus,
  une seconde déduction du côté). T0 relit les deux champs sur 82-5a fusionnée ; s'ils n'y sont pas, le repli de la liste
  des codes revient, au Change Log. Réversible.
- **C-82-5-38** (validation P4) — **`registration` tiré des inscriptions, une lecture par chargement.** *Contexte* : la
  rédaction précédente lisait `GET /vat-settings/status` par date distincte de la revue — une revue d’exercice en compte
  des centaines. *Retenu* : `GET /vat-settings` une fois, et le prédicat de couverture de `status_at` (inscription qui
  couvre la date) appliqué à chaque date ; année non réglée = inscrite, comme chez 81-5a. *Écartés* : la lecture par
  date (requêtes en nombre) ; une route de statut par intervalle (route neuve, hors périmètre écran). *Limite* : le
  prédicat est recopié côté écran (une comparaison de dates, testée aux bornes) ; s’il change au serveur, le test de
  82-5b ne le voit pas. Réversible.
- **C-82-5-39** (validation P4) — **La ligne suit le choix effectif** : « Sans code » choisi ou présélectionné ne montre
  jamais « dont TVA » ; une proposition d’impôt préalable reste lisible comme proposition. *Écarté* : garder la ligne de
  la proposition sous un choix « Sans code » (l’écran montrerait une TVA que le corps n’écrit pas, contraire à
  C-82-5-11). Réversible.
- **C-82-5-40** (validation P5) — **Pas de choix de code sur une contrepartie en devise.** *Contexte* : 82-5a (C-82-5-30)
  refuse un `vatCodeId` nombre sur une contrepartie en devise ; sans défaut, une telle proposition n'a pas de `vat`, et
  l'AC-2 offrait le sélecteur sur toute proposition sans `vat`. *Retenu* : l'écran jauge le compte de contrepartie de la
  proposition dans `accounts` (`isForeignCurrencyAccount`) et n'offre pas le choix ; corps `null`. *Écarté* : laisser le
  refus tomber (un choix offert que le serveur refuse à coup sûr) ; que la revue porte un drapeau (champ de plus côté
  serveur). *Limite* : compte absent de la liste (archivé) ou liste illisible → choix offert, refus libellé. Réversible.
- **C-82-5-41** (validation P5) — **Libellé du refus `vat_code_on_foreign_counterparty` dans `failedProposalLabel`**, par la
  raison de `VALIDATION_ERROR` (aide `failureReason`), non par un code neuf : même site que les refus de TVA de l'AC-4, trois
  prestataires et rapprochement servis. *Alternative* : que 82-5a donne un code propre — décision de 82-5a, déjà prise
  (code existant). Réversible.
- **C-82-5-42** (validation P5) — `card_group` : « CHF » sans « au cours du mois » (base = montant du marchand, non un
  cours mensuel) ; `fee` et `rule` en devise : « au cours du mois du paiement ». Réversible.
- **C-82-5-43** (validation P6, application de l'arbitrage de l'orchestrateur sur le L3 de la P5) — **Le lieu de réglage
  des comptes de TVA s'écrit *Administration → Facturation***, chemin du menu (groupe « Administration », entrée
  « Facturation », `+layout.svelte:191`), même forme que 82-1b (*Paramètres → TVA*, chemin du menu jusqu'à la carte
  « TVA ») et que les messages et le manuel existants ; la page s'intitule « Paramètres — Facturation ». *Écarté* :
  « Paramètres → Facturation » (aucune entrée « Facturation » sous *Paramètres*, page `settings/+page.svelte` sans carte
  de facturation : chemin introuvable). Réversible (texte).
- **C-82-5-44** (validation P6) — **La phrase d'annulation d'un rapprochement suit les lignes codées** : le manuel
  (`reconciliation-bancaire.tex:309`) et la confirmation (`reconciliation-cancel-confirm-vat`) disaient que seule une
  écriture au compte d'impôt préalable change la TVA de sa période ; une règle codée écrit désormais une ligne de TVA due
  et une base codée. Réécrits ici (82-5b est la story qui rend la phrase fausse pour la règle). *Écarté* : une issue à
  part (la phrase resterait fausse à la release de 82-5). Réversible (texte).
- **C-82-5-45** (validation P7) — Propagation de C-82-5-44 aux sites qui épinglent l'ancienne phrase : l'E2E `reconciliation-cancel.spec.ts:202-204` et le commentaire de `vatText` (`CancelReconciliationDialog.svelte:252-258`) sont mis à jour dans la story ; le texte neuf des quatre locales est écrit à l'AC-5. *Signalé hors fiche* : la phrase « ils ne portent aucune ligne de TVA » (règlement, paiement fournisseur, règlement groupé ; `vatText` non montré pour eux, manuel `reconciliation-bancaire.tex:306-308`) ne vaut que jusqu'au mode reçu (conception § 1.5 : le règlement porte alors des lignes de transfert, `vat_base_amount`) — la story du mode reçu (TVA-6, TVA-7) la réécrit avec son code. Réversible (texte).

- **C-82-5-46** *(adaptation à 81-1c et 81-1d, 2026-12-05)* — **Le choix du code est le sélecteur partagé de 81-1d,
  sur une liste lue sans date.** *Contexte* : la décision de conception de 81-1c (§ 4) factorise le choix d'un code dans
  un seul composant ; une revue de prestataire couvre des centaines de dates, et C-82-5-38 a déjà écarté une lecture par
  date. *Retenu* : `VatCodeSelect` dans `VatProposalLine` (`codes` privés de ce que le serveur refuserait — AC-2, *Réglages du sélecteur* —, `method` de
  `vat`, `accountType` du compte de contrepartie, proposition par `provenance`, « Sans code » = « Aucune »), sur la liste
  de `GET /vat-codes` lue **une fois, sans date** : le libellé du sélecteur est alors « nom clair (CODE · chiffre posé) »,
  **sans taux** (variante prévue par 81-1d, AC-1.3) — le montant de TVA, lui, vient du serveur sur la ligne (AC-1).
  *Alternatives* : un chargeur `CodesALaDate` par date distincte (des centaines de lectures, écarté comme pour
  C-82-5-38) ; un par année de la revue (quelques lectures, taux juste sauf changement en cours d'année) — repli si le
  mainteneur veut le taux au libellé. *Réversible* : oui (affichage).

- **C-82-5-47** *(validation PA1, adaptation à 81-1c)* — **Le sélecteur est posé à la juridiction du décompte suisse** :
  `jurisdiction = 'CH'`. *Contexte* : 81-1c donne une juridiction à chaque code ; sans elle, `VatCodeSelect` offre sous
  « Autres codes… » les codes actifs de toute juridiction, alors que les prestataires et les règles écrivent le décompte
  suisse et que 82-5a ne propose aucun code étranger. *Écarté* : laisser `null` (un code étranger offert, que le décompte
  ne sait pas porter). *Limite* : quand une juridiction étrangère sera tenue (TVA-1.4), cette valeur devient celle du compte
  ou de la société. *Amendé en validation PA6* : le filtre de juridiction s'applique aussi à la liste `codes` passée au
  sélecteur (AC-2), non au seul `optionsDuSelecteur` ; un code étranger n'est ainsi offert nulle part, pas même gardé comme
  valeur, et « non offert » se réduit à « absent de `codes` » (AC-1), un seul critère pour la ligne « TVA : *nom*
  (*CODE*) » et pour l'avis sans invitation. *Écarté* : garder le code étranger dans `codes` et décrire son exception de
  valeur (`vat-code-select.ts:133-136`), source des retouches des validations PA2 à PA5 pour un cas que seules les fixtures
  atteignent. Réversible.
- **C-82-5-48** *(validation PA1, « une fois »)* — **Le code et sa provenance ne s'écrivent qu'une fois.** Offert, le champ
  du sélecteur (« Selon compte : … ») les dit et la ligne commence aux montants ; code absent de la liste (liste
  illisible — le seul cas, pour une ligne codée, où le choix n'est pas offert —, ou code supprimé entre deux lectures,
  champ « #*id* ») : la ligne dit « TVA : *nom* (*CODE*) » par `codeLabel({ label: vat.label })` et `vat.code`, sans
  provenance (aucune clé de provenance neuve, aucune seconde formulation de « défaut du compte »). *(Amendé en
  validation PA2 : la rédaction de la PA1 faisait reprendre `texteDeValeur` par la ligne non offerte, qui, sur la liste
  vide de ce cas, ne rend que « #*id* », `vat-code-select.ts:274`.)* *Écarté* : la ligne qui répète le code sous le champ (deux textes à
  tenir identiques, et la provenance dite deux fois). Réversible (affichage).

Questions :
- **Q-82-5-31** — *Levée à la validation P2* : 82-5a (C-82-5-12 révisé à sa P1) écrit les frais et l'écart de change d'un
  paiement par carte groupé **sans code** — rien n'est codé sans avoir été montré. L'écran le dit sous le choix et le
  manuel l'écrit (AC-2, AC-6) ; le recodage (82-3) les reprend. Option laissée : que 82-5a expose un jour un `vat` par
  ligne de frais (hors de cet epic).

## Dev Agent Record

### Agent Model Used

Agent de développement (mode non interactif), 2026-12-06.

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/epic-82/e825b/` : `final.log` (nextest), `fmt-final.log`,
`clippy-final.log`, `final2/front-*.log` (gate frontend), `e2e-final/e2e.log` (E2E partiel), `e2e-dev/e2e.log`
(premier passage E2E), captures `captures/82-5b-*.png` (thème clair, quatorze).

### Completion Notes List

**Gates réellement exécutés** (place 2, serveur dev4) :

- `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert — au commit
  `0bb7a9037` (reprise de l'epic) ; le dernier commit de code (`42d3137f5`) ne touche que le frontend.
- **nextest complète** (`nextest.sh 5b final`, profil ci, base remise à zéro) au commit `0bb7a9037` : **8089 exécutés,
  8089 passés, 21 ignorés** (1529,6 s). Aucun fichier Rust modifié par la story ; les catalogues `kesh-i18n` et le
  manuel, que des gardes Rust lisent, l'étaient. Non rejouée après `42d3137f5` (frontend seul).
- **Gate frontend** (`front.sh 5b final2`) au dernier commit de code `42d3137f5` : `check` 0 erreur (31
  avertissements préexistants, aucun dans les fichiers de la story), `lint-i18n-ownership` vert, **Vitest 430
  fichiers, 7757 tests passés**, `build` vert. Le passage précédent (`final`, à `0bb7a9037`) rendait 30 rouges — tests
  des trois pages de prestataires (mock d'i18n sans `i18nLocale`, corps sans `vatCodeId`) et garde
  `fx-account-filter-inventory` (deux props `accounts` sans exemption) —, corrigés par `42d3137f5`.
- **E2E partiel** (`e2e.sh 5b e2e-final`) à `42d3137f5` : **34 passés, 0 échec** — neuves `provider-vat-review.spec.ts`
  (4) et `reconciliation-vat-rule.spec.ts` (4), touchée `reconciliation-cancel.spec.ts` (4), et les specs des écrans
  modifiés : `reconciliation-priority`, `reconciliation-rules`, `paypal-import`, `stripe-import`, `wise-import`. Le
  premier passage (`e2e-dev`) rendait 4 rouges, tous du test (montant relu `"8.1000"` comparé à `"8.10"` ; `DELETE`
  d'une règle en `204` lu comme du JSON), corrigés dans `cd45f3e2c`.

**Tests d'abord** : tests des fonctions pures (`vat-proposal.test.ts`, `registrationAt`), des constructeurs de corps,
de la page commune (`ProviderReviewPage.vat.test.ts`), du rapprochement et des libellés de refus écrits avant le code
et constatés rouges ; le test du composant `VatProposalLine` a été écrit juste après lui (écart, sans effet).

**Écarts à la fiche** :

- Libellé de la méthode : `vatMethodLabel` (`shared/utils/vat-method-label.ts`, 81-6) ; le `methodLabel` de
  `vat-settings-labels.ts:84` cité n'existe plus.
- Refus libellés : 67 codes au module (53 + 14), 66 au test `EXPECTED_KEYS` (C-82-5b-1) ; onze refus de fond, rang
  6 bis de 81-1c compris (C-82-5b-2).
- Les lectures de la liste des codes et des inscriptions ne retardent pas la revue (C-82-5b-4).
- E2E : comptes neufs portant le défaut, non un défaut posé puis effacé (C-82-5b-7) ; états de l'AC-7 sur revue
  simulée (C-82-5b-8) ; scénario (4) au rapprochement (sans choix), scénario (3) PayPal CHF sur l'achat au code
  choisi. La capture TDFN, sur revue simulée, montre la marque « (hors méthode) » du code de fixture (le serveur
  proposerait l'équivalent pour la méthode).
- Compteurs recomptés par les gardes : `sitesTotal` 4553 → 4601 sur la branche, **4634** après reprise de l'epic
  (4586 + 48) ; `CANDIDATES_ATTENDUES` 211 → 215, **217** après reprise (`conforme` 192, `ecartee` 25).
- Garde de 81-5a (§ 10) : rien à classer — 82-5a documente ses refus hors du tableau (`vat-refusals.test.ts:31-35`).
- `docs/api-external.md` inchangé : aucun contrat neuf (la § « Le code TVA de la contrepartie à l'acceptation » de
  82-5a décrit déjà `vat`, `vatCodeId` et les refus).

**Choix** : C-82-5b-1 à C-82-5b-8 au registre de l'epic.

### File List

Frontend :
- `frontend/src/lib/features/provider/vat-proposal.ts`, `vat-proposal.test.ts`, `VatProposalLine.svelte`,
  `VatProposalLine.test.ts`, `VatAcceptWarnings.svelte`, `ProviderReviewPage.vat.test.ts` (neufs) ;
  `ProviderReviewPage.svelte`, `provider-review.types.ts`
- `frontend/src/lib/features/{paypal,stripe,wise}/*-review.ts`, `*-review.test.ts`, `*.types.ts`
- `frontend/src/lib/features/reconciliation/{ReconciliationProposals.svelte,ReconciliationProposals.test.ts,reconciliation.types.ts,failed-proposal-label.ts,failed-proposal-label.test.ts,CancelReconciliationDialog.svelte,CancelReconciliationDialog.test.ts}`
- `frontend/src/lib/features/vat-codes/{vat-code-visibility.ts,vat-code-visibility.test.ts}`
- `frontend/src/lib/shared/{i18n-keys.test.ts,i18n-libelle-en-dur.test.ts}`
- `frontend/src/routes/(app)/reconciliation/{paypal,stripe,wise}/+page.svelte` et leurs `*-page.test.ts`
- `frontend/tests/e2e/provider-vat-review.spec.ts`, `reconciliation-vat-rule.spec.ts` (neufs),
  `reconciliation-cancel.spec.ts`

Catalogues : `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` (bloc `## Story 82-5b`, 48 clés ;
`reconciliation-cancel-confirm-vat` réécrite).

Manuel FR (`.tex` seul) : `utilisateur/import-bancaire.tex` (§ « Le code TVA à l'acceptation »,
`sec:tva-acceptation` ; quatre phrases « aucun code TVA » réécrites), `utilisateur/reconciliation-bancaire.tex`
(code TVA d'une règle ; phrase d'annulation), `administration/securite.tex` (phrase d'annulation).

Registres : `epic-82-choix-autonomes.md`, `sprint-status.yaml`, cette fiche.

## Change Log

- 2026-12-05 — Fiche créée (fille 82-5b de la mère découpée). Statut `drafted`.
- 2026-12-05 — **Validation P1** (passe de revue adversariale, contexte frais ; rapport hors dépôt). Décompte avant
  remédiation : **0 CRITICAL, 1 HIGH, 7 MEDIUM, 5 LOW**. Remédié : (H1) corps d'acceptation : tableau « ce que l'écran envoie »
  (jamais le code proposé d'un genre non automatisé, jamais le champ absent — C-82-5-31) ; (M1) choix offert seulement si
  `showVatCodeField` (société non inscrite : écran inchangé) et codes filtrés par genre et méthode (C-82-5-18 amendé,
  C-82-5-32) ; (M2) où vit l'état des choix, rendu unique par la page commune, troisième argument de `acceptBodies`
  (C-82-5-33) ; (M3) libellés de refus à écrire ici (81-5a n'en fournit pas), garde de la § 10 de 81-5a,
  `failed-proposal-label.test.ts` (52) recompté (C-82-5-34) ; (M4) avertissements : la page retient les acceptées, table
  de 81-5a ; (M5) AC-1 : `codeLabel`, `methodLabel`, comptes, texte « TVA comprise » limité à TDFN et taux forfaitaire ;
  (M6) frais d'un groupe Wise non montrés (limite écrite, Q-82-5-31) ; (M7) E2E : bon patron de spec, prérequis TVA et
  nettoyage d'une base partagée ; LOW : garde `i18n-libelle-en-dur`, préfixes de clés, sens d'import du composant,
  accessibilité et états vides, manuel (mode reçu). Statut laissé `drafted` (MEDIUM rendus).
- 2026-12-05 — **Validation P2** (passe de revue adversariale, contexte frais ; fiche 82-5a relue dans son état après sa
  P1, décision C-82-0-5 appliquée ; rapport hors dépôt). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 4 MEDIUM,
  10 LOW**. Remédié : (M1) frais et écart d'un `card_group` écrits **sans code** par 82-5a (C-82-5-12 révisé) — texte sous
  le choix, manuel, Q-82-5-31 levée ; (M2, recyclage de la P1) la page commune ne charge pas les comptes du plan : prop
  neuve `accounts` ; (M3) C-82-0-5 : compte de TVA désigné dans les réglages de facturation, contrôlé par son rôle — avis
  par côté renvoyant à *Paramètres → Facturation*, libellé du refus par côté et motif, code relu à T0, prérequis E2E
  (désignations posées puis rétablies), C-82-5-35 ; (M4, recyclage de la P1) E2E PayPal monté sur un compte EUR,
  contrepartie non codée : compte et CSV CHF. LOW : `reload()` et non `loadReview`, `lib.rs:1356`, total 52 au
  commentaire de module et au titre du test, partition de `CANDIDATES_ATTENDUES`, correspondance statut → `registration`
  de 81-5a, date de la proposition, `vat` facultatif et `vatCodeId` sur les seuls corps envoyés, compte rendu du
  rapprochement (`:633`), `$line` des avertissements, « TVA comprise » d'un code `outside`, Stripe `fee` seul. Signal de
  splitting déclaré (deux MEDIUM nés de la P1), découpage non recommandé (deux modules, sévérité décroissante). Signalé
  hors fiche : 82-5a (C-82-0-5 à appliquer ; garde de la § 10 de 81-5a). Statut laissé `drafted` (MEDIUM rendus).
- 2026-12-05 — **Validation P3** (passe de revue adversariale, contexte frais ; fiche 82-5a relue dans son état après sa
  P3, code relu au worktree aux lignes citées : `ProviderReviewPage.svelte:99`, `:250`, `:266`, `:348`, `:358`,
  `ReconciliationProposals.svelte:224`, `:633`, `failed-proposal-label.test.ts:134`, `lib.rs:1356`, `VatCodeResponse`
  `vat_codes.rs` ; fiches 81-4b, 81-5a ; rapport hors dépôt). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  4 MEDIUM, 3 LOW**. Remédié : (M1) `taxLine.computed` et `explicitChoiceRequired` de 82-5a (P2) absents de la fiche : l'écran
  présélectionnait le code d'un achat et l'envoyait, d'où une TVA déductible calculée sans pièce écrite par la seule
  acceptation d'un lot → avis « à comparer à la pièce », « Sans code » présélectionné, corps `null` sans choix, ligne du
  tableau de l'AC-2, tests, E2E (4), captures, manuel, Notes de version, C-82-5-36 ; *origine : remédiation de la P2 de
  82-5a, reportée ici, non recyclage de 82-5b* ; (M2) motif `account_unusable` de 82-5a (P3) absent des libellés du refus
  (AC-4, C-82-5-35, manuel, tests) ; *origine : remédiation de la P3 de 82-5a* ; (M3) paragraphe « Garde de 81-5a » périmé
  (disait que 82-5a porte ses refus au tableau de la § 10 et que la garde rougit à sa fusion) alors que 82-5a les documente
  dans les sections d'acceptation (C-82-5-26) → 82-5b n'a rien à classer sauf repli constaté à T0 ; *origine : texte de la
  P2 dépassé par la P3 de 82-5a (recyclage)* ; (M4) le côté de l'avis `vat_account_missing` et la catégorie de l'avis
  `rate_missing` ne sont pas dans la vue : lus dans la liste des codes (`kind`, `rateCategory`), avis sans côté ni
  catégorie si la liste est illisible, C-82-5-37 ; *origine : conception d'origine de la fiche*. LOW : scénario E2E
  d'achat, captures et Dépendances (forme de la vue) complétés ; formulation de la parenthèse « dix de 81-4b » laissée
  (liste exacte vérifiée sur 81-4b : dix codes, `VAT_PERIOD_FILED` étant futur). Remédiations d'une passe précédente
  relues au code (axe 1) : prop `accounts` (les trois pages chargent `fetchAccounts`, `paypal` `:118`, `stripe` `:88`,
  `wise` `:67`), désignations des réglages et avis par côté, E2E CHF avec ligne EUR `foreign_counterparty`, frais
  `card_group` sans code : justes ; aucun MEDIUM n'en vient. Signal de splitting : aucun (deux modules, recyclage nul
  côté 82-5b). Statut laissé `drafted` (MEDIUM rendus ; passe suivante requise).
- 2026-12-05 — **Validation P4** (passe de revue adversariale, contexte frais ; fiche 82-5a relue dans son état après
  sa P4 — C-82-5-27, `EchecCodage`, transactions en devise — ; code relu au worktree : `ProviderReviewPage.svelte:99`,
  `:265-267`, `:348`, `:358`, `:591`, `provider-labels.ts:104`, `failed-proposal-label.ts:144`, `:154`, `:347`,
  `:675-676`, `fx-lines.ts:502-505`, `vat_codes.rs:85-102`, `vat_settings.rs:89-91`, `vat-settings.api.ts:29`, `:34`,
  `lib.rs:1356`, `:1360`, `:1364`, `provider_accept.rs:1572-1575`, `ReconciliationProposals.svelte:132`, `:224`,
  `:256`, `:607`, `:633`, `:850`, `:1101` ; fiches 81-4b (rang `line` 1-based), 81-5a (AC-1, avertissements) ; rapport
  hors dépôt). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 6 MEDIUM, 3 LOW**. Remédié : (M1) la ligne montrait
  la proposition (« dont TVA … ») sous un choix « Sans code », présélectionné sur `explicitChoiceRequired` — l'écran
  annonçait une TVA que le corps n'écrit pas → la ligne suit le choix effectif, une fonction pure à côté de la fonction
  d'envoi, C-82-5-39 ; *origine : remédiation de la P3 (C-82-5-36), sur un manque d'origine (aucune forme « Sans code »)* ;
  (M2) montants de la vue en CHF (82-5a P4, C-82-5-27 : transaction en devise codée sur son CHF) affichés sans devise
  à côté d'un montant de transaction en EUR → « CHF » et « au cours du mois », manuel (limite « devise » précisée),
  captures, tests ; *origine : remédiation de la P4 de 82-5a* ; (M3) E2E (3) : « une ligne EUR rend
  `foreign_counterparty` » faux — seule la devise du compte de contrepartie compte → cas EUR sur contrepartie CHF codé,
  cas contrepartie EUR non codé ; *origine : remédiation de la P2 (M4) — recyclage* ; (M4) `$line` = « rang serveur +
  1 » alors que `line` est déjà 1-based (81-4b, `formIndexOfServerLine`) → `line` tel quel, et rendu par la fonction
  de `vat-entry-warnings.ts` (aucun second site de gabarit) ; *origine : remédiation LOW de la P2 — recyclage* ; (M5)
  `registration` lu par `GET /vat-settings/status` une fois par date distincte (des centaines de requêtes pour une
  revue d'exercice) → une lecture de `GET /vat-settings` et le prédicat de couverture de `status_at`, C-82-5-38 ;
  *origine : remédiations des P1 et P2 (C-82-5-18 amendé, correspondance de 81-5a)* ; (M6) une société non assujettie
  à défaut hors champ reçoit `vat` `coded` (82-5a AC-4) : « aucun contrôle neuf » et « rien de changé » étaient faux,
  et le choix aurait offert des codes imposables refusés → ligne et choix montrés, codes `outside` seuls sans
  `method`, captures, Notes de version, C-82-5-18 précisé ; *origine : conception d'origine de la fiche (P1)*. LOW
  remédiés : aides `failureRole` / `failureReason` nommées (DRY) ; libellé de catégorie de taux (T0) ; T0 complété.
  Axe 1 (remédiations de la P3) : libellés des trois motifs, paragraphe « Garde de 81-5a » (conforme à C-82-5-26 de
  82-5a), côté et catégorie lus dans la liste des codes (`kind`, `rateCategory` au code de `VatCodeResponse`, liste
  des codes actifs par défaut) : justes ; l'avis « à comparer à la pièce » et la présélection : justes au corps, mais
  M1 en vient. Signal de découpage : **déclaré** (sévérité MEDIUM égale ou supérieure à la P3 ; M1, M3, M4, M5 naissent
  de remédiations antérieures) ; découpage non recommandé : deux modules, défauts distincts d'une passe à l'autre,
  aucun ne revient sous une autre forme ; au mainteneur d'en juger. Statut laissé `drafted` (MEDIUM rendus ; passe
  suivante requise).
- 2026-12-05 — **Validation P5** (passe de revue adversariale, contexte frais ; fiche 82-5a relue dans son état après sa
  P5 — `category` et `role` de `VatProposalView` (C-82-5-29), refus `VALIDATION_ERROR` `vat_code_on_foreign_counterparty`
  (C-82-5-30), CHF au mois de `payment_date` ; code relu au worktree : `ProviderReviewPage.svelte:99`, `:250`, `:265-267`,
  `:348`, `:358`, `:591`, `failed-proposal-label.ts:49-52`, `:108-113`, `:599`, `failed-proposal-label.test.ts:133-134`,
  `provider_accept.rs:1572-1575`, `vat_settings.rs:89-91`, `vat-settings.api.ts:29`, `lib.rs:1356`, `:1360`,
  `accounts.types.ts:104`, `fx-lines.ts:502-505`, `wise.rs:364`, `paypal/+page.svelte:179`, `:245`, `:250`,
  `wise/+page.svelte:109`, `stripe/+page.svelte:154`, `ReconciliationProposals.svelte:132`, `:224`, `:256`, `:607`, `:633`,
  `:830-853`, `:1101`, `import-bancaire.tex:453`, `:577`, `:619`, `:646` ; `sitesTotal` 4317 (`i18n-keys.test.ts:1458`) et
  `CANDIDATES_ATTENDUES` 195 (`i18n-libelle-en-dur.test.ts:561`, partition `:1081`) recomptés, inchangés ; rapport hors
  dépôt). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 3 LOW**. Remédié : (M1) le refus
  `VALIDATION_ERROR` `vat_code_on_foreign_counterparty` n'avait aucun libellé (la branche rend « Erreur de validation » pour
  toute raison) → libellé par raison, clé `reconciliation-failed-vat-code-on-foreign-counterparty`, commentaire de tête
  amendé, test propre, C-82-5-41 ; *origine : remédiation de la P5 de 82-5a, signalée hors fiche* ; (M2) le `<select>`
  était offert sur toute proposition sans `vat`, y compris sur un compte de contrepartie en devise sans défaut, où le
  code choisi est refusé à coup sûr → choix non offert via `accounts` et `isForeignCurrencyAccount`, corps `null`, tests,
  captures, C-82-5-40 ; *origine : conception d'origine de l'AC-2, rendue visible par la P5 de 82-5a (C-82-5-30)* ; (M3) côté
  et catégorie des avis lus dans la liste des codes alors que 82-5a porte `vat.role` et `vat.category` → lus dans la vue,
  Dépendances, AC-1, tests, T0, C-82-5-37 tranchée ; *origine : remédiation de la P5 de 82-5a (signalée hors fiche)* ;
  (M4) « au cours du mois » dit d'un `card_group` dont la ligne principale n'est pas en CHF, alors que sa base CHF est le
  montant du marchand → réservé à `fee` et `rule`, « du paiement », captures, tests, C-82-5-42 ; *origine : remédiation de
  la P4 (M2) de cette fiche — recyclage* ; (M5) quatre phrases du manuel (`import-bancaire.tex:453`, `:577`, `:619`, `:646`)
  disent « aucun code TVA » et deviennent fausses → AC-6 les nomme et les réécrit ; *origine : conception d'origine*.
  LOW : (L1) forme de la ligne d'un code d'impôt préalable choisi, dite par l'AC-1 comme « n'est écrite que si vous
  choisissez » (faux une fois choisi) → forme dite (AC-1, AC-2) ; *origine : remédiation de la P4 (C-82-5-39) — recyclage* ;
  (L2) le type de l'état des choix confondait « aucun choix » et « Sans code » → `Map`, clé absente ≠ `null` ; *origine :
  remédiation de la P4 — recyclage* ; (L3) « Paramètres → Facturation » alors que le titre de la page est « Paramètres —
  Facturation » et que le libellé existant dit « Administration → Facturation » : **non remédié** (libellé commun aux
  fiches 82-1 et 82-5, à uniformiser par le mainteneur). Axe 1 (remédiations de la P4) relu au code : ligne qui suit le choix
  effectif et fonction d'envoi jumelle (C-82-5-39) justes hors L1 ; `fx-lines.ts:502-505` et `line` 1-based justes ;
  une lecture de `GET /vat-settings` et prédicat de couverture justes (`vat_settings.rs:89-91`, `statut_a_la_date`,
  `vat_settings.rs` du noyau) ; non-assujetti à défaut hors champ, codes `outside` seuls : juste ; scénario E2E (3) contrepartie
  CHF / EUR : juste (`provider_accept.rs:1572-1575`) ; M4 et L1, L2 en viennent. Signal de découpage : **déclaré** (cinq
  MEDIUM, dont M1 et M3 nés de la P5 de 82-5a, M4 recyclage de la P4) ; découpage non recommandé : deux modules, sévérité
  décroissante (6 → 5), défauts distincts. Statut laissé `drafted` (MEDIUM rendus ; passe suivante requise).
- 2026-12-05 — **Validation P6** (passe de revue adversariale, contexte frais ; mère 82-5 et fiche 82-5a relues ; code relu
  au worktree : `+layout.svelte:191` (`nav-invoicing` sous `nav-administration`, `adminOnly`), `settings/invoicing/+page.svelte:447`,
  `:451` (« Paramètres — Facturation »), `settings/+page.svelte` (aucune carte de facturation), `failed-proposal-label.ts:49-52`,
  `:108-113`, `:144`, `:154`, `:236`, `:266-270`, `:545`, `:576`, `:599`, `:695`, `failed-proposal-label.test.ts:133-134`,
  `wise.rs:142`, `:287-289`, `:325-329`, `:364`, `accounts.types.ts:104`, `wise-review.ts:33`, `:47`, `paypal.types.ts:69-70`,
  `ProviderReviewPage.svelte:99`, `:250`, `:265-267`, `:348`, `:358`, `:367`, `:591`, `ReconciliationProposals.svelte:132`,
  `:142-165`, `:224`, `:256`, `:607`, `:633`, `:830`, `:1101`, `CancelReconciliationDialog.svelte:263`,
  `CancelReconciliationDialog.test.ts:141-142`, `import-bancaire.tex:400`, `:453`, `:523`, `:577`, `:583`, `:619`, `:646`,
  `reconciliation-bancaire.tex:257`, `:305-311`, `lib.rs:349`, `:363`, `:1356`, `:1360`, `vat_settings.rs:89-91`,
  `i18n-keys.test.ts:1458` (4317), `i18n-libelle-en-dur.test.ts:561` (195), `:1081` ; rapport hors dépôt). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW**. Remédié : (M1) la phrase d'annulation d'un rapprochement — manuel
  `reconciliation-bancaire.tex:309` et clé `reconciliation-cancel-confirm-vat` (quatre locales, repli
  `CancelReconciliationDialog.svelte:263`, test `:141-142`) — dit que seule une écriture au compte d'impôt préalable change
  la TVA de sa période, faux dès qu'une règle écrit une ligne de TVA due → réécrite (AC-5, AC-6, AC-8, C-82-5-44) ;
  *origine : conception d'origine de l'AC-6 (le relevé de la P5 ne cherchait que « aucun code TVA »), non recyclage*.
  LOW remédiés : (L1) axe 0, lieu de réglage *Administration → Facturation* (chemin du menu, même forme que 82-1b,
  messages et manuel existants ; page « Paramètres — Facturation »), C-82-5-43, Contexte ; (L2) `wise.rs:364` (P5) hors
  sujet → `wise.rs:287-289` (`CardGroupJudgement::Valid { merchant_chf }`, `merchantAmount`) ; *origine : remédiation de la
  P5* ; (L3) commentaire de `failedProposalLabel` (`:266-270`, codes dont `details` est lu) à amender comme celui de tête ;
  *origine : remédiation de la P5 (propagation)* ; (L4) réactivité de la `Map` des choix (`SvelteMap` ou `Map` remplacée,
  patron `failedTx`) et même sémantique (clé absente ≠ `null`) pour l'état du rapprochement (AC-3) ; *origine : remédiation
  de la P5*. Axe 1 (remédiations de la P5) relu au code : libellé par raison de `VALIDATION_ERROR` (`:599`, `failureReason`
  `:144`), `<select>` non offert sur contrepartie en devise (`isForeignCurrencyAccount` `:104`, champs `feeAccountId` et
  `counterpartyAccountId` présents aux trois prestataires), `vat.role` et `vat.category` (82-5a C-82-5-29), « au cours du
  mois du paiement » réservé à `fee` et `rule` (82-5a : `merchant_chf` du jugement pour un `card_group`), quatre phrases
  du manuel (`:453`, `:577`, `:619`, `:646`), forme de la ligne d'impôt préalable choisi, `Map` des choix : justes hors
  L2 à L4 ; aucun MEDIUM n'en vient. Signal de découpage : aucun (deux modules ; sévérité décroissante 5 → 1 MEDIUM ;
  le MEDIUM n'est pas un recyclage). Signalé hors fiche : la même phrase vaut pour une écriture saisie au journal codée
  en TVA due (81-5a, 81-5b), que 82-5b réécrit pour tous. Statut laissé `drafted` (un MEDIUM rendu ; passe suivante requise).
- 2026-12-05 — **Validation P7** (passe ciblée, une lentille : régressions du commit de la P6 ; contexte frais). Relus au code :
  `CancelReconciliationDialog.svelte:252-264` (`vatText`, montré pour `kind === 'entry'` ou absent seulement),
  `CancelReconciliationDialog.test.ts:141-142`, `reconciliation-cancel.spec.ts:202-204`, quatre catalogues
  (`fr-CH:1009`, `de-CH:947`, `it-CH:947`, `en-CH:947`), `reconciliation-bancaire.tex:305-311`, `+layout.svelte:162-191`
  (`nav-invoicing` sous `nav-administration`, `adminOnly`), `settings/invoicing/+page.svelte:447`, `failed-proposal-label.ts:266-270`,
  `:545`, `:576`, `:695`, `facturation.tex:244`, `wise.rs:287-289`, `ReconciliationProposals.svelte:142-165`, conception § 1.5.
  Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW**. (M1) l'E2E `reconciliation-cancel.spec.ts:202-204`
  épingle l'ancienne phrase et la P6 ne l'a pas listé : il rougirait à l'E2E complet du dernier commit ; le commentaire de
  `vatText` (`:252-258`) la répète aussi, et le texte neuf des trois locales autres que fr n'était pas écrit → AC-5 (propagation
  et textes des quatre locales), AC-8, C-82-5-45 ; *origine : remédiation de la P6 (propagation incomplète, un site non grepé),
  non conception d'origine*. (L1) la phrase « aucune ligne de TVA » des règlements cesse d'être vraie au mode reçu (§ 1.5) :
  hors périmètre de 82-5b, signalée à C-82-5-45 pour la story du mode reçu. Justes, sans finding : lieu *Administration →
  Facturation* (menu et titre de page, trois messages et manuel), `wise.rs:287-289`, commentaire `:266-270`, `Map` des choix,
  vérité de la nouvelle phrase pour toute écriture propre (règle, éclatement, rapprochement manuel, journal, assistant
  d'achat, prestataire). Signal de découpage : aucun (deux modules ; le MEDIUM vient d'un recyclage de la P6, défaut distinct,
  sévérité 1 MEDIUM → 1 MEDIUM, déclaré). Statut laissé `drafted` (un MEDIUM rendu ; passe suivante requise).
- 2026-12-05 — **Validation P8** (passe ciblée, une lentille : régressions du commit de la P7 ; contexte frais ; dernière
  passe permise). Relus au code : `CancelReconciliationDialog.svelte:251-265` (commentaire de `vatText` `:251-260`, repli
  `:264`), `CancelReconciliationDialog.test.ts:140-142`, `reconciliation-cancel.spec.ts:202-204`, quatre catalogues
  (`fr-CH:1009`, `de-CH:947`, `it-CH:947`, `en-CH:947`), `reconciliation-bancaire.tex:309`,
  `administration/securite.tex:120`, `i18n-keys.test.ts:1303` (nomme la clé, sans le texte : rien à changer). Relevé :
  `grep -rnF "porte le compte d'impôt préalable"` et `grep -rnF "Si cette écriture porte"` sur `frontend/src`,
  `frontend/tests`, `docs/manual`, `crates/kesh-i18n` ; aucune occurrence dans les manuels de, en, it ni dans les gardes Rust.
  Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW**. (M1) le manuel d'administration
  (`securite.tex:120` : « Le rapprochement d'une écriture propre (…) ne change la TVA que si cette écriture porte le compte
  d'impôt préalable ») répète la phrase devenue fausse, et la fiche le disait « inchangé » ; *origine : recyclage de la
  propagation des P6 et P7 (un site non grepé), non conception d'origine*. **Renvoyé au développement, sans prescription
  neuve** (plafond) : AC-6 nomme le site, et T0 grepe la valeur de l'ancienne phrase et réécrit chaque site rendu.
  (L1) repli cité `:263` pour `:264` (la ligne `:263` porte la clé) : corrigé à l'AC-5. Justes, sans finding : textes neufs
  des quatre locales (vocabulaire MWST, IVA, VAT des catalogues), lignes de l'E2E, note sur le mode reçu (C-82-5-45).
  **Clôture au plafond** (CLAUDE.md, § La passe ciblée) : le recontrôle de M1 se fait à T0 et se déclare au Change Log,
  ligne lue citée ; l'agent n'a remédié que par renvoi. Signal de découpage : aucun (deux modules ; recyclage déclaré,
  sévérité 1 MEDIUM → 1 MEDIUM, défauts distincts). Statut : `ready-for-dev` — validation close au plafond (P8),
  recontrôle à T0.
- 2026-12-05 — **Adaptation à 81-1c et 81-1d (orchestrateur)**. 81-1c (codes lisibles, `atDate`, juridiction) et 81-1d
  (sélecteur partagé `VatCodeSelect`) sont fusionnées dans la branche de l'epic ; relu au code :
  `VatCodeSelect.svelte:39-66` (props), `:261` (`data-testid`), `vat-code-select.ts:109`, `:162`, `:264`,
  `vat-codes.api.ts:29`, `AccountVatDefaultField.svelte` (`<label for>` non enveloppant), `JEU_SUISSE` `vat_codes.rs:431`.
  Changements : Dépendances (81-1b, 81-1c, 81-1d fusionnées) ; AC-1, libellé du code par `libelleOption`, provenance
  dite par le sélecteur quand le choix est offert (un seul lieu) ; AC-2, le `<select>` devient `VatCodeSelect` (réglages
  écrits : `codes` privés des genres refusés, `method`, `accountType` du compte de contrepartie, `value` = choix effectif,
  `provenance`, `accountDefault`, `idPrefix`, `onchoose`), « Sans code » = « Aucune » du sélecteur et les deux avis disent
  « Aucune » ; tableau de l'envoi et AC-3 inchangés sur le fond ; AC-5, aucune clé du sélecteur recréée ; AC-7 et AC-8,
  « `<select>` » → sélecteur, E2E et Vitest sans ancien nom de code (codes retrouvés par genre, catégorie et chiffre via
  l'API du catalogue), pilotés par les `data-testid` du sélecteur ; Dev Notes (composant, accessibilité par `label` et
  `<label for>` non enveloppant) ; T0 ; choix C-82-5-46 (liste sans date, libellé sans taux). Choix C-82-5-18, C-82-5-36,
  C-82-5-40 : « `<select>` » lu « sélecteur », fond inchangé. Modules : inchangés. Statut : `ready-for-dev` (inchangé) ;
  l'adaptation touche l'AC-2 (choix et sa présentation) : une passe de validation complète est conseillée.
- 2026-12-05 — **Validation PA1** (passe complète de revue adversariale, contexte frais, série de l'adaptation à 81-1c et
  81-1d, hors du compte des huit passes d'origine ; rapport hors dépôt). Relus au code de `HEAD` : `VatCodeSelect.svelte:39-66`
  (props), `:261`, `:305` (`data-testid`), `vat-code-select.ts:109-130` (filtre de juridiction `:119`), `:162`, `:264`,
  `vat-code-visibility.ts:36` (`showVatCodeField`, déjà au code), `vat-codes.types.ts` (`atDate`, `jurisdiction`),
  `vat-codes.api.ts:29` (`includeInactive=true`), `jeu-suisse.test-helper.ts`, `accounts.types.ts:106` (`defaultVatCodeId`),
  `:130` (`isForeignCurrencyAccount`), `ProviderReviewPage.svelte:99`, `:250-267`, `:348`, `:358`, `:591`,
  `ReconciliationProposals.svelte:607-613`, `:633`, `:830-853`, `failed-proposal-label.ts:53-58` (53 codes, 88-1b fusionnée),
  `:151`, `:161`, `:279`, `:624`, `failed-proposal-label.test.ts:137-138`, `lib.rs:1385`, `:1395`, `vat_settings.rs:112-116`
  (filtre de juridiction `:73`), `i18n-keys.test.ts:1517` (4481), `i18n-libelle-en-dur.test.ts:592` (207), catalogues
  (`fr-CH:1057`, autres `:995`), `securite.tex:120` (MEDIUM de la P8, toujours noté à AC-6 et T0) ; conception § 1.3, § 1.5,
  § 7.2, § 8, § 9.2, § 12. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW**. Remédié : (M1) l'AC-2
  passait `carriesCode: false` à tous les statuts : une société non inscrite à qui un défaut hors champ est proposé n'aurait
  pas vu le choix que la fiche dit montrer → `carriesCode: true` pour `coded`, `rate_missing`, `vat_account_missing`,
  `false` seulement sans `vat` ; *origine : remédiation de la P4 (M6), recyclage* ; (M2) la juridiction (81-1c) n'était
  pas réglée : `VatCodeSelect` aurait offert sous « Autres codes… » les codes actifs de toute juridiction → `jurisdiction =
  'CH'`, C-82-5-47, test ; *origine : adaptation, non recyclage* ; (M3) le code et sa provenance s'écrivaient deux fois
  (ligne et champ) et le libellé d'un code absent de la liste (liste illisible) n'était pas défini (`libelleOption` exige un
  code de la liste ; `vat.label` brut interdit) → un seul lieu, `texteDeValeur` quand le choix n'est pas offert, `codeLabel`
  et `vat.code` hors liste, « TVA calculée à l'acceptation » sous un autre code, C-82-5-48, tests ; *origine :
  adaptation, non recyclage*. LOW remédiés : (L1) lignes et comptes périmés au code de `HEAD` (53 codes de
  `failed-proposal-label`, `sitesTotal` 4481, `CANDIDATES_ATTENDUES` 207, `lib.rs`, catalogues, `accounts.types.ts:130`,
  `vat_codes.rs:116`, `failed-proposal-label.ts`) ; (L2) `showVatCodeField` attribué à 81-5a, déjà au code ; (L3) « Sans
  code » dit à l'utilisateur dans la phrase de refus, la note de version et la ligne du choix effectif → « Aucune » /
  « Aucun code TVA » ; (L4) « montants comme ceux de la page » faux (colonne brute) ; (L5) 88-1b annoncée à venir, fusionnée ;
  (L6) `provider_accept.rs:1572-1575` ne porte plus le prédicat de la contrepartie en devise (`:1588`, `counterparty_foreign`).
  Aucune ligne de manuel ni note de version sur une « limite provisoire » (relevé `grep -in provisoire` : rien).
  Axe 1 : ce qui a été remédié par les passes P1 à P8 relu au code — lecture unique de `GET /vat-settings`, prédicat de
  couverture, `Map` des choix, libellé de refus par raison, E2E CHF/EUR : justes. Signal de découpage : aucun (deux modules ;
  le MEDIUM M1 est un recyclage de la P4, défaut distinct de ceux de la P8). Statut : `drafted` (trois MEDIUM rendus ; passe
  suivante requise sur l'AC-1 et l'AC-2 réécrits).
- 2026-12-05 — **Validation PA2** (passe ciblée, une lentille : chasseur de régressions, contexte frais, sur la seule
  remédiation de la PA1 ; rapport hors dépôt). Relus au code de `HEAD` : `vat-code-visibility.ts:36-38`,
  `vat-code-select.ts:109-130`, `:162`, `:264-285` (`#id` d'une valeur absente, `:274`), `VatCodeSelect.svelte:39-66`,
  `:75` (`jurisdiction = null` par défaut : le test de juridiction peut rougir), `:95`, `vat-codes-labels.ts:85`
  (`codeLabel({ label })`), `vat-codes.api.ts:31` (`includeInactive=true`), `vat_codes.rs:116-135`, `lib.rs:352`, `:364`,
  `:1385`, `:1395`, `vat_settings.rs:71-73` (inscriptions filtrées à la Suisse dès leur lecture : le prédicat client reste
  celui de `status_at_on`, `:112-116`), `accounts.types.ts:130`, `balance.ts:244`, `provider_accept.rs:1588`,
  `ProviderReviewPage.svelte:250`, `:266-267`, `:367`, `:591`, `failed-proposal-label.ts:53-58`, `:114-119`, `:151`, `:161`,
  `:272-279`, `:570`, `:601`, `:624`, `:720`, `failed-proposal-label.test.ts:137-138`, `i18n-keys.test.ts:1517` (4481),
  `i18n-libelle-en-dur.test.ts:592` (207), `:1087`, `:1112`, catalogues (`fr-CH:1057`, autres `:995`) ; fiche 82-5a
  (`vat` porte `code` et `label`, `:324`). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 3 LOW**.
  Remédié : (M1) la règle d'offre réécrite (`carriesCode: true` pour les statuts codés) offrait le sélecteur sur une
  liste des codes illisible — `showVatCodeField` rend vrai d'office sous `carriesCode` (`:37`) —, contre l'AC-2 (« un
  échec rend `[]` … sans choix »), l'AC-7 et les Dev Notes (« aucun sélecteur, la ligne de TVA reste ») ; et l'AC-1 et le
  tableau de l'AC-2 citaient encore « société non inscrite » (et « contrepartie en devise sans `vat` », qui n'a pas de
  ligne) parmi les cas sans choix → condition « liste des codes lue » posée, cas périmés retirés, test qui rougit si
  l'offre ne lit que `showVatCodeField` ; *origine : remédiation de la PA1 (M1)* ; (M2) la ligne non offerte reprenait
  `texteDeValeur`, qui, sur la liste vide de ce seul cas, rend « #*id* » (`:274`) — branche morte et test prescrit
  (« la ligne porte `texteDeValeur` ») qui aurait vérifié « #*id* » — ; et un code supprimé entre deux lectures, choix
  offert, n'était dit nulle part (champ « #*id* », ligne muette) → la forme « TVA : *nom* (*CODE*) » par `codeLabel` vaut
  pour tout code absent de la liste, offert ou non, `texteDeValeur` n'est plus appelé par la ligne, C-82-5-48 amendé,
  tests ; *origine : remédiation de la PA1 (M3)*. LOW remédiés : (L1) valeur à greper restée `\b52\b` alors que le total
  est 53 → `\b53\b` ; (L2) « Proposé : *code — libellé* », copie de l'ancienne forme retirée par la PA1 → libellé du code
  (`libelleOption`, ou « *nom* (*CODE*) ») ; (L3) phrase de refus `vat_code_on_foreign_counterparty` « Acceptez sans code
  TVA » qui cite le choix sans son mot à l'écran (L3 de la PA1) → « Choisissez « Aucune » comme code TVA ». Relevé
  `grep -n "VN\|400N\|provisoire"` sur la remédiation : rien. Juridiction `'CH'` (C-82-5-47) juste au code. Statut :
  `drafted` (deux MEDIUM rendus ; passe suivante requise, ciblée sur cette remédiation).
- 2026-12-05 — **Validation PA3** (passe ciblée, une lentille : chasseur de régressions, contexte frais, sur la seule
  remédiation de la PA2, `c758967fa` ; rapport hors dépôt). Relus au code de `HEAD` : `vat-code-visibility.ts:36-38`,
  `vat-code-select.ts:162`, `:264-274`, `vat-codes-labels.ts:85` ; toutes les lignes citées par la PA2 se retrouvent.
  Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW**. Remédié : (M1) la PA2 a ouvert le cas « code absent
  de la liste, choix non offert ou code introuvable » sans relire l'avis de `explicitChoiceRequired` : « choisissez ce code
  pour l'écrire » (AC-1, AC-2) invitait à un choix que le sélecteur n'offre pas (liste illisible : aucun sélecteur ; code
  supprimé : absent de ses options) → avis sans l'invitation, qui dit que la TVA ne sera pas écrite, tests ; *origine :
  remédiation de la PA2 (M1, M2)* ; (L1) la condition d'offre « liste lue » n'était pas opérable (`[]` pour échec et pour
  vide) → « liste non vide », et « absent de la liste » précisé comme la liste `codes` du sélecteur. Relevé
  `grep -n "VN\|400N\|provisoire"` sur la remédiation : rien ; `\b53\b`, « Sans code » dit à l'utilisateur, « code — libellé » :
  aucune copie oubliée. Statut : `drafted` (un MEDIUM rendu ; passe suivante requise, ciblée sur cette remédiation).
- 2026-12-05 — **Validation PA4** (passe ciblée, une lentille : chasseur de régressions, contexte frais, sur la seule
  remédiation de la PA3, `7a79b26e1` ; rapport hors dépôt). Relus au code de `HEAD` : `vat-code-select.ts:109-143`
  (filtre `:114-120`, juridiction `:119`, valeurs gardées `:133-136`), `:264-274`, `vat-code-visibility.ts:36-38`,
  `crates/kesh-core/src/accounting/vat_lines.rs:240-255` (le code proposé est actif et valide pour la méthode).
  Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**. Remédié : (M1) le test prescrit par la PA3
  « même test avec un code d'une autre juridiction » attendait « sélecteur offert et ligne « TVA : nom (CODE) » » ; or le
  filtre de juridiction est dans `optionsDuSelecteur` (`:119`), non dans `codes` : le code `DE` reste dans `codes`,
  `texteDeValeur` le trouve (`:273`) et le champ dit « Selon compte : … » — le test contredisait la définition posée dans
  la même phrase et l'AC-1 (« la ligne ne répète pas ») ; et le critère de l'avis sans invitation, « absent de la liste »,
  laissait l'invitation impossible pour ce même code sur `explicitChoiceRequired` (valeur `null`, non gardé, `:133-136`)
  → critère « non offert par le sélecteur » (AC-1, AC-2), test réécrit (le cas `DE` rougit sous l'ancien critère) ;
  *origine : remédiation de la PA3 (M1, L1)* ; (L1) « une variante de la même clé d'avis » → une clé sœur, une clé
  littérale par variante ; (L2) « `[]` ne peut être qu'une lecture en échec » → aussi le cas dégradé d'un seul code
  supprimé, traité de même. Relevé `grep -n "VN\|400N\|provisoire"` sur la remédiation : rien ; « absent de la liste »
  et « choisissez ce code » grepés dans toute la fiche : les sites de la ligne « TVA : nom (CODE) » gardent leur critère
  (absent de `codes`), ceux de l'invitation passent au critère « non offert ». Statut : `drafted` (un MEDIUM rendu ;
  passe suivante requise, ciblée sur cette remédiation).
- 2026-12-05 — **Validation PA5** (passe ciblée, une lentille : chasseur de régressions, contexte frais, sur la seule
  remédiation de la PA4, `29235610d` ; rapport hors dépôt). Relus au code de `HEAD` : `vat-code-select.ts:109`, `:114-120`,
  `:119`, `:133-136`, `:162`, `:264-274`, `vat-code-visibility.ts:36-38`. Les lignes citées par la PA4 se retrouvent toutes.
  Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW**. Remédié : (M1) la PA4 a fait garder en tête le code
  `DE` proposé (`:133-136`), mais l'AC-2 (`jurisdiction`) disait encore que le sélecteur n'offre aucun code étranger « ni en
  tête ni sous Autres codes » et le test de la PA1 « offert nulle part » : deux prescriptions opposées pour la même fixture →
  l'AC-2 nomme l'exception (la valeur proposée), le test PA1 précise « non proposé » ; *origine : remédiation de la PA4
  (M1)*. Relevé `grep -n "VN\|400N\|provisoire"` sur la remédiation : rien ; « absent de la liste », « choisissez ce code »,
  « une clé sœur » regrepés : cohérents. Statut : `drafted` (un MEDIUM rendu ; passe suivante requise).
- 2026-12-05 — **Validation PA6** (passe ciblée, une lentille : chasseur de régressions, contexte frais, sur la remédiation
  de la PA5, `a66d19326`, et, à la demande de l'orchestrateur, sur le point « code non offert » relu d'un seul tenant :
  AC-1, AC-2, AC-7, C-82-5-47, C-82-5-48, tests ; rapport hors dépôt). Relus au code de `HEAD` : `vat-code-select.ts:66-68`,
  `:109-143` (filtre `:114-120`, juridiction `:119`, valeurs gardées `:133-136`, `:135`), `:264-274`,
  `vat-code-visibility.ts:36-38` ; `crates/kesh-core/src/accounting/vat_lines.rs:145-154` (`exige_l_assujettissement`),
  `:214-261` (`proposer_code` : proposé toujours actif et valide pour la méthode) ; `JEU_SUISSE` (`EXPORT` : `sale`, chiffre
  220, sans catégorie, `vat_codes.rs:499-505`) ; `crates/kesh-db/src/repositories/vat_codes.rs:16-17` (aucun code étranger
  ne se crée, C-1c-13). La remédiation de la PA5 est juste au code. Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  1 MEDIUM, 2 LOW**. Remédiés : (M1) `vat` sans `method` : « codes `outside` seuls » écartait de `codes` un code de vente
  sans catégorie de taux (exportation) que le serveur propose à une société non assujettie (`vat_lines.rs:236-243`,
  `exige_l_assujettissement` faux) et accepte : champ « #*id* », code non rechoisissable → filtre aligné sur le prédicat du
  serveur (AC-2 deux sites, AC-7, C-82-5-18, tests, Notes de version) ; *origine : validation P4, non une remédiation
  récente* ; (L1) le cas du code étranger proposé, inatteignable hors fixture, portait une exception de valeur
  (`:133-136`) et un second critère (« non offert » distinct d'« absent de `codes` ») retouchés de la PA2 à la PA5 →
  simplifié : `codes` écarte les codes d'une autre juridiction, « non offert » = « absent de `codes` », un seul critère
  pour la ligne « TVA : nom (CODE) » et l'avis sans invitation (AC-1, AC-2, C-82-5-47 amendé, test de la PA4 remplacé, qui
  rougit si `codes` garde le code étranger) ; (L2) Notes de version : « sauf le code hors champ » → « hors champ ou
  d'exportation ». Relevé `grep -nE "\bVN\b|400N|provisoire"` : seuls des sites légitimes (consigne d'interdiction,
  historique) ; `outside\` seuls`, `133-136`, `CODE · DE`, « gardé en tête », « seule exception » regrepés : ne restent que
  le Change Log historique et le rappel de la remédiation. Statut : `drafted` (un MEDIUM rendu ; passe suivante requise,
  ciblée sur cette remédiation).
- 2026-12-05 — **Validation PA7** (passe ciblée, une lentille : chasseur de régressions, contexte frais, sur la seule
  remédiation de la PA6, `dbc322d58` ; rapport hors dépôt). Relus au code de `HEAD` : `vat-code-select.ts:66-68`, `:109-143`
  (`:114-120`, `:119`, `:134-135`), `:274` ; `crates/kesh-core/src/accounting/vat_lines.rs:145-154`, `:239-262`, `:472`
  (rang 3 : refus par `exige_l_assujettissement`) ; `crates/kesh-db/src/repositories/vat_lines.rs:218-220` (`saisi: None`,
  `article: None`) ; `crates/kesh-core/src/accounting/vat_codes.rs:499-505` (`EXPORT`) ; `StatutTva` (`vat_settings.rs:528-537` :
  l'année non réglée est `NonAssujetti`). La remédiation de la PA6 est juste au code : le prédicat `exige_l_assujettissement`
  est bien celui du serveur, un code proposé présent dans `codes` passe tous les filtres d'`optionsDuSelecteur`, les deux tests
  neufs peuvent rougir. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**. Remédiés : (L1) copies du
  symptôme corrigé — C-82-5-46 (« `codes` privés des genres refusés par le serveur ») et C-82-5-32 (« filtrés par genre et
  par méthode ») décrivaient l'ancien filtre : alignés sur l'AC-2 ; (L2) citations : `vat_lines.rs:214-223` (commentaire de
  doc) → `:239-262` (code), `:236-243` → `:239-245`, et l'absence de code saisi ou d'article au site d'appel citée ; (L3) Notes de
  version : « d'exportation » → « de vente non imposable (exportation, exonération…) » (le prédicat couvre tout `sale` sans
  catégorie). Relevé `grep -nE "\bVN\b|400N|provisoire"` sur la remédiation : rien de neuf. Statut : `ready-for-dev` (0 au-dessus de LOW).
- 2026-12-06 — **T0 (étape 0 du développement), lignes lues** sur la branche partie de `7ec063969`, l'epic repris
  (`42c4d434a`) :
  - 82-5a : `VatProposalView` (`crates/kesh-reconciliation/src/provider_review.rs:537-558`, `category` et `role`
    présents ; `explicit_choice_required` omis faux) ; `vue_de_revue` (`crates/kesh-api/src/routes/contrepartie_tva.rs:640-725`) ;
    refus : `configuration_requise` (`:409-417`, `CONFIGURATION_REQUIRED`, `details { role, reason }`, `reason` ∈
    `not_configured`, `wrong_role`, `account_unusable`, `:491-501`), `VALIDATION_ERROR` `vat_code_on_foreign_counterparty`
    (`:435-441`), `VAT_CODE_KIND_NOT_AUTOMATED` (`:466`, `details.kind`), `VAT_RATE_MISSING_AT_DATE` (`:477`,
    `{ vatCodeId, category, date }`) ; refus de fond par `vat_line_db_refusal` (`provider_accept.rs:1615-1618`) ;
    `warnings` des acceptées (`provider_accept.rs:661`, `reconciliation.rs:616`) ; `vatCodeId` des corps à trois états,
    omis de la revue (`provider_review.rs:309-351`, `skip_serializing_if`), candidat de règle `vat` (`reconciliation.rs:262`) ;
    champs de contrepartie : `feeAccountId` (`fee`), `counterpartyAccountId` (`rule`, `card_group`) aux trois prestataires.
  - `registration` : 81-5a n'expose aucune fonction de correspondance depuis les inscriptions → `registrationAt` posé
    dans `vat-code-visibility.ts` (C-82-5-38) ; 82-2b, reprise ensuite, y ajoute `registrationOfStatus` (statut d'une
    date) : les deux gardées.
  - `vat-entry-warnings.ts` exporte `vatWarningText(w, sentIndexes)` : appelé avec `[]`, `formIndexOfServerLine` rend
    `null` (`fx-lines.ts:506-509`) et le rang `line` est pris tel quel — aucune fonction neuve ni second site de gabarit.
  - Libellé de catégorie : `vatCategoryLabel` (`shared/utils/vat-category-label.ts`) ; de méthode : `vatMethodLabel`
    (`shared/utils/vat-method-label.ts`, 81-6 — écart : la fiche citait `methodLabel` de `vat-settings-labels.ts:84`).
  - 81-1d : `VatCodeSelect.svelte:39-66` (props), `data-testid` `${champId}-option-${code}`, `-none`, `-others`
    (`:261-265`) ; `libelleOption` (`vat-code-select.ts:162`), `texteDeValeur` (`:264`) ; 81-1b : `codeLabel`
    (`vat-codes-labels.ts:71`), `listVatCodes` (`vat-codes.api.ts:30`).
  - Garde de 81-5a : `vat-refusals.test.ts` relève les lignes `^\| \`\d{3}\` \| \`(VAT_…)\` \|` de la § 10 ; ni
    `VAT_CODE_KIND_NOT_AUTOMATED` ni `VAT_RATE_MISSING_AT_DATE` n'y figurent au titre de 82-5a (commentaire
    `vat-refusals.test.ts:31-35`) : **rien à classer**.
  - Compteurs à T0 : `sitesTotal` 4553 (`i18n-keys.test.ts:1550`), `CANDIDATES_ATTENDUES` 211
    (`i18n-libelle-en-dur.test.ts:613`), `EXPECTED_KEYS` 53 (`failed-proposal-label.test.ts:138`).
  - **Recontrôle de la validation close au plafond (P8)** — `grep -rnF "porte le compte d'impôt préalable" frontend/src
    frontend/tests docs/manual crates/kesh-i18n` et `grep -rnF "ne change la TVA que si" docs/manual frontend/src` ont
    rendu : catalogue `fr-CH:1067` (et `de-CH`, `it-CH`, `en-CH` `:1005` par leur clé), repli
    `CancelReconciliationDialog.svelte:264`, commentaire `:252-258`, test `CancelReconciliationDialog.test.ts:142`, E2E
    `reconciliation-cancel.spec.ts:203`, `utilisateur/reconciliation-bancaire.tex:309`, et
    `administration/securite.tex:121` (ligne lue : « Le rapprochement d'une écriture propre (éclatement, règle,
    rapprochement manuel ou écriture saisie au journal) ne change la TVA que si cette écriture porte le compte d'impôt
    préalable. » — `:120` dans la fiche). **Chaque site réécrit** (« porte une ligne de TVA ou un code TVA ») ; relevé
    refait après : plus aucune occurrence de l'ancienne phrase.
- 2026-12-06 — **Développement** (agent de développement) : AC-1 à AC-8 livrés — composant `VatProposalLine`
  (sélecteur partagé de 81-1d), fonctions pures `vat-proposal.ts`, `vatCodeId` toujours envoyé (trois prestataires et
  règle du rapprochement), libellés des refus de TVA (`failedProposalLabel`, 67 codes), avertissements des acceptées
  (`VatAcceptWarnings`), phrase d'annulation réécrite (quatre locales, repli, tests, E2E, deux manuels), manuel FR
  (« Le code TVA à l'acceptation »), 48 clés i18n, E2E réels et simulés, quatorze captures. Choix C-82-5b-1 à
  C-82-5b-8. Gates au Dev Agent Record. Statut : `review`.
- 2026-12-07 — **Revue de code P1** (passe complète, modèle A : Blind Hunter, Edge Case Hunter, Acceptance Auditor ;
  rapport hors dépôt). Décompte : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 8 LOW**. Prémisses relues au code avant correction.
  - **M1 corrigé à la source, côté serveur** — prémisse confirmée : `vue_de_revue` ne posait
    `explicit_choice_required = codage.confirmation_requise` que dans la branche `Ok(j)`
    (`contrepartie_tva.rs:669` avant correction), alors que `completer_codage` pose `confirmation_requise` avant le
    contrôle du taux et du compte (`:357-367`) ; la branche `Err(r)` (`rate_missing`, `vat_account_missing`) gardait
    `false`, et l'écran envoyait alors le code proposé (`vat-proposal.ts:79-80`). Correction : l'affectation est faite
    avant le `match` sur le jugement, et remise à `false` sur `foreign_counterparty` et `kind_not_automated` (aucun code
    ne s'y écrit, un code renvoyé y serait refusé). Test serveur `vue_par_statut` : `rate_missing` attendu avec
    `"explicitChoiceRequired": true` (le JSON exact rougit sans la correction), `vat_account_missing` d'un impôt préalable
    proposé (vrai), sans confirmation requise (faux), `foreign_counterparty` (faux). Écran : sans montant calculé, la
    ligne « Proposé » disait « TVA déductible  CHF » — deux clés neuves (`provider-vat-proposed-input-tax-no-amount`,
    `-no-amount-not-offered`, quatre locales), et l'avis du statut (taux absent, compte non désigné) précède celui de
    l'impôt préalable. Tests Vitest : table de l'AC-2 (trois cas : corps `null`, forme `proposal-unchosen` ; code choisi →
    `proposed`), textes, et composant (« Aucune » présélectionnée sur les deux statuts, aucun montant vide). Doc :
    `VatProposalView` (`provider_review.rs`), type `VatProposalView` de l'écran, `docs/api-external.md` (`explicitChoiceRequired`
    décrit, statuts compris), manuel (§ « L'impôt préalable d'un achat » : une phrase pour le taux absent et le compte non
    désigné).
  - **LOW du périmètre, corrigés en un lot** : (L1) liste des codes en vol — prop `codesPending` (vraie tant que la
    première lecture des codes et inscriptions n'est pas arrivée, `vatRegistrations === 'pending'`, les deux étant posées
    ensemble) : ni « TVA : nom (CODE) », ni « ce code n'est pas offert ; rechargez la revue » ; (L2) manuel, § « D'où vient
    le code » : le sélecteur offert sans code proposé (société inscrite, contrepartie non tenue en devise, « Aucune »
    présélectionnée) et le filtre de méthode limité au cas d'un code proposé ; (L3) libellé de `VAT_CODE_NOT_REGISTERED`
    élargi au code de vente non imposable (repli et quatre locales) ; (L4) offre du choix sans `vat` jugée sur
    `selectorCodes`, test des codes non offrables ; (L5) `taxLine.computed` typé `true` (le serveur ne rend que des lignes
    calculées, `docs/api-external.md`), ce qui fonde la mention « calculée du montant payé » — un `computed` variable
    changerait le type et le texte ; un test du rapprochement aligné (`true as const`) ; (L8) E2E
    `reconciliation-vat-rule.spec.ts` : le rapprochement accepté est annulé au nettoyage
    (`POST …/reconciliation/transactions/{id}/cancel`, avant le retrait de l'inscription), aux cas du rapprochement et
    de PayPal.
  - **Renvoyé en issue** (texte proposé à l'orchestrateur, aucune issue ouverte ici) : L6, exemption
    `fx-filtre-comptes` de portée fichier (`fx-account-filter-inventory.test.ts`). **Déjà au registre** : L7
    (C-82-5b-8). **Rejeté** : aucun.
  - Symptômes grepés : `explicitChoiceRequired` / `explicit_choice_required` (code, tests, `docs/`), la phrase de
    `VAT_CODE_NOT_REGISTERED` dans les quatre locales et le repli, « rechargez la revue » et « n'est pas offert » dans le
    manuel FR, `computed: boolean` (aucune autre occurrence). Compteur : `sitesTotal` **4634 → 4636**, relevé par la
    garde (deux sites neufs).
  - Gates réellement passés, au code de ce commit : `cargo fmt --check` vert ; `cargo clippy --workspace --all-targets
    -D warnings` vert ; nextest **complète** (place 2, base remise à zéro) **8089 exécutés, 8089 passés, 21 ignorés** ;
    `front.sh` : check 0 erreur (31 avertissements, existants), `lint-i18n-ownership` vert, Vitest **7766 / 7766**
    (430 fichiers), build vert (un premier passage avait rougi sur `sitesTotal`, corrigé puis rejoué) ; E2E partiel
    (port 3828) `provider-vat-review`, `reconciliation-vat-rule`, `reconciliation-cancel` : **12 passés**, aucun
    nettoyage incomplet.
- 2026-12-07 — **Revue de code P2** (passe complète braquée sur `21fd64164`, modèle B). Décompte : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 3 LOW**. (L1) en forme `proposal-unchosen`, l'avis de statut dit « l'acceptation sera refusée »
  alors qu'un corps `vatCodeId: null` passe sans code (texte trompeur, aucune écriture fausse) ; (L3) pendant
  `codesPending`, « choisissez ce code pour l'écrire » s'affiche avant que le sélecteur soit offert (transitoire) :
  **non corrigés dans la story** (le correctif toucherait l'écran et rouvrirait la boucle), confiés à la story de solde
  82-6 (registre, issues à ouvrir). (L2) la remise à faux de `explicit_choice_required` sur `kind_not_automated`
  n'est exercée par aucun test (cas défensif, inatteignable aujourd'hui) : noté. **Boucle de revue close** : P1
  0/0/1/8 → P2 0/0/0/3. Gates du dernier commit de code (`21fd64164`) : nextest 8089/8089, Vitest 7766, E2E 12/12.
  Statut : **`done`**.
