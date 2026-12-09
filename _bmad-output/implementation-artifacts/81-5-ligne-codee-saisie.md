# Story 81-5 : Ligne d'écriture codée, côté saisie

> **DÉCOUPÉE le 2026-12-05** (statut `split`, fiche conservée pour l'historique) : recyclage constaté à la validation P2 — quatre MEDIUM sur cinq nés des remédiations de la P1, tous côté formulaire —, déclencheur écrit C-5-14 appliqué (C-5-21). Filles : **`81-5a-ligne-codee-formulaire.md`** (AC-1 à AC-10 et part du formulaire des AC-13 à AC-15) et **`81-5b-ligne-codee-comptes-rapports.md`** (AC-11, AC-12 et leur part des AC-13 à AC-15). Cette fiche ne se développe plus.

Status: split

<!-- Fiche écrite le 2026-12-05 (bmad-create-story, non interactive). Statut `drafted` jusqu'à la clôture de la boucle
     de validation. Les lignes citées valent à `b293a4a8c` (branche `story/tva1-5-ligne-codee-saisie`, partie de
     `epic/tva-1-codes` : main v0.24.0, 81-1a, 81-2a, 81-3), sans le code de 81-1b, 81-2b, 81-4a ni 81-4b. -->

**Epic** : 81 — Codes TVA, réglages par année, ligne codée (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md`,
ligne « tva1-5 » ; conception § 12, ligne 1.5). **Branche** : `story/tva1-5-ligne-codee-saisie`, partie de
`epic/tva-1-codes`, **après la fusion de 81-4a et 81-4b** dans la branche de l'epic. **Issue** : refs #396 (aucune
fermeture : #396 se ferme en TVA-5.5 ; commits et PR en `refs #396`). **Migration** : aucune.

**Dépend de** :
- **81-4a** (colonnes et transport) : objet `vat` des lignes (`VatLineRequest` / réponse `{ codeId, role, group,
  baseAmount? }`, omis sans TVA), `defaultVatCodeId` des comptes (absent = inchangé, `null` = retiré, omis de la
  réponse quand il n'est pas posé, C-4a-v1-4), rôles de compte `VatPayableDeferred` et `VatRecoverableDeferred`
  (C-4-7 laisse l'écran à cette story), et **C-4a-p3-2** : un `PUT` dont une ligne omet `vat` l'écrit sans code ;
- **81-4b** (contrôles) : route `GET /api/v1/vat-codes/proposal?accountId=&date=` (`{ vatCodeId, source, method }`,
  C-4-13, source unique de la proposition), dix refus de fond en `400` avec `details.line` (et `details.group`,
  `details.reason`), `warnings` de la réponse du `POST` / `PUT` (`VAT_AMOUNT_DEVIATION`, `VAT_RATE_MISSING_AT_DATE`),
  `scinder_tva` et sa table de vecteurs de test partagée (AC-5 de 81-4b : « à recopier dans le test TypeScript de
  tva1-5 ») ;
- **81-1b** (écran des codes) : feature `frontend/src/lib/features/vat-codes/` (types, client de `GET /vat-codes`) —
  cette story l'**emploie** et ne la recopie pas ; si 81-1b n'est pas fusionnée au démarrage, T0 ;
- **81-2b** (taux à la date, écrans) : chargeur daté `frontend/src/lib/features/vat-rates/vat-rates-at-date.svelte.ts`
  (un seul chargeur des taux à une date, DRY, AC-1 de 81-2b) ;
- **81-3** (réglages par année) : `GET /api/v1/vat-settings/status?date=` et son client
  `getVatStatus(date)` (`frontend/src/lib/features/vat-settings/vat-settings.api.ts:34`, type `VatStatusResponse`,
  `vat-settings.types.ts:58-64`).

**Modules touchés (règle de splitting, choix C-0-2 : crates Rust et paquets npm seuls) : trois** — `frontend`
(formulaire, fiche de l'écriture, écran des comptes, vues du grand livre et du journal, tests), `kesh-i18n` (textes des
écrans, quatre locales), `kesh-report` (le code de la ligne au JSON du grand livre et du journal). `kesh-api` n'est
pas touché : les routes des rapports sérialisent les structures de `kesh-report` telles quelles
(`crates/kesh-api/src/routes/reports.rs:400-410`, `:492`). Hors modules : `docs/manual/fr/chapitres/utilisateur/*.tex`,
`docs/api-external.md`.

⚠️ **Taille — tranchée en validation P1 : la story n'est pas découpée** *(C-5-14 ; elle proposait une découpe 5a / 5b)*.
Trois modules, sous la borne de cinq ; quatre écrans, mais deux d'entre eux (écran des comptes, vues du grand livre et
du journal) sont de petits ajouts sans logique propre, dont la découpe en story séparée coûterait plus qu'elle ne
rapporte (second worktree, second gate nextest complet à cause de `kesh-report`, seconde E2E, mêmes catalogues,
mêmes chapitres du manuel). La complexité est tout entière dans le formulaire (AC-1 à AC-9). **Déclencheur écrit** :
si la boucle de validation ou de revue de code ne converge pas (sévérité égale ou supérieure d'une passe à la
suivante, règle de splitting préventif), la découpe se fait à la ligne déjà tracée — **5a** : formulaire et fiche
(AC-1 à AC-10, parts correspondantes des AC-13 à AC-15) ; **5b** : écran des comptes, grand livre et journal (AC-11,
AC-12, parts correspondantes des AC-13 à AC-15).

## Story

En tant qu'**utilisateur qui tient les livres d'une société assujettie à la TVA**,
je veux **choisir le code TVA de chaque ligne de mon écriture, voir Kesh me proposer celui du compte, générer la ligne
de TVA liée à sa base (scindée si la TVA n'est que partiellement déductible) et être averti d'un écart**, puis
**retrouver ce code au grand livre, au journal et sur la fiche de l'écriture**,
afin que **le décompte de TVA puisse, dès TVA-3, se tirer du grand livre seul** (conception § 0, principe 1), sans que
la saisie d'une société sans TVA ne change.

## Contexte

Conception finale de la TVA opposable (hors dépôt, citée « conception ») :

- **§ 1.3** — la ligne porte `vat_code_id`, `vat_role` (`base`, `tax`, …), `vat_group` (« deux bases au même code
  partagent une ligne de TVA, deux codes en ont deux »), `vat_base_amount` (base déclarée d'une ligne de TVA sans base
  dans l'écriture). **Ordre de proposition** : code saisi, code de l'article (documents, hors périmètre), défaut du
  compte, son équivalent pour la méthode à la date ; à défaut, aucun. Avertissement quand la TVA s'écarte de base ×
  taux de plus d'un centime par ligne de base ; **Kesh ne recalcule pas** la TVA facturée (art. 28 al. 1 LTVA, #396 c).
- **§ 1.4, dernier point** — en TDFN et en taux forfaitaire, la ligne de vente porte un code d'activité, en rôle
  `base`, pour le montant **TVA comprise**, et **aucune ligne de TVA** (refus `VAT_TAX_LINE_NOT_ALLOWED` de 81-4b).
- **§ 3.1, déductibilité** (#393) — la part non déductible d'un code d'achat ne va pas au compte d'impôt préalable :
  « À la saisie, Kesh scinde la ligne de TVA en une part déductible (compte de TVA) et une part non déductible, portée
  au compte de la charge » ; ligne ordinaire sans code (C-4-18).
- **§ 12, ligne 1.5** — formulaire d'écriture : colonne de code, proposition, ligne de TVA générée et liée, écart
  d'arrondi averti ; code affiché au grand livre et au journal. **TVA-2.1** passera l'assistant d'achat au serveur
  (« le calcul frontal retiré ») : cette story ne le refait pas, mais ne le casse pas.

Principe d'ensemble : **une société sans code TVA actif voit exactement le formulaire d'aujourd'hui** (pas de colonne,
aucun appel neuf du formulaire ; les pages chargent seulement la liste des codes, AC-1), comme la colonne analytique n'apparaît que s'il y a des comptes analytiques
(`JournalEntryForm.svelte:193-196`). Le serveur reste juge (81-4b) : l'écran propose, génère et avertit, il ne
refuse rien que le serveur admettrait.

Note du mainteneur : les réglages TVA iront dans l'onglet TVA de *Paramètres* (`/settings/vat`), préparé par un epic
interne — sans effet ici, sinon que les renvois du manuel et des messages nomment *Paramètres → TVA* et
*Paramètres → Codes TVA* tels qu'ils existent au développement (relus à T0).

## Acceptance Criteria

### Formulaire d'écriture

**AC-1 — Colonne « Code TVA », sans effet pour une société sans code.** `JournalEntryForm.svelte` reçoit une prop
`vatCodes: VatCodeResponse[]` (défaut `[]`, type de la feature `vat-codes` de 81-1b), chargée par les deux pages qui
montent le formulaire (`routes/(app)/journal-entries/+page.svelte:421`, `routes/(app)/journal-entries/[id]/+page.svelte:610`)
comme les comptes analytiques (`projects`). Colonne affichée si `vatCodes` compte au moins un code actif **ou** si une
ligne porte un code (patron `showProjectColumn`, `:193-196` ; `tableColCount` suit, `:196`). La cellule offre une
liste des codes **actifs** (code court et libellé résolu — clé `vat-code-std-…` du jeu ou texte libre — par **la
fonction de la feature `vat-codes` de 81-1b**, relue à T0 ; à défaut, une fonction neuve de cette feature, unique site
`i18nMsg(label, label)` que l'AC-1, l'AC-10 et l'AC-11 emploient : trois sites recopiés seraient trois sites non
résolus de plus, validation P2, L-6), plus *Aucun* ; un code inactif
déjà porté par une ligne relue s'affiche et reste choisi (patron du compte analytique absent, `:1134-1138` ; le serveur
l'admet au `PUT`, C-4-15). `tableColCount` (`:196`, aujourd'hui 4 ou 5) se déduit de **toutes** les colonnes
optionnelles (4, 5 ou 6) : chaque `colspan` du tableau le lit. **Le formulaire** ne fait, sans colonne, **aucun** appel
neuf (ni statut, ni taux, ni proposition) — test : les tests existants du formulaire (`JournalEntryForm.*.test.ts`),
qui ne passent pas `vatCodes`, restent verts sans modification de leurs mocks, et un test neuf constate l'absence
d'appel. **Les pages**, elles, chargent la liste : `GET /vat-codes?includeInactive=true` (le libellé d'un code inactif
porté par une ligne, AC-10, en dépend), par le client de 81-1b, **dans leur lot tolérant** (`Promise.allSettled`,
patron de `listProjects` : `+page.svelte:141-168`, `[id]/+page.svelte:261-280`) ; un échec rend `[]` (formulaire sans
colonne, sauf pour une ligne qui porte un code, ci-dessus, et sans effet sur l'AC-7). La fiche `[id]` charge **une
seule fois** (au lot de `:261`) et sert aussi le formulaire de modification (`:610`, dont `editProjects` se charge à
part, `:416` : `vatCodes` n'y est pas rechargé). C'est le seul appel neuf pour une société sans code (réponse `[]`) :
les tests de pages (`journal-entries-list-page.test.ts`, `journal-entry-page.test.ts`) moquent le client des codes —
leurs mocks gagnent cette ligne, seule modification de tests existants de cet AC.

**AC-2 — Réglage de la date et taux à la date.** Quand la colonne est affichée, le formulaire lit le statut TVA de la
date de l'écriture par `getVatStatus(entryDate)` (81-3), une fois par date valide (même rebond que les cours,
`refreshOnDate`, `:306-318`, et même garde de date, `lookupDateValid`, `:249`), réponse périmée ignorée ; et les taux
à cette date par le chargeur daté de 81-2b (une instance par formulaire). `méthode` = `setting.method` si `subject`,
sinon aucune. Échec du statut : aucune génération (AC-4), un avis discret « Réglage TVA illisible : la ligne de TVA
n'est pas générée » ; la saisie reste possible (le serveur juge). **Premier chargement au montage** : l'effet de date
existant (`:306-318`) ne programme aucune recherche au montage (`lastDate` part de la date initiale) et ne court plus
hors des états de saisie (`canWriteEntry`) ; il ne suffit donc pas — le statut et les taux se chargent aussi **au
montage** (création : date du jour ; modification : date de l'écriture), par un appel explicite, puis à chaque
changement de date valide. **Société non assujettie à la date** (`subject = false`) : un avis discret sous le tableau
dit pourquoi aucune ligne de TVA n'est générée et que les codes imposables seront refusés, **selon `reason`** —
« société non assujettie à cette date » (`not_registered`) ou « année non réglée dans *Paramètres → TVA* »
(`year_not_set`) : une société inscrite qui n'a pas réglé son année ne doit pas lire qu'elle n'est pas assujettie
(C-4b-v1-2) ; le motif est celui du statut, jamais recomposé. **Asynchronie** : le statut, les taux et les propositions
(AC-3) rejoignent `inflight` (`:246`) — l'envoi les attend, comme les cours, et ne part jamais sur une proposition en
vol —, et n'écrivent la saisie qu'aux états où `canWriteEntry(phase)` l'admet (J1, J2a, J7 : jamais après la
formation du corps gardé, J2b et suivants). Le rebond du changement de date est **vidé à l'envoi**, comme
`refreshOnDate.flush()` (`:695`) : sans quoi une date changée juste avant *Valider* partirait avec le statut et les
lignes générées de l'ancienne date (validation P2, L-7). Test : une proposition en vol à l'envoi est attendue, la ligne
part avec son code ; une date changée puis envoyée aussitôt part après le statut de la nouvelle date.

**AC-3 — Proposition du code.** Au choix d'un compte sur une ligne (`selectAccount`, `:321`), si la colonne est
affichée et que la ligne n'a pas de code **choisi par l'utilisateur**, le formulaire appelle
`GET /vat-codes/proposal?accountId=&date=` (81-4b, client neuf `proposeVatCode` dans la feature `vat-codes`) et pose
`vatCodeId` s'il n'est pas `null`, avec la provenance (`account` ou `equivalence`) rendue lisible : « proposé par le
compte » / « équivalent pour la méthode ». Choisir un code, ou *Aucun*, marque la ligne « choisie » : aucune
proposition ne la touche plus. Au changement de date, les lignes dont le code vient d'une proposition sont reproposées
(la méthode a pu changer) ; une réponse périmée (compte ou date changés depuis) est ignorée (compteur de séquence par
ligne, patron `reloadSeq`). Un compte de rôle `VatPayable`, `VatRecoverable` ou d'une variante différée n'est jamais
proposé (aucun défaut, C-4a) : le formulaire ne fait pas l'appel. Échec de la proposition : aucun code posé, sans
message bloquant. **Un code proposé suit le compte et la date qui l'ont proposé** *(validation P2, M-5 : sans cette
règle, corriger un compte choisi par erreur laissait le code de l'ancien compte sur la ligne — un faux rattachement
que le serveur n'a aucune raison de refuser, p. ex. un code de vente sur une ligne de banque)* : quand la ligne porte un
code **proposé** (non choisi, non relu) et que la nouvelle proposition rend `null`, échoue, ou n'est pas demandée
(compte vidé, compte de TVA), ce code est **retiré** (la ligne repasse sans code ; si c'était la dernière base de son
groupe, la ligne générée suit le cycle de vie de l'AC-4) ; un code choisi ou relu n'est jamais retiré par une
proposition. **Deux voies dans `selectAccount`** (`:321-338`) : la voie mono-devise (`if (!multiCurrency)`, qui
pose le compte et sort) et la voie multi-devises (`applyAccountChange`) ; la proposition se branche **après les deux**,
sur le compte effectivement posé — la sortie anticipée « même compte » (`:323`) ne propose rien. Le texte de
provenance se choisit par deux appels littéraux (`account` / `equivalence`), non par une clé fabriquée (AC-13).
Tests : proposition posée, `null`, réponse périmée ignorée, ligne choisie non touchée, reproposition au changement de
date, les deux voies de `selectAccount`, un compte de TVA qui ne fait aucun appel ; **code proposé retiré** quand le
compte passe à un compte sans défaut (réponse `null`), à un compte de TVA, ou quand la proposition échoue, et quand la
reproposition d'un changement de date rend `null` ; code choisi gardé dans les mêmes cas.

**AC-4 — Rôle, groupe, ligne de TVA générée et liée.** Fonctions pures dans un module neuf
`frontend/src/lib/features/journal-entries/vat-lines.ts` (testé seul), appelées par le formulaire :
- **rôle dérivé du compte** (C-5-11) : une ligne codée sur un compte de rôle `VatPayable` ou `VatRecoverable` est
  `tax`, toute autre ligne codée est `base` (les rôles différés ne sont pas offerts, `VAT_ROLE_DEFERRED_NOT_SUPPORTED`
  jusqu'à TVA-7) ;
- **groupe par code** (C-5-3) : les lignes `base` d'un même code partagent un groupe ; un code neuf prend le plus petit
  numéro libre (1-999) ; une ligne relue garde son groupe (une écriture posée par l'API peut porter deux groupes au même
  code) ;
- **génération** : si la méthode à la date est `effective`, pour un groupe dont le code est de genre `sale` ou
  `purchase` **avec** une catégorie de taux, qui n'a **aucune** ligne `tax`, le formulaire **ajoute** une ligne `tax`
  du même code et du même groupe, **du même côté** que la base (crédit pour une vente au crédit, débit pour un achat au
  débit ; sens net de la somme des bases), sur le compte de rôle `VatPayable` (vente) ou `VatRecoverable` (achat) —
  rôles singletons (`crates/kesh-core/src/chart_of_accounts/mod.rs:121-135`), trouvés dans `accounts` —, montant
  `lineVatAmount(B, taux)` (`vat-purchase.ts:40`, parité avec `line_vat_amount` du serveur ; DRY : aucune seconde
  fonction d'arrondi), `B` = somme nette des bases du groupe en valeur absolue, taux = celui de la catégorie du code au
  chargeur daté. La ligne générée porte une marque « générée » et se **recalcule** quand une base du groupe, le code ou
  la date change, tant que l'utilisateur n'a pas retouché son montant ; retouchée, elle est gardée telle quelle
  (AC-6 avertit). Supprimer la ligne générée la retire ; elle n'est pas regénérée pour ce groupe tant que le code ne
  change pas (marque « TVA retirée » du groupe). Ne génère **rien** : méthode `net_tax_rate` ou `flat_rate` (§ 1.4 :
  la base se saisit TVA comprise, une phrase sous le tableau le dit), société non assujettie, code de genre
  `acquisition`, `outside` ou `correction`, code sans catégorie, aucun taux à la date (avis « aucun taux en vigueur au
  … » de 81-2b, `common-vat-rates-none-at-date`), compte de TVA du rôle voulu absent du plan (avis nommant le rôle et
  *Plan comptable*), statut illisible (AC-2), **base illisible ou ambiguë** (`readJournalAmount` : « 1.234 » ne génère
  rien, `canSubmit` la refuse déjà), **montant calculé nul** (base de quelques centimes : une ligne à 0.00 n'est pas
  une ligne) et **base nette nulle** (débits et crédits du groupe qui s'annulent). Le compte de TVA voulu s'entend
  **actif et imputable** (`accounts` peut porter des comptes archivés ou non imputables : le serveur refuserait la
  ligne) ; sinon, l'avis du compte absent. Une base en devise génère comme une autre : la ligne `tax` est toujours en
  CHF, calculée sur le CHF de la base (`debit` / `credit` de la ligne, jamais le montant en devise) ; un CHF de base
  qui change sans geste — cours arrivé après la saisie (`syncDerivedChf`) — **recalcule** une ligne générée existante
  non retouchée : la règle du geste, ci-dessous, borne la **création** d'une ligne, non son recalcul (validation P2,
  L-11) ;
- **quand la génération part — jamais seule, jamais sur une écriture relue** *(validation P1, H-1 : sans cette règle,
  ouvrir une écriture posée par l'API, ou saisir soi-même la ligne de TVA, doublait la TVA sans bruit)* : la génération
  ne s'exécute que **sur un geste de l'utilisateur dans la session** — choix ou changement de code, de compte ou de
  montant d'une ligne de base, changement de date — et jamais au chargement. Elle **ne court pas** pour un groupe
  relu (une ligne qui porte son `vat` à l'ouverture : son groupe est gardé tel quel, AC-7) tant que l'utilisateur
  n'en change pas le code, et **ne court pas** quand l'écriture porte déjà une ligne **sans code** sur le compte de
  TVA voulu (c'est que l'utilisateur saisit la TVA lui-même) ; un avis sous le tableau le dit —
  « Une ligne de TVA est déjà saisie sur le compte n : codez-la pour la lier à sa base » —, et c'est alors le code que
  l'utilisateur pose sur cette ligne qui en fait la ligne `tax` du groupe de ce code (rôle dérivé du compte, groupe :
  celui des bases du même code, sinon le plus petit numéro libre). Une ligne **codée** sur ce compte est la ligne `tax`
  de **son** groupe : elle ne bloque pas la génération d'un **autre** groupe *(validation P2, M-3 : « codée ou non »,
  écrit en P1, bloquait la génération du second code d'une écriture dont la première ligne de TVA était relue, venue
  de l'assistant ou retouchée, et l'avis demandait de coder une ligne qui l'était déjà)*. Une ligne `tax` posée à la main sur un groupe sans
  base montre la « Base déclarée » (ci-dessous) ;
- **cycle de vie de la ligne générée** : elle s'insère **juste après la dernière ligne de base** de son groupe (une
  ligne vide du brouillon n'est jamais écrasée, une ligne vide de fin de tableau reste) ; **toute** retouche de
  l'utilisateur — montant, compte, côté — la marque « retouchée » (elle ne se recalcule plus, ni ne se déplace) ;
  elle se **retire seule**, tant qu'elle n'est pas retouchée, quand sa génération cesse de valoir — le groupe n'a plus
  de base (code retiré, *Aucun*, ligne vidée), la date amène une méthode TDFN ou taux forfaitaire, un statut non
  assujetti, un code sans taux — ; retouchée, elle reste, et le serveur la jugera (rangs 5, 9, 10 de 81-4b). Un groupe
  sans ligne `tax` après un retrait garde, **en méthode effective seulement**, l'avertissement « aucune ligne de TVA »
  (AC-6 ; en TDFN et en taux forfaitaire, aucune ligne de TVA n'est attendue) ;
- **ligne `tax` sans base** : une ligne codée sur un compte de TVA dont le groupe n'a aucune base montre un champ
  « Base déclarée » (`baseAmount`, montant positif, même lecture que les montants, `readJournalAmount`) ; vide, la ligne
  sera refusée par le serveur (`VAT_TAX_LINE_WITHOUT_BASE`) : le formulaire le signale sous la ligne avant l'envoi,
  sans bloquer (le serveur juge).
Tests (`vat-lines.test.ts`) : vente et achat (côté, compte, montant), deux bases au même code (une ligne de TVA, somme),
deux codes (deux groupes, deux lignes), recalcul tant que non retouchée, gardée après retouche, retrait non regénéré,
chacun des cas « ne génère rien » (base ambiguë, montant nul, base nette nulle, compte archivé comprise), numéro de
groupe libre, groupe relu gardé, rôle dérivé du compte ; **écriture relue sans ligne de TVA codée : aucune ligne
ajoutée à l'ouverture, ni après un changement de libellé** (le test de la H-1 : rouge sur une génération d'effet) ;
ligne de TVA déjà saisie **sans code** sur le compte voulu : aucune génération, avis, puis codage de cette ligne ;
écriture relue codée à un code A (base et TVA), base ajoutée au code B : ligne de TVA du groupe B générée, sans avis
(la ligne codée du groupe A ne bloque pas) ; changement de
méthode par la date : ligne générée non retouchée retirée, retouchée gardée ; insertion après la dernière base.

**AC-5 — Scission déductible / non déductible.** Pour un code d'achat dont `deductiblePct` < 100, la ligne générée
porte la **part déductible** et une ligne **ordinaire, sans code** (C-4-18), au compte de la première base du groupe,
même côté, porte la part non déductible ; les deux se recalculent ensemble et se retirent ensemble. **Elles forment
une paire, et le cycle de vie de l'AC-4 s'applique à la paire** *(validation P2, M-4 : écrit en P1 pour une seule
ligne générée, il laissait la paire sans règle)* : la ligne non déductible s'insère juste après la ligne `tax` ;
**toute** retouche de l'une (montant, compte, côté) marque les **deux** « retouchées » (aucune ne se recalcule plus,
sans quoi la somme cesserait d'être celle d'une scission) ; supprimer l'une ne supprime pas l'autre, mais marque le
groupe « TVA retirée » (aucune regénération) et fait de la ligne restante une ligne retouchée ; le retrait seul (AC-4)
retire les deux, et seulement si aucune n'est retouchée. Une ligne non déductible relue est une ligne ordinaire sans
code : rien ne la rattache à la paire, et rien ne la recalcule. Fonction pure
`scinderTva(montant, pct)` dans `vat-lines.ts`, qui réemploie `lineVatAmount` pour la part déductible (non
déductible = montant − déductible, somme exacte), testée sur la **table de vecteurs de 81-4b, lue ou recopiée
telle quelle** (T0 : lue si 81-4b l'a posée dans un fichier du dépôt, recopiée avec sa source citée sinon ; 100, 0, 50,
33,33, demi-centimes). Test : achat 1000.00 à 8,1 % déductible à
50 % → 40.50 sur l'impôt préalable (`tax`), 40.50 sur la charge (sans code) ; à 33,33 % → somme exacte ; paire :
base modifiée → les deux recalculées ; part non déductible retouchée → la part déductible ne se recalcule plus ; l'une
supprimée → l'autre gardée, aucune regénération ; date passée en TDFN, paire non retouchée → les deux retirées.

**AC-6 — Écart averti, à l'écran et après l'envoi.** (a) **À l'écran** : pour chaque groupe dont le code a une
catégorie, le formulaire calcule l'attendu **selon la règle de 81-4b AC-5, telle qu'elle y est écrite et non
paraphrasée** — une ligne `tax` qui porte `baseAmount` se compare **seule**, à sa propre base (tolérance 0,01) ; les
autres lignes `tax` du groupe (sans `baseAmount`) se comparent **ensemble**, par la **somme** de leurs montants, à
`line_vat_amount` de la somme des bases du groupe (valeur absolue, sens ignoré), tolérance 0,01 × max(1, nombre de
lignes `base`), l'écart se portant sur la première d'entre elles ; part déductible pour un compte `VatRecoverable`
d'un code dont `deductiblePct` < 100 — et, au-delà de la tolérance, affiche sous la ligne « TVA attendue X, saisie Y (écart Z) » — avertissement, jamais blocage ; un groupe
imposable sans ligne `tax` en méthode effective (génération retirée) montre « TVA attendue X, aucune ligne de TVA ».
La règle de comparaison est **une** fonction pure de `vat-lines.ts`, testée sur les cas de 81-4b AC-5 (exacte, un
centime, deux centimes, deux bases, `baseAmount`, déductible 50 %, deux lignes `tax`). (b) **Après l'envoi** : les
`warnings` de la réponse du `POST` / `PUT` (81-4b) s'affichent en avis non bloquant (toast d'avertissement, une ligne
par avertissement, rang de ligne du formulaire par `formIndexOfServerLine`, `fx-lines.ts`, montants au format suisse) :
`VAT_AMOUNT_DEVIATION` (« Ligne n : TVA attendue X, saisie Y ») et `VAT_RATE_MISSING_AT_DATE` (« Ligne n : aucun taux
de la catégorie … à cette date ») ; un code d'avertissement inconnu s'affiche par son code. **Forme imposée par les
gardes i18n** (AC-13) : une **table littérale** code → `[suffixe de clé, repli français]`, un seul objet, une entrée
par ligne, dans un fichier neuf `vat-entry-warnings.ts`, résolue par **un seul** site de gabarit
(`i18nMsg` sur le gabarit `journal-entries-vat-warning-${entry[0]}`, repli `entry[1]`, variables de l'avertissement) — exactement le patron de `vat-settings-labels.ts`
(`:51-57`, `:77-78`), qui **est** un gabarit et que trois tables de `i18n-keys.test.ts` déclarent (AC-13) —, exportée
pour la garde de cardinalité (`CARDINALITES`) ; « Ligne n » est le rang **du formulaire** (`formIndexOfServerLine`,
+ 1), non le rang serveur, quand une ligne vide a été sautée. L'écriture est enregistrée :
`onSuccess` est appelé comme aujourd'hui. Types : `JournalEntryResponse` (`journal-entries.types.ts:62`) gagne
`warnings?: VatEntryWarning[]`.

**AC-7 — Envoi : `vat` de chaque ligne, au `POST` comme au `PUT`.** `LineDraft` (`form-helpers.ts:14-34`) gagne
`vat?: LineVatDraft` (`codeId`, `role`, `group`, `baseAmount`, plus l'état d'écran : provenance, « choisie »,
« générée », « retouchée ») ; `CreateJournalEntryLineRequest` (`journal-entries.types.ts:158`) gagne
`vat?: { codeId: number; role: 'base' | 'tax'; group: number; baseAmount?: string }` et
`JournalEntryLineResponse` (`:11`) `vat?: { codeId; role; group; baseAmount? }`. Les **deux** chemins de construction
du corps le portent : `lineToPayload` (`fx-lines.ts:189-214`, lignes en devise et société multi-devises) et la
construction CHF de `handleSubmit` (`JournalEntryForm.svelte:716-725`) — une fonction unique `vatToPayload(line)`
(DRY) ; une ligne sans code n'envoie **pas** de clé `vat` (corps identique à aujourd'hui, test d'égalité sur un corps
de référence). **Modification** : `lineResponseToDraft` (`form-helpers.ts:55-68`) relit `vat` (provenance « relue »,
« choisie », ligne `tax` « retouchée » : aucun recalcul silencieux d'une écriture posée par l'API), si bien que le
`PUT` **renvoie** le `vat` de chaque ligne — exigence de C-4a-p3-2 (sinon le `PUT` retire les codes). **Ce renvoi ne
dépend ni de la colonne affichée, ni de la liste des codes chargée, ni du statut** : il se fait depuis le brouillon, que
la colonne soit masquée par un échec de chargement ou non ; et un groupe relu n'est jamais regénéré (AC-4). Test (fiche
d'abord, rouge) : une écriture codée relue, dont on ne change que le libellé, part au `PUT` avec ses quatre attributs
par ligne, à l'identique — y compris quand `vatCodes` est `[]` et quand le statut échoue. Le type de réponse du rôle
accepte les quatre valeurs de l'API (`base`, `tax`, `base_deferred`, `tax_deferred`) : une écriture relue peut en
porter d'autres que celles que le formulaire pose, et les renvoie telles quelles. Le corps gardé du doublon (`kept`,
`:567`) porte `vat` sans traitement propre. Le lien « ligne en devise » : `vat` et `foreign` coexistent (81-4a AC-5).

**AC-8 — Refus du serveur, sous la ligne.** Les dix codes de 81-4b (`VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE`,
`VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_TAX_LINE_NOT_ALLOWED`,
`VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`, `VAT_BASE_LINE_ON_VAT_ACCOUNT`, `VAT_SALE_CODE_ON_EXPENSE_DEBIT`,
`VAT_GROUP_MIXED_CODES`, `VAT_TAX_LINE_WITHOUT_BASE`), `VAT_ROLE_DEFERRED_NOT_SUPPORTED` (81-4a) et le
`VALIDATION_ERROR` nommant `lines[].vat.codeId` (1452, sans `details.line`) s'affichent : sous la ligne de
`details.line` (traduite par `formIndexOfServerLine`, rang 1-based, patron du traitement des refus de devise,
`JournalEntryForm.svelte:843-858`) avec le **message du serveur** (déjà traduit), sinon en refus de formulaire
(`formRefusal`). Une table `isVatRefusalCode` dans un module neuf `vat-refusals.ts` (patron `fx-refusals.ts`), testée
contre la liste des codes. **Garde, par l'inventaire du complément** (D4-ter : on n'énumère pas les formes qui
marchent) : un test Vitest lit `docs/api-external.md` (précédent : `i18n-keys.test.ts` lit les catalogues par
`../crates/…`) et relève **toutes** les lignes du tableau des codes d'erreur de la § 10 (entre son titre `## 10.` et le titre `## `
suivant), de forme `` | `<statut à trois chiffres>` | `VAT_…` | `` — **quel que soit le statut** *(validation P2, M-2 :
la forme « `` | `409` | `` » écrite en P1 excluait les `400`, statut des onze codes de ligne ; appliquée à la lettre, la
garde ne relevait que quatre codes `409` et ne gardait rien)* —, dont le code commence par `VAT_` ; une ligne d'un autre
tableau (p. ex. le tableau des refus de l'avoir, `api-external.md:820`, de forme `` | texte | `VAT_…` | `400` … ``) ou
le tableau des **avertissements** de 81-4b (sans colonne de statut) n'est pas relevée — T0 le constate, et si la forme
les capture, leurs codes vont à `AUTRES_CODES_VAT` ; l'ensemble relevé doit égaler exactement l'union de deux ensembles clos — les codes
de ligne de `vat-refusals.ts`, et une liste **en dur** `AUTRES_CODES_VAT` des codes `VAT_*` du tableau qui ne sont pas
des refus de ligne (`VAT_CODE_DUPLICATE`, `VAT_CODE_IN_USE`, `VAT_RATE_NOT_VALID_AT_DATE`, les cinq clés de
`VAT_SETTINGS_REFUSAL_LABELS` de 81-3 — `VAT_PERIODICITY_INCOMPATIBLE`, `VAT_FLAT_RATE_NOT_ALLOWED`,
`VAT_REGISTRATION_OVERLAP`, `VAT_YEAR_FILED`, `VAT_SETTINGS_REASON_REQUIRED` —, `VAT_DEFAULT_ON_VAT_ACCOUNT`, et ce que
81-1b et 81-2b auraient ajouté, relu à T0) : un code du tableau qu'aucun des deux ne nomme
(un code `VAT_*` neuf, à classer), ou un code d'une liste absent du tableau, rougit. Sonde : une liste à laquelle on
retire un code rougit. (Le sous-ensemble « codes de ligne » ne se discerne pas dans le tableau : c'est pourquoi le test
inventorie le reste.) Les onze codes de l'AC-8 sont ceux que 81-4a et 81-4b ajoutent au tableau : T0 relit ses
lignes. La saisie reste modifiable (J1), comme pour les autres refus.

**AC-9 — Assistant TVA achat : inchangé dans son calcul, ses lignes codées par le formulaire.** `VatPurchaseAssistant`
et `vat-purchase.ts` ne changent pas de calcul (TVA-2.1 les remplacera). À l'insertion (`applyAssistant`,
`JournalEntryForm.svelte:578-596`), si la colonne est affichée (AC-1), le formulaire demande la proposition pour la
ligne de charge (AC-3) ; si elle rend un code d'achat et que la méthode à la date est `effective`, la ligne de charge
devient `base` de ce code et la ligne d'impôt préalable de l'assistant devient la ligne `tax` du même groupe, marquée
« retouchée » (aucune génération ni recalcul : la ligne de TVA de l'assistant **est** celle du groupe ; pas de
doublon) ; sinon les lignes restent sans code. ⚠️ L'assistant désigne le compte d'impôt préalable par le réglage de
facturation (`defaultVatRecoverableAccountId`, `journal-entries/+page.svelte:205`), le serveur juge la ligne `tax` par
le **rôle** du compte (C-4-17) : si ce compte n'a pas le rôle `VatRecoverable`, la ligne reste sans code (sinon
`VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`), et la charge seule est codée `base` — le serveur avertira l'absence de ligne de
TVA par `VAT_AMOUNT_DEVIATION`, `found` = `"0.00"` (AC-5 de 81-4b, C-4b-v1-4), que l'avis d'après envoi (AC-6) rend
« Ligne n : TVA attendue X, saisie 0.00 » (validation P2, L-8) ; le manuel le dit. ⚠️ **L'assistant ne sait ni scinder ni lire le taux du code** *(validation P1)* :
il pose la TVA entière au taux que l'utilisateur lui a fait choisir. Il ne **code donc pas** — charge et impôt
préalable restent sans code — quand le code proposé a `deductiblePct` < 100 (la ligne `tax` déclarée entière serait
avertie à tort « TVA attendue 40.50, saisie 81.00 » : l'achat à déduction partielle se saisit au formulaire, qui scinde,
AC-5) ; quand le **taux choisi** à l'assistant diffère de celui de la catégorie du code à la date, il code et
laisse le serveur avertir (l'écart de taux est une vraie information). La proposition de l'insertion est un appel
asynchrone : elle suit l'AC-2 (`inflight`, `canWriteEntry`) ; l'insertion ne l'attend pas pour s'afficher, et le
codage arrive ensuite sur les lignes que l'assistant vient de poser (repérées par leur marque, non par leur rang).
Tests : `JournalEntryForm.assistant.test.ts` reste vert sans modification ; tests neufs : insertion codée (effective,
code d'achat proposé), insertion non codée (pas de proposition ; TDFN ; compte désigné sans rôle ; code à
`deductiblePct` < 100). E2E `vat-purchase-assistant.spec.ts` vert.

**AC-10 — Fiche de l'écriture.** La fiche (`routes/(app)/journal-entries/[id]/+page.svelte:728-780`) montre une colonne
« Code TVA » si une ligne en porte un : le code court (et son libellé en bulle), le rôle « TVA » pour une ligne `tax`,
la base déclarée si posée. Le code se lit par la liste des codes (`GET /vat-codes`, inactifs compris, via la feature de
81-1b) ; un identifiant absent de la liste s'affiche `#id`. Test de page.

### Écran des comptes

**AC-11 — Rôles différés et code par défaut.** (C-4-7 de 81-4, laissé à cette story.)
- `AccountRole` et `ACCOUNT_ROLES` (`frontend/src/lib/features/accounts/accounts.types.ts:10-34`, commentaire « Les 10
  rôles » recompté) gagnent `VatPayableDeferred` et `VatRecoverableDeferred` **à la fin, dans l'ordre de
  `AccountRole::ALL`** de 81-4a (`crates/kesh-db/src/entities/account.rs:122-135`, où ils suivent
  `CurrentYearResult`) — le test miroir compare l'ordre (`toEqual`) : un ordre d'affichage propre le ferait mentir
  *(validation P2, L-1 : la fiche disait « après `VatPayable` »)* ;
  `ROLE_FALLBACK` (`routes/(app)/accounts/+page.svelte:68`, `Record<AccountRole, string>` : le compilateur l'exige) et
  les clés `account-role-vat-payable-deferred` / `account-role-vat-recoverable-deferred` (dérivées par `accountRoleKey`,
  `accounts.types.ts:41`) dans les quatre catalogues ; **les deux tests de `accounts.test.ts`** passent à douze, et
  leurs titres avec eux — le test de dérivation (`:33`, titre « pour les 10 rôles » ; `:50-58`, `toHaveLength(10)` et
  `new Set(keys).size` à `10`) **et** le test miroir (`:61-75`, « les 10 rôles du contrat backend »), liste en dur
  recopiée de `AccountRole::ALL` de 81-4a ; le commentaire de `ACCOUNT_ROLES` (« Les 10 rôles », `:22`) aussi (le
  jeton `10` se greppe, non sa phrase) ; et la famille résolue **en dur** `FAMILLES_RESOLUES['account-role-']` de
  `i18n-keys.test.ts` (`:1666-1670`) gagne `vat-payable-deferred` et `vat-recoverable-deferred` *(validation P2, L-2 :
  aucun test ne rougit sans elles — la garde de cette famille ne vérifie qu'une valeur au catalogue —, mais
  l'inventaire des clés demandées mentirait)*. Libellés : « TVA due
  (contre-prestations reçues) », « Impôt préalable (contre-prestations reçues) » (fr-CH ; les trois autres locales
  traduites). Le manuel dit que leur emploi viendra avec le mode « reçu » (TVA-7).
- Les dialogues de création et de modification (`:733-834`, `:836-942`) gagnent un champ **Code TVA par défaut**
  (liste des codes actifs + *Aucun* ; un code inactif déjà posé s'affiche et reste choisi), désactivé avec une phrase
  d'explication quand le rôle choisi est l'un des quatre rôles de TVA (conception § 1.2 ; le choix d'un tel rôle vide
  le champ). **Le champ est affiché** quand la liste des codes (`includeInactive=true`, chargée avec la page) est
  chargée et compte un code, ou quand le compte porte déjà un défaut ; masqué sinon. `createAccount` (`:271`) envoie
  `defaultVatCodeId` seulement s'il est posé ; `updateAccount` (`:351`) l'envoie (`null` = retiré) **seulement si le
  champ est affiché** — sinon il l'**omet** (absent = inchangé, 81-4a AC-4) : ni un échec de chargement ni une société
  sans code ne changent le corps de la requête, et un échec de chargement ne retire jamais un défaut (C-5-8). Si le
  champ est masqué (liste en échec) et que le serveur refuse tout de même, `VAT_DEFAULT_ON_VAT_ACCOUNT` (rôle de TVA
  donné à un compte qui porte un défaut) se dit en refus de formulaire. Refus du serveur (`VALIDATION_ERROR` nommant
  `defaultVatCodeId`, `VAT_DEFAULT_ON_VAT_ACCOUNT`) : message du serveur sous le champ. `AccountResponse`, `CreateAccountRequest`,
  `UpdateAccountRequest` (`accounts.types.ts:45`, `:115`, `:143`) gagnent le champ facultatif. Tests de page
  (`accounts-page.test.ts`) : création avec et sans code, modification qui retire, échec de chargement des codes →
  clé absente du corps, société sans code (liste vide) → clé absente du corps et champ masqué (les tests existants de
  la page gardent leurs corps attendus ; leurs mocks gagnent le client des codes, seule modification, comme à l'AC-1 —
  validation P2, L-10), rôle de TVA → champ désactivé et vidé, refus affiché.

### Grand livre et journal

**AC-12 — Le code de la ligne au grand livre et au journal (JSON et écran).** `kesh-report` :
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
l'autre société rend un rapport sans `vatCode`. Les
sites de construction (`general_ledger.rs:1029`, `journal_report.rs:223`, et ceux des tests : `general_ledger.rs:1186`,
`csv.rs:1792`, `:1963`, `:2167`, `pdf.rs:2930`, `:3580`, `:3592`, `:3635`, `benches/export.rs:163`, `:175`) reçoivent le
champ (recomptés au Dev Agent Record). **Le CSV, le PDF et l'outil MCP du grand livre ne changent pas** (C-5-7,
précédents C-15-1b-6 et 37-4 ; l'outil MCP recopie les champs un à un, `kesh-api/src/mcp/outils/grand_livre.rs:186-205`,
et ne lit pas le champ neuf — validation P2, L-12) :
leurs tests à l'octet restent verts. Écrans : `GeneralLedgerView.svelte` (liste de colonnes `ALL_COLUMNS` `:233`,
libellés `columnLabel` `:289`, cellules `:527-583`) et `JournalReportView.svelte` (`:97`) montrent une colonne « Code
TVA » **seulement si** une ligne du rapport en porte un. Au grand livre, c'est **la mécanique de « Justificatifs »**
(55-3b : condition sur le rapport, liste `columns` effective, tous les `colspan` dérivés de `COLUMN_COUNT` et des
`indexOf`) : la colonne `vat` se place **après « Libellé » et « Justificatifs », avant « Contrepartie »**, si bien que
« Débit », « Crédit », le solde progressif et « Lettrage » gardent leur position relative et que `BALANCE_LABEL_SPAN`,
`AFTER_BALANCE`, `MOVEMENTS_LABEL_SPAN` et `AFTER_MOVEMENTS` se recalculent sans rien écrire en dur ; son libellé passe
par un appel littéral de `columnLabel` ; la liste effective filtre **deux** colonnes facultatives (`documents`,
`vat`), non plus une (`:249-251`). Au journal, le tableau des lignes d'une écriture n'a pas d'en-tête (`:95-117`) : la
cellule du code s'ajoute après « Crédit », et la ligne en devise, dont le `colspan="3"` est **écrit en dur** (`:112`),
le dérive du nombre de cellules de la ligne (validation P2, L-4). Test : les lignes de rupture d'exercice, d'ouverture et de total gardent un
`colspan` juste avec la colonne (somme des cellules = nombre d'en-têtes). Types `reports.types.ts:219` et le type du grand livre gagnent `vatCode?: string`. Tests :
Rust (une ligne codée, une sans code, JSON), Vitest des deux vues (colonne absente sans code, présente avec).
`docs/api-external.md` : le champ `vatCode` des deux rapports, « depuis la release de l'Epic 81 » (C-1a-dev-7).

### Textes, manuel, recette

**AC-13 — i18n, quatre locales, gardes.** Clés neuves dans les quatre catalogues
(`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), dans un **bloc propre** à la story : colonne,
provenances, avis (statut illisible, rôle de TVA absent, TDFN TVA comprise, base déclarée manquante), écart (avec
`$expected`, `$found`, `$diff`), avertissements après envoi (`$line`, `$expected`, `$found`, `$category`), part non
déductible, fiche, champ des comptes et son explication, deux rôles, colonnes des rapports. **Préfixes conformes au
lint de propriété** *(validation P1, qui corrige la fiche : `journal-entry-vat-*` n'est PAS conforme)* : pour un
dossier de `features` dont le nom compte un tiret, `keyBelongsToFeature` exige le préfixe `<dossier>-`
(`lint-i18n-ownership.js`), soit **`journal-entries-vat-*`** (pluriel, comme `journal-entries-edit-conflict`) dans
`features/journal-entries` — le préfixe `journal-entry-` est celui de la dette #30, dont la liste `KNOWN_VIOLATIONS`
ne s'allonge pas —, `reports-ledger-*` / `reports-journal-*` dans `features/reports` (dossier d'un seul mot : premier
segment `reports`), `vat-codes-*` pour tout texte de la feature `vat-codes` ; les textes de l'écran des comptes et des
pages de `routes/`, hors `features`, sous `accounts-*` et `journal-entries-vat-*` — `npm run lint-i18n-ownership`
vert, sans entrée neuve à `KNOWN_VIOLATIONS`. **Gardes de `i18n-keys.test.ts`** *(validation P2, M-1, qui corrige
la P1 : le patron `vat-settings-labels.ts` n'est pas « sans gabarit », il en est un, `:78`)* : **un seul** gabarit neuf,
celui de la table des avertissements après envoi (AC-6), déclaré comme ceux de tva1-3 — une ligne
`'lib/features/journal-entries/vat-entry-warnings.ts  journal-entries-vat-warning-'` à `SITES_GABARIT_ATTENDUS`, le
préfixe et ses deux valeurs **en dur** à `MOTIFS_DYNAMIQUES` (`amount-deviation`, `rate-missing-at-date`), le préfixe
à `CARDINALITES` lu depuis la production (`Object.keys(VAT_ENTRY_WARNING_LABELS).length`, la table importée en tête
du fichier), `sitesGabarit` **14 → 15** et les commentaires « Les 12 préfixes dynamiques » / « Les 12 sites de
gabarit » recomptés (le jeton `12` se greppe) ; aucun autre gabarit, aucun ternaire dans le premier argument — la
provenance (AC-3), le libellé de la colonne et tous les autres textes passent par des appels `i18nMsg` littéraux.
`clesDepuisTsMin` n'est pas une garde de cardinalité (borne basse des clés lues dans les `.ts`) : il ne bouge que si
la garde le dit. ⚠️ Le lien de la table au serveur (les codes de `AvertissementTva` de 81-4b, `kesh-core`) n'a pas
de garde Rust à l'image de G28 : la cardinalité en dur de `MOTIFS_DYNAMIQUES` et l'affichage par son code d'un
avertissement inconnu (AC-6) en tiennent lieu — limite écrite (C-5-20) ; `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts:1458` (4317 à `b293a4a8c`) **recompté** depuis la source après le code, et
de nouveau par le second arrivé après les fusions de 81-1b et 81-2b — avec `sitesGabarit` (14 à `b293a4a8c`, +1 par la table de l'AC-6), `sitesNonResolus` (31),
`relais` (6) et `clesDepuisTsMin`, relevés par la garde dans le même passage et inscrits seulement s'ils bougent, chacun
avec sa cause. `i18n-entrees-a-variables.test.ts` (mêmes
variables dans les quatre locales) vert. Gardes du serveur sur les catalogues (`parity_between_locales`,
`textes_coherents.rs` G9, G29 pour les chapitres du manuel) vertes ; G24 et G28 ne lisent pas ces fichiers (relu à
T0). Tout repli Svelte égale la valeur `fr-CH` de sa clé.

**AC-14 — Manuel utilisateur FR.** Sans PDF (consignes communes). G29 : aucun `\section` neuf, sous-sections dans les
chapitres existants (liste de `docs/manual/chapitres.txt` inchangée).
- `chapitres/utilisateur/ecritures-comptables.tex` (`\subsection{Saisie d'une écriture en partie double}`, `:4-47`) :
  une `\subsection` neuve *Code TVA des lignes*, placée juste après *Exemple de saisie* (`:49`) — et non une
  sous-section de la `\subsection` de `:4`, qui serait une `\subsubsection` (validation P2, L-5) — la colonne, la proposition par le compte (et l'équivalent), la ligne de TVA générée et liée,
  son recalcul et la retouche, la scission déductible, l'écart averti (à l'écran et après l'enregistrement), la TDFN
  et le taux forfaitaire (base TVA comprise, aucune ligne de TVA), la base déclarée, ce que fait l'assistant TVA achat
  (`:47`) quand la colonne est là, la modification qui garde les codes, les refus courants et leur remède ;
  trois `\keshscreenshot` (colonne et ligne de TVA générée ; achat scindé ; écart sous une ligne), dont les PNG
  (`tva-saisie-*.png`, issus des captures de l'AC-15) **entrent au dépôt** dans `docs/manual/fr/screenshots/`
  (précédent : 37-x, `md-*.png` ; sans fichier, la macro retombe sur `_placeholder.png`, qui ne fait pas échouer la
  compilation) ; **les autres captures de l'AC-15 restent hors dépôt** ;
- `chapitres/utilisateur/plan-comptable.tex` (*Ajout d'un compte* `:24-47`, *Rôles des comptes* `:261`) : le code TVA
  par défaut (il propose, il ne s'impose pas ; changer le défaut ne touche aucune ligne ; jamais sur un compte de TVA)
  et les deux rôles différés ;
- `chapitres/utilisateur/rapports-comptables.tex` (*Grand livre* `:309`, *Journal des écritures* `:476`) : la colonne
  « Code TVA », absente des exports CSV et PDF.
Le manuel d'administration ne change pas.

**AC-15 — Tests, E2E et captures.**
- Vitest : `vat-lines.test.ts` (AC-4 à AC-6), `vat-refusals.test.ts` (AC-8), tests du formulaire
  (`JournalEntryForm.vat.test.ts` neuf : colonne, proposition, génération, scission, écart, envoi, modification,
  refus, assistant, **écriture relue sans ligne de TVA codée : aucune ligne ajoutée**, proposition en vol à l'envoi),
  `vat-entry.svelte.ts`, `vat-entry-warnings.ts` (table close, garde de cardinalité), fiche, écran des comptes, vues des
  rapports, client `proposeVatCode`, mocks de tests de pages (AC-1).
- E2E neuve `frontend/tests/e2e/journal-entry-vat-codes.spec.ts` (préréglage `with-company` ; montage par l'API :
  jeu suisse installé, `POST /vat-codes/swiss-set`, **inscription** couvrant la date des écritures
  (`POST /vat-settings/registrations`) **et** année réglée en méthode effective (`PUT /vat-settings/years/{year}`) par
  l'API de 81-3 — sans l'inscription, le statut rend `subject = false`, `reason = not_registered` (validation P2, L-3) —, rôles
  `VatPayable` / `VatRecoverable` présents au plan livré — relu à T0) : poser le défaut d'un compte de produit par
  l'écran des comptes ; nouvelle écriture sur ce compte → code proposé, ligne de TVA générée sur le compte de TVA due,
  contrepartie saisie, enregistrée ; fiche : code affiché ; modifier le seul libellé → codes gardés (relus par l'API,
  `vat` présent, **et aucune ligne de TVA ajoutée à la modification**) ; grand livre et journal : colonne « Code TVA » ; achat à 50 % déductible → scission ; TVA retouchée
  d'un franc → avertissement affiché après l'enregistrement. Specs existantes vertes : `journal-entries.spec.ts`,
  `journal-entry-unknown-outcome.spec.ts`, `vat-purchase-assistant.spec.ts`, `accounts.spec.ts`, et celles du grand
  livre et du journal (relues à T0).
- **Captures d'écran** (thème clair), sur une base de démonstration, jointes au Dev Agent Record et au prompt de la
  revue de code, hors dépôt (`kesh-gate-logs/epic-tva/tva1/tva15/captures/`) : formulaire sans colonne (société
  sans code) ; colonne avec code proposé et sa provenance ; ligne de TVA générée (vente) ; achat scindé ; écart affiché
  sous une ligne ; avertissement après l'enregistrement ; refus sous une ligne ; TDFN (phrase « TVA comprise », sans
  ligne de TVA) ; assistant TVA achat inséré et codé ; fiche de l'écriture ; dialogue d'un compte (champ actif, puis
  désactivé sur un rôle de TVA) ; grand livre et journal avec la colonne.

## Tasks / Subtasks

Tests d'abord, constatés rouges, puis le code.

- [ ] **T0 — Étape 0** : 81-4a, 81-4b, 81-1b, 81-2b fusionnées dans la branche de l'epic (sinon : s'arrêter et le
  dire ; aucune copie provisoire de leurs clients) ; relire au code chaque ligne citée (valables à `b293a4a8c`),
  écarts au Change Log, ligne lue citée ; relire la forme exacte de `GET /vat-codes/proposal`, des `warnings`, de la
  table de vecteurs de `scinder_tva` (où 81-4b l'a posée : si c'est un fichier du dépôt, le test TypeScript **le lit**
  au lieu de la recopier — une seule source, DRY ; sinon il la recopie et cite le fichier source), du chargeur daté et
  du client des codes (nom et paramètre `includeInactive`) ; les rôles `VatPayable` / `VatRecoverable` du plan livré
  (`assets/charts/*.json`) ; `sitesTotal`, `sitesGabarit`, `sitesNonResolus`, `relais` relus ; lignes `` | `<statut>` | `VAT_…` | `` du tableau de la § 10 de `docs/api-external.md`, tous statuts (AC-8).
- [ ] **T1 — Logique pure** (AC-4, AC-5, AC-6 a, AC-8) : `vat-lines.test.ts`, `vat-refusals.test.ts` (rouges), puis
  `vat-lines.ts`, `vat-refusals.ts`.
- [ ] **T2 — Types et clients** (AC-3, AC-6 b, AC-7, AC-11) : types des écritures, des comptes, des rapports ;
  `proposeVatCode` (test du client).
- [ ] **T3 — Formulaire** (AC-1 à AC-9) : `JournalEntryForm.vat.test.ts` (rouge), puis formulaire, `form-helpers.ts`,
  `fx-lines.ts` (`vatToPayload`), pages qui chargent `vatCodes` (et leurs tests de pages, AC-1). **Le formulaire
  compte 1549 lignes** : l'orchestration neuve (statut, taux, propositions, séquences, `inflight`, regénération) se
  range dans un module à runes `vat-entry.svelte.ts` (patron de `vat-rates-at-date.svelte.ts`, une instance par
  formulaire), non dans le composant, qui ne garde que le câblage.
- [ ] **T4 — Fiche et comptes** (AC-10, AC-11) : tests de page (rouges), puis fiche, `accounts.types.ts`, page des
  comptes, test miroir à douze rôles.
- [ ] **T5 — Rapports** (AC-12) : tests Rust (JSON, deux sociétés) et Vitest des vues (rouges), puis `kesh-report`
  et vues ; CSV et PDF inchangés constatés ; `docs/api-external.md`.
- [ ] **T6 — Textes et manuel** (AC-13, AC-14) : clés ×4, `sitesTotal` recompté, manuel FR.
- [ ] **T7 — E2E et captures** (AC-15).
- [ ] **T8 — Gates** (consignes communes, au dernier commit de code) : `cargo fmt`, `clippy` ; nextest **complète**
  (`kesh-report` est touché ; la consigne « complète » ne s'impose qu'à `kesh-db`, mais les tests du grand livre et
  du journal tournent sur base) ; gate frontend (`front.sh`) ; E2E partiel des specs touchées et neuves (AC-15) ; ne
  déclarer que ce qui a tourné, avec ses chiffres.

## Dev Notes

### L'existant, lu au code (`b293a4a8c`)

- **Formulaire** `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte` (1549 lignes) : props `:89-152`
  (`accounts`, `projects`, `initialEntry`, `recoverableAccountId`, `multiCurrency`…) ; état des lignes `:178-185`
  (`LineDraft[]`, deux lignes vides) ; colonne analytique conditionnelle `:193-196` ; rebond des cours sur la date
  `:294-318` ; `selectAccount` `:321-338` (applique `applyAccountChange` de `fx-lines.ts`) ; refus par ligne
  `lineRefusals` `:449`, `formRefusal` `:455` ; assistant : `applyAssistant` `:578-596`, confirmation de remplacement
  `:598-622`, montage de `VatPurchaseAssistant` en création seulement `:993-1003` ; équilibre `computeBalance` `:625` ;
  envoi `handleSubmit` `:688-750` — deux constructions de ligne : `lineToPayload` (multi-devises ou ligne en devise) et
  littéral CHF `:716-725` ; `transmit` `:773-905`, refus de devise traduits vers la ligne par
  `formIndexOfServerLine` `:843-858` ; tableau `:1005-1300`.
- **États de saisie** `entry-submit-state.ts` (J1…J7, doublon, résultat inconnu) : `vat` voyage dans le corps gardé
  sans traitement propre.
- **Brouillon** `form-helpers.ts` : `LineDraft` `:14-34`, `lineResponseToDraft` `:55-68`,
  `fromJournalEntryResponse` `:73`.
- **Types** `journal-entries.types.ts` : `JournalEntryLineResponse` `:11`, `JournalEntryResponse` `:62`,
  `CreateJournalEntryLineRequest` `:158`, `CreateJournalEntryRequest` `:190`, `UpdateJournalEntryRequest` `:213`.
- **Assistant d'achat** `vat-purchase.ts` : `lineVatAmount` `:40` (arrondi demi supérieur, parité avec
  `line_vat_amount` ; à réemployer, DRY), `buildPurchaseVatLines` `:77`, `isDraftLineNonEmpty` `:253` ;
  `VatPurchaseAssistant.svelte` lit les taux par `getVatRates` `:9`, `:72-79` (81-2b le passe au chargeur daté) ;
  compte d'impôt préalable = réglage de facturation (`journal-entries/+page.svelte:65`, `:205`), non le rôle.
- **Pages** : `routes/(app)/journal-entries/+page.svelte` (monte le formulaire `:421`) ; fiche `[id]/+page.svelte`
  (formulaire en modification `:610`, tableau des lignes `:728-780`, libellé analytique `:292-299`).
- **Comptes** : `accounts.types.ts` (rôles `:10-34`, `accountRoleKey` `:41`, `AccountResponse` `:45`,
  `CreateAccountRequest` `:115`, `UpdateAccountRequest` `:143`, sémantique full-replace) ; page
  `routes/(app)/accounts/+page.svelte` (1070 lignes : `ROLE_FALLBACK` `:68`, création `:271`, modification `:319-351`,
  sélecteurs de rôle `:783`, `:886`, champs de devise et de miroir `:804-822`, `:907-927`) ; test miroir
  `features/accounts/accounts.test.ts:55-75`.
- **Rapports** : `kesh-report` — `LedgerLine` `general_ledger.rs:233-283` (champs facultatifs en
  `skip_serializing_if`, patron `rate_source`), requête des lignes `:506`, construction `:1029` ;
  `JournalEntryLineRow` `journal_report.rs:57-84`, requêtes `:131-148`, `:159-175`, construction `:223`.
  Routes `kesh-api/src/routes/reports.rs:400`, `:492` (sérialisation directe). Vues `GeneralLedgerView.svelte`
  (`:242`, `:289`, `:527-583`) et `JournalReportView.svelte` (`:97`).
- **Réglage TVA** (81-3) : `getVatStatus(date)` `vat-settings.api.ts:34`, `VatStatusResponse` `vat-settings.types.ts:58-64`
  (`subject`, `reason`, `setting`).
- **Codes** (81-1a) : `GET /api/v1/vat-codes` (`crates/kesh-api/src/lib.rs:1356`), `VatCodeResponse`
  `routes/vat_codes.rs:85-102` (`code`, `label`, `kind`, `rateCategory`, `methods`, `deductiblePct` en chaîne,
  `active`) ; pas encore de client frontal (81-1b).
- **Manuel** : chapitres `docs/manual/fr/chapitres/utilisateur/` (77-0) ; `ecritures-comptables.tex:4-47`,
  `plan-comptable.tex:24-49`, `:261`, `rapports-comptables.tex:309`, `:476` ; l'assistant en devise :
  `comptabilite-multi-devises.tex:241`.

### Pièges

- **Le `PUT` retire les codes qu'il n'envoie pas** (C-4a-p3-2) : toute ligne relue doit repartir avec son `vat`, la
  ligne `tax` relue ne se recalcule pas (marque « retouchée »). C'est le test rouge de T3.
- **Pas de doublon de ligne de TVA** *(validation P1, H-1)* : « un groupe sans ligne `tax` » ne suffit pas — une
  écriture relue, ou saisie à la main, peut porter sa TVA **sans code** sur le compte de TVA, et le groupe de ses bases
  n'a alors aucune ligne `tax` au sens du rôle. La génération ne part que d'un geste de l'utilisateur, jamais au
  chargement, jamais sur un groupe relu, jamais quand l'écriture porte déjà une ligne **sans code** sur le compte de
  TVA voulu (AC-4 ; une ligne codée y est la ligne `tax` de son propre groupe, C-5-19) ; l'assistant a déjà sa ligne
  (AC-9).
- **L'équilibre** : la ligne générée déséquilibre l'écriture tant que la contrepartie n'est pas ajustée ; c'est voulu
  (saisie HT, conception), l'écran l'affiche par le bandeau d'équilibre existant. La saisie TTC est TVA-2.1.
- **Lignes en devise** : la ligne `tax` est en CHF ; une base en devise donne une ligne de TVA sur le CHF dérivé ;
  multi-devises : rien de neuf côté cours (la TVA n'a pas de devise propre). Tester une base en devise.
- **Arrondi** : `lineVatAmount` arrondit demi supérieur sur des montants positifs (≡ demi loin de zéro) ; ne pas
  écrire de second arrondi ; la garde `arrondi_centime_garde.rs` (Rust) ne concerne que `kesh-report` si l'on y
  formatait un montant (ici, une chaîne de code seulement).
- **Société sans TVA** : le formulaire ne fait aucun appel et n'a aucune colonne (AC-1) — c'est ce qui garde verts les
  tests existants du formulaire ; les pages, elles, chargent la liste des codes (`[]`) et leurs mocks de tests le
  disent.
- **Une réponse tardive n'écrit pas la saisie** : proposition, statut et taux arrivent après un clic de l'utilisateur,
  parfois après l'envoi ; `canWriteEntry` et `inflight` en décident (AC-2), comme pour les cours.

### Notes de version (à reprendre au CHANGELOG à la release)

- **Ajouté** — Saisie d'une écriture : colonne « Code TVA » (sociétés ayant des codes TVA), code proposé par le compte,
  ligne de TVA générée et liée à sa base, scission de la TVA partiellement déductible, écart signalé à l'écran et après
  l'enregistrement ; en TDFN et taux forfaitaire, la base TVA comprise sans ligne de TVA. Code TVA par défaut d'un
  compte, et deux rôles de compte pour les contre-prestations reçues (employés à partir d'une release ultérieure).
  Code TVA affiché sur la fiche de l'écriture, au grand livre et au journal (écran et API, `vatCode`).
- **Inchangé** — Société sans code TVA : formulaire identique. Exports CSV et PDF du grand livre et du journal sans
  code. Assistant TVA achat : même calcul ; ses lignes sont codées quand un code d'achat est proposé.

### Questions produit (registre, par union)

Q-5-1 à Q-5-6 au registre `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md` ; choix C-5-1 à C-5-13.
En résumé : génération automatique (Q-5-1) ; ligne générée au compte par rôle (Q-5-2) ; part non déductible au compte
de la première base (Q-5-3) ; exports sans code (Q-5-4) ; lignes de l'assistant codées seulement si le compte désigné
porte le rôle (Q-5-5) ; découpe 5a / 5b, **tranchée en validation P1 : non découpée** (Q-5-6, C-5-14). Choix de la
validation P1 : C-5-14 à C-5-18 (voir le registre). Choix de la validation P2 : C-5-19 (ligne de TVA saisie sans code,
seule à bloquer la génération ; code proposé retiré avec son compte ; paire de la scission), C-5-20 (gabarit unique des
avertissements après envoi, sans garde Rust de type G28).

### Références

- Conception (hors dépôt) § 1.2, § 1.3, § 1.4, § 3.1, § 12 ligne 1.5.
- Fiches `81-4a-ligne-codee-schema.md` (AC-3, AC-4, AC-5, C-4a-p3-2), `81-4b-ligne-codee-controles.md` (AC-3 à AC-6),
  `81-1b-codes-tva-ecran.md` (AC-1), `81-2b-taux-a-la-date-ecrans.md` (AC-1, chargeur daté), `81-3-reglages-tva-par-annee.md`.
- `CLAUDE.md` § *Recette visuelle*, § *Test Locally First*, § *Travailler à plusieurs développeurs* (fichiers communs :
  catalogues par bloc, `sitesTotal` recompté, pas de PDF).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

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
- 2026-12-05 — **Découpage** : la mère passe `split` ; filles `81-5a-ligne-codee-formulaire` (AC-1 à AC-10, part du formulaire des AC-13 à AC-15) et `81-5b-ligne-codee-comptes-rapports` (AC-11, AC-12, leur part des AC-13 à AC-15) ; recyclage constaté à la P2 (M-1 à M-4 nés des remédiations de la P1), déclencheur C-5-14, choix C-5-21, question Q-5-7. Annotation datée : l'avis « non découpée » de l'en-tête (« Taille ») valait jusqu'à cette date.
