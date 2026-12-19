# Story 91-1a1 : Paramètres en cinq onglets à adresse propre, et le composant d'onglets (#1248, #1252, #1884)

Status: drafted

> **Reprise après la TVA (2026-12-19).** Les Epics 81 à 84, 88 (gels) et 104 sont dans `main` (v0.26.x, v0.27.0) et dans
> la branche de l'epic (fusion `f00911d7c`). La fiche, validée le 2026-12-06 sur `main` d'avant la TVA, a passé le
> 2026-12-19 une **revalidation P1 (Opus) 0/1/9/4**, remédiée ici (Change Log) ; **les numéros de ligne et les décomptes
> ci-dessous sont recomptés sur `874da1143`**. Ce que la TVA a changé dans `/settings`, pris en compte au corps de la fiche :
> la page compte **quinze** sections (deux neuves : *Codes TVA* et *TVA*, réglages par année) ; les **quatre** cartes
> Taux de TVA, Codes TVA, TVA et Rappels débiteurs se placent **en bas de l'onglet Facturation**, chacune sous son
> `{#if isAdmin}` (Q8, M-1 de la revalidation) ; `/settings/vat` est la page des réglages TVA par année du contributeur.
> Aucune des trois PR de la TVA (#1997, #2157, #2158) ne touche `settings/invoicing/` (`git show --stat`, vide).
>
> **Décisions de Guy du 2026-12-19 (en séance)** : voir la section *Décisions de Guy du 2026-12-19* ; elles font foi sur
> tout texte antérieur de la fiche : **aucune redirection** (Organisation est servie à `/settings` même, `/users` est
> retirée), **cinq onglets à terme** (la TVA n'est pas un onglet), **manuel à la 91-1c par dérogation écrite**.
> **Étape 0 : validation suspendue jusqu'à l'entrée de la v0.27.1 dans `main`** (règle du 2026-12-04, `CLAUDE.md` § *Cadence* :
> une fiche dont le code change dans un epic absent de `main` se valide après son entrée ; arbitrage de l'orchestrateur du
> 2026-12-19). L'Epic 110 (`epic/110-corrections-0271`, v0.27.1) n'est pas dans `main` et sa 110-7 réécrit
> `settings/+page.svelte` (§ *Recoupements*) : **l'étape 0 ne bâtit sur aucune branche d'epic**, et ne reprend pas la branche
> de l'Epic 110 sans accord écrit de Guy. La validation reprend **après la v0.27.1**, par une **passe P3 complète (Opus)** qui
> recompte tout sur `main` (par exemple, sur la tête de l'Epic 110 : 127 `it` dans `settings-page.test.ts`, soit 120 déplacés
> au lieu de 117) ; les décomptes ci-dessous sont ceux de `874da1143`. La passe P2 (Sonnet, 0/0/4/11) est remédiée (Change Log).

> **Née du découpage de la 91-1a** (décision de Guy du 2026-12-06). La 91-1a rangeait *Paramètres* en sept onglets ;
> deux d'entre eux, **Rappels** et **TVA**, déplaçaient du code que des epics absents de `main` changeaient (Epic 90 : 90-3,
> page `settings/dunning` ; Epic 89 : 89-7, page `settings/vat-rates` ; Epics 81 à 83 du contributeur : TVA). Ils partaient
> à la **97-1** (`backlog`, ex-91-1a2, sortie vers l'Epic 97 le 2026-12-06 : Q10). **Depuis le 2026-12-19, la TVA n'est plus un
> onglet** (domaine « Exercice et TVA » du menu futur) : la 97-1 n'ajoute que **Rappels**. Cette fiche-ci porte le composant d'onglets et les **cinq onglets libres** :
> Organisation, Comptabilité, Facturation (avec ses comptes TVA, inchangés), E-mails et Utilisateurs. Le contrôle
> de recoupement est au § *Recoupements*. Fiche d'origine : `91-1a-menu-parametres-onglets.md`
> (statut `split`), dont les constats, les questions Q1 à Q7 et leurs réponses sont repris ici pour ce qui revient à la
> 91-1a1.
>
> **Couplage de release (validation P2).** Les textes doivent être vrais **à la fin de l'Epic 91**, qui part en une
> seule release, et non entre deux stories de l'epic. La **91-1a1, la 91-1b et la 91-1c partent ensemble** : la 91-1c ne
> sort pas de l'epic à la coupure si la 91-1a1 ou la 91-1b y reste, et réciproquement. **La fiche 91-1b n'existe pas encore** : le fichier d'epic lui impose ce couplage et le menu cible dont les textes dépendent.
>
> **Variante simple (décision de Guy du 2026-12-06, après la validation P4).** **La 91-1a1 ne fait que le code** : les
> cinq onglets et leurs adresses, le retrait de `/users` (**sans redirection**, décision du 2026-12-19), l'ouverture du groupe Administration, les clés
> de catalogue que demandent ses propres écrans et leurs replis, et les tests de tout cela, ainsi que les textes écrits
> dans ses propres fichiers (commentaires, JSDoc, noms de tests : § 12). **Elle ne touche pas au manuel**, ni à aucun
> autre texte qui nomme un lieu. La **91-1c** reprend tous les autres textes, dont le **manuel entier** (chapitre
> *Paramètres* compris), après la 91-1b, et décrit l'état final en une fois. La règle de partage, la table des textes
> cibles et la commande de relevé vivent dans la fiche 91-1c ; le § 12 ci-dessous énumère ce que la 91-1a1 garde.

*Fiche écrite le 2026-12-06 par découpage de la 91-1a (Opus 5.5), sur la branche `epic/91-nettoyage-menu-parametres`
après la reprise de `main` (`5371d3126`, fusion de `origin/main` à `772c228c1`). Epic 91 (nettoyage de la semaine, et
Menu et Paramètres, tranche 1). Issues : **#1248** (`technical-debt`, P4, « Composant d'onglets réutilisable »),
**#1252** (`enhancement`, P4, CR « Page Paramètres : rubriques en onglets, sans doublon du menu ») et **#1884** (cartes
montrées à des rôles qui ne peuvent pas ouvrir leur page ; passée de la 91-1b à la 91-1a par Q3, approuvée le
2026-12-05). Release visée : **après la v0.27.1** (la TVA est partie en v0.27.0), date à fixer par Guy, avec la 91-1b et la 91-1c, qui partent ensemble (Guy, 2026-12-06). **Aucune migration. Aucun changement du contrat de l'API. Aucun droit changé.** Code relu le 2026-12-19 à `874da1143` (fusion de `origin/main` à `8a53d2e04`) : **les numéros de ligne de la fiche d'origine (`5371d3126`) sont périmés** (230 fichiers du frontend et de `kesh-i18n` ont changé) et sont remplacés ci-dessous par ceux de `874da1143` ; le manuel est lu sur la même tête.*

Plan de référence : `kesh-gate-logs/ux-audit/analyses/architecture.md` (§ 1.2, § 2, § 4, § 6 « Tranche 1 ») et sa
maquette `maquette-menu.html` ; décisions A1 à A6 approuvées par le Project Lead (page de décision
`gestion/pages-de-decision/2026-12-05-audit-interface-reponses.html` du dossier de projet).

## Story

En tant qu'administrateur de Kesh,
je veux une page *Paramètres* rangée en onglets — Organisation, Comptabilité, Facturation, E-mails, Utilisateurs —,
chacun à sa propre adresse, sans carte qui ne fasse que renvoyer ailleurs,
afin de trouver chaque réglage à un seul endroit, d'y revenir par un lien ou un favori, et de ne plus chercher les
réglages de facturation hors des Paramètres.

En tant que comptable ou utilisateur en consultation,
je veux ne voir dans *Paramètres* que les onglets et les cartes que je peux ouvrir,
afin de ne plus tomber, par une carte, sur une page qui me renvoie à l'accueil.

## Ce qui se lit au code

Chemins relatifs à `frontend/src/` sauf mention. Lignes relues le 2026-12-19 à `874da1143`.

### 1. La page `/settings` : quinze sections, une seule page

`routes/(app)/settings/+page.svelte` (1515 lignes, pas de `+page.ts` : ouverte à tout utilisateur connecté). Sections,
dans l'ordre de la page (ligne du commentaire d'ouverture de chacune) ; **P14 et P15 sont les deux cartes neuves de la TVA**,
numérotées à la suite pour ne pas renuméroter P1 à P13 :

| # | Section | Début | Visible pour | Contenu, et ce qui l'enregistre |
|---|---|---|---|---|
| P1 | Organisation | 920 | tous (édition : Admin, `isAdmin`) ; **lecture de la société en échec : avis `settings-company-load-error` et bouton « Réessayer »** (l. 909-917, Story 105-5 ; la branche `settings-no-company` est retirée) | nom, type, adresse, IDE, langue des documents, e-mail de réponse, téléphone et site ; **cinq** blocs d'édition en ligne (l'IDE, Story 96-6, est éditable), chacun avec sa version et son conflit (`CompanyConflictNotice`, Story 34-6) |
| P2 | Comptabilité | 1249 | tous | langue comptable (lecture) ; `CurrencySettingsSection` (multi-devises, édition Admin) |
| P3 | Comptes bancaires | 1266 | tous | **liste en lecture** et bouton « Gérer dans Administration → Comptes bancaires » (`/bank-accounts`, l. 1270) — doublon (D-03 de l'audit) |
| P4 | Clés API | 1298 | tous | carte « Gérer » → `/settings/api-keys` (l. 1302) |
| P5 | Utilisateurs | 1316 | **tous** | carte « Gérer » → `/users` (l. 1320), page réservée à l'Admin : **lien mort** pour le Comptable et la Consultation (#1884) |
| P6 | Session | 1326 | Admin | `SessionIdleSection` : délai d'inactivité **et** « rester connecté » (interrupteur et durée, Story 2067a) ; le GET rend 403 aux autres rôles |
| P7 | Verrou de période | 1334 | tous | `lockBooks` / `releaseBooksLock` (`features/settings/settings.api.ts`) ; borne `maxLockDate` (veille du jour de Zurich) ; motif obligatoire au déverrouillage |
| P8 | Exercices comptables | 1402 | tous | carte « Gérer » → `/settings/fiscal-years` — doublon de l'entrée de menu (D-01) |
| P9 | Cours de change | 1416 | tous, **si multi-devises** | carte « Gérer » → `/settings/exchange-rates` (l. 1423) |
| P10 | Taux de TVA | 1438 | **tous** | carte → `/settings/vat-rates` (l. 1442, `settings-vat-rates-manage-link`), réservée à l'Admin (`vat-rates/+page.ts`) : **lien mort** (#1884) |
| P14 | **Codes TVA** (Story tva1-1b) | 1451 | Admin (`{#if isAdmin}` propre) | carte → `/settings/vat-codes` (l. 1457, `settings-vat-codes-manage-link`) ; page réservée à l'Admin (`vat-codes/+page.ts`) |
| P15 | **TVA** (Story tva1-3) | 1467 | **tous** | carte → `/settings/vat` (l. 1471, `settings-vat-settings-manage-link`), réglages TVA par année, réservée à l'Admin (`vat/+page.ts:10-11`, `throw redirect(302, '/')`) : **lien mort** pour le Comptable et la Consultation (#1884) |
| P11 | Modèles d'e-mail | 1480 | tous | carte → `/settings/email-templates` (l. 1484) |
| P12 | E-mail d'essai | 1493 | Admin | `EmailTestSection` (la route rend 403 aux autres rôles) |
| P13 | Rappels débiteurs | 1504 | **tous** | carte → `/settings/dunning` (l. 1508, `settings-dunning-manage-link`), réservée à l'Admin : **lien mort** (#1884) ; son texte (`settings-dunning-link`, fr-CH) promet **ce que la page des rappels ne fait pas** (point 3) |

La page tient une machinerie commune aux blocs de la société et au verrou : `fetchCompanyCurrent`, `adoptCompany(company,
seq, full?)` (l. 243, ordonne les réponses par version puis par séquence `nextSeq`), `companyIdentity.set`
(le nom affiché dans l'en-tête). Une seule garde de sortie : `guardUnsavedChanges({ isDirty: () => companyBlocksDirty() ||
booksLockDirty() })` ; `CurrencySettingsSection` et `SessionIdleSection` gardent chacune la leur. **Après la 110-7**
(`epic/110-corrections-0271`, point 10 et § *Recoupements*) : `adoptCompany` perd son troisième paramètre, `adoptBankAccounts`
et `bankSeq` naissent pour la section P3, `maxLockDate` devient un `$state` relu à l'entrée de chaque champ de date
(`refreshMaxLockDate`, #1129).

**Aucune entrée de menu ne mène aux taux de TVA, aux codes TVA, aux réglages TVA ni aux réglages des rappels**
(`routes/(app)/+layout.svelte:168-230` : `items` et `adminOnly` du groupe Administration ne les nomment pas) : les
cartes P10, P14, P15 et P13 sont **leur seul chemin** depuis *Paramètres*. Elles doivent rester quelque part
(Q8 ; les réglages TVA iront au domaine « Exercice et TVA » du menu futur, décision du 2026-12-19, M-4).

### 2. Les sous-pages et leurs gardes

| Page | Garde d'écran (`+page.ts`) | Ce que voit un non-Admin | Routes serveur (`crates/kesh-api/src/lib.rs`) | Story |
|---|---|---|---|---|
| `/settings/invoicing` | **aucune** | la page s'ouvre et dit « Accès réservé aux administrateurs » (`+page.svelte`, chaîne `{#if !isAdmin}`, l. 504 et suivantes) | GET : tous (`authenticated_routes`, `lib.rs:1686`) ; PUT : Admin (`admin_routes`, `lib.rs:353`) | 91-1a1 |
| `/settings/email-templates` | **aucune** | « Accès réservé aux administrateurs » | GET et PUT : Admin | 91-1a1 |
| `/users` → `/settings/users` | Admin, sinon `redirect(302, '/')` | renvoyé à l'accueil | Admin | 91-1a1 (l'adresse change, sans redirection) |
| `/settings/fiscal-years` | aucune | la page | — | 91-1a1 (verrou) |
| `/settings/vat-rates` | Admin, sinon accueil (`vat-rates/+page.ts`) | renvoyé à l'accueil | GET : tous (`lib.rs:1516`) ; POST/PUT : Admin | page de travail, adresse inchangée (carte en bas de Facturation) |
| `/settings/vat-codes` | Admin, sinon accueil (`vat-codes/+page.ts`) | renvoyé à l'accueil | Admin | page de travail, adresse inchangée (carte en bas de Facturation) |
| `/settings/vat` | Admin, sinon accueil (`vat/+page.ts:10-11`) | renvoyé à l'accueil | Admin | page de travail, adresse inchangée (carte en bas de Facturation) |
| `/settings/dunning` | Admin, sinon accueil | renvoyé à l'accueil | GET réglages et niveaux : tous ; écritures : Admin | **97-1** (onglet Rappels) |
| `/settings/api-keys` | (hors périmètre, 91-1b) | — | — | 91-1b |

Verrou de période côté serveur : pose `POST …/books-lock` dans `comptable_routes` (`lib.rs:836`, Comptable et Admin) ; levée
`…/books-lock/release` dans `admin_routes` (`lib.rs:612`).

### 3. Les textes des rappels vivent déjà dans *Modèles d'e-mail* (décision A2)

`routes/(app)/settings/dunning/+page.svelte` ne contient **aucun** texte d'e-mail : le formulaire d'un niveau ne porte
que le délai et les frais (l. 442-489). Les textes de rappel par niveau sont dans `settings/email-templates/+page.svelte` :
types `invoice_send` et `invoice_reminder` (l. 37), sélecteur de niveau (l. 263-284), API
`getEmailTemplate('invoice_reminder', lang, level)`. **La décision A2 est donc tenue par le code.** Il reste deux gestes :
le **renvoi** depuis l'onglet Rappels (97-1, il vit dans la page des rappels) et le **retrait de la promesse fausse**
de la carte P13 (`settings-dunning-link`). Ce second geste est **à la 91-1a1** : la carte reste en place pendant
l'intervalle (Q8), et une promesse fausse se corrige dans la story qui la trouve (`CLAUDE.md`, décision de Guy du
2026-12-05).

### 4. La page *Facturation* enregistre les comptes TVA d'un seul `PUT` — elle ne change pas de forme ici

`settings/invoicing/+page.svelte` : sept sections dans **un seul `<form>`** (l. 513), dont « Comptes TVA ».
`save()` (le `PUT` l. 417-445) envoie **tous** les champs à `PUT /api/v1/company/invoice-settings` avec `version`.
`UpdateInvoiceSettingsRequest` (`crates/kesh-api/src/routes/company_invoice_settings.rs:121`) : les trois comptes TVA
sont des `Option<i64>` **sans préservation** : un champ absent ou `null` **efface la désignation** (les trois sont
toujours envoyés à chaque `PUT`, `invoicing/+page.svelte:423-426`). La séparation des comptes TVA (le risque de données de
l'ancienne 91-1a) reste **hors de cette story** : la TVA n'est plus un onglet (décision du 2026-12-19, M-4) ; à reprendre
avec le domaine « Exercice et TVA » du menu futur. Ici, la page devient l'onglet Facturation
**avec ses sept sections**, comptes TVA compris ; seuls changent ses titres (D5). **Le corps du `PUT` ne doit pas
changer d'un octet** (AC 6).

### 5. Il n'existe aucun composant d'onglets — le commentaire de #1248 est faux

Le commentaire du 2026-11-24 sur #1248 dit le composant « livré par la story 50-5 … dans `components/ui/tabs/` ». **C'est
faux à `874da1143` comme à `origin/main`** : `components/ui/` ne contient ni `tabs/` ni `nav-tabs/` (`git grep -nE
'NavTabs|nav-tabs' -- frontend/src` : vide) ; ses 19 dossiers sont `amount button date-input dialog dropdown-menu
empty-state form-field icon-link input native-select notice page-header pagination select separator sonner status-badge
table tooltip` (recomptés le 2026-12-19) ; la branche `story/50-5-page-sauvegarde-export` ne porte que la fiche,
n'est pas dans `main`. #1248 est encore **ouverte**. La fiche 50-5 (D3) reste une étude utile : enveloppe de `bits-ui`
`Tabs` (installé, `"bits-ui": "^2.16.5"`, `package.json:46`), forme des enveloppes `ui/dialog/` et `ui/separator/`.

Trois pages écrivent leur `tablist` à la main : `routes/(app)/reports/+page.svelte` (`?tab=`),
`settings/email-templates/+page.svelte:312` (onglets de langue) et `invoices/due-dates/+page.svelte`. Leur migration
n'est pas dans cette story (#1532, écartée par l'Epic 94 jusqu'après la 91-1a).

### 6. La garde des saisies non enregistrées couvre déjà un changement d'onglet par adresse

`shared/navigation/unsaved-changes.svelte.ts` : `guardUnsavedChanges` pose un `beforeNavigate` qui retient toute
navigation `link`, `goto` et `popstate` quand l'hôte est sale, avec un seul dialogue même pour plusieurs gardes. Un onglet
qui est une **adresse** est une navigation : l'exigence de #1248 est tenue **sans code neuf**, pourvu que chaque onglet
pose sa garde. Utilisée par `settings/+page.svelte`, `settings/invoicing/+page.svelte`, `CurrencySettingsSection`,
`SessionIdleSection` (et deux composants hors périmètre).

### 7. Le menu et le repérage du groupe

`routes/(app)/+layout.svelte:168-230`, groupe Administration : `nav-settings` → `/settings` (l. 176, `items`, tous les
rôles) ; `adminOnly` : `nav-users` → `/users` (l. 196), `nav-invoicing` → `/settings/invoicing` (l. 197),
`nav-email-templates` → `/settings/email-templates` (l. 202). `findGroupKeyForPath` (l. 258-261) compare
**`it.href === pathname`** : sur `/settings/accounting`, aucune entrée n'égale l'adresse, et le groupe Administration ne
s'ouvre pas à l'arrivée (Q7) ; `/settings` (Organisation), `/settings/invoicing`, `/settings/email-templates` et, une fois
`nav-users` changée, `/settings/users` l'égalent déjà. `navTestid` dérive `nav-link-…` de l'adresse (l. 314-317, exemple
du commentaire l. 304) ; des E2E cliquent `nav-link-users`, `nav-link-settings`. La coque ne descend pas sous 1280 px
(`min-w-[1280px]`, l. 322).

### 8. Liens internes vers les adresses qui changent — ensemble clos

```sh
git grep -nE "['\"\`(]/settings(/vat-rates|/vat-codes|/vat|/invoicing|/dunning|/email-templates)?([#?'\"\`)]|$)|['\"\`(]/users([#?'\"\`)/]|$)" \
  -- frontend/src ':!*.test.ts' | grep -v '/api/v1'
git grep -nE "goto\(['\"\`]/(settings|users)|redirect\([0-9]+, *['\"\`]/(settings|users)" -- frontend/src
```

Relevé du 2026-12-19 (`/settings` reste l'adresse d'Organisation : tout lien qui vise `/settings` pour *Organisation* est bon ; celui qui la vise pour le *verrou* est mort) :

| Site | Cible | Suite (91-1a1) |
|---|---|---|
| `routes/(app)/+layout.svelte:176, 196, 197, 202` | `/settings`, `/users`, `/settings/invoicing`, `/settings/email-templates` | menu : 91-1b ; ici, Q7 (l. 196 : `nav-users` mène à `/settings/users`, et repérage) |
| `settings/+page.svelte:1320, 1442, 1457, 1471, 1484, 1508` | cartes Utilisateurs, Taux de TVA, Codes TVA, TVA, Modèles d'e-mail, Rappels | 1320 et 1484 disparaissent avec la page ; **1442, 1457, 1471 et 1508 (Taux de TVA, Codes TVA, TVA, Rappels) se déplacent en bas de Facturation (Q8), chacune sous son `{#if isAdmin}`** |
| `components/invoices/InvoiceForm.svelte:1026` | `/settings/invoicing` | inchangé : l'adresse reste |
| `features/onboarding/OnboardingFinalizeScreen.svelte:89` | `/settings/invoicing` | adresse inchangée ; libellé `onboarding-finalize-remedy-link` : **91-1c** (§ 12) |
| `routes/(app)/accounts/+page.svelte:1278` | `/settings/invoicing` (archivage d'un compte désigné) | **inchangé ici** : les comptes TVA restent dans Facturation |
| `features/dunning/FeeAccountMissingNotice.svelte:34` | `/settings/dunning` | adresse inchangée (97-1) |
| `features/vat-form/VatConcordanceSection.svelte:223` | `/settings/invoicing` | inchangé |
| `features/vat-form/VatFormScreen.svelte:486`, `features/vat-recoding/VatRecodingPeriodFilter.svelte:106` | `/settings/vat` | inchangé : la page reste à son adresse |
| **`features/vat-returns/VatFilingPanel.svelte:595`** et **`features/vat-returns/vat-returns-labels.ts:177`** (`BOOKS_LOCK_COVERS_PERIOD`) | `/settings`, pour le **verrou de période** | **à changer ici : `/settings/fiscal-years`** (le verrou y déménage, D6 ; sans cela le lien mène à Organisation). Le **libellé** (`vat-returns-books-lock-link`, « Paramètres → Verrou de période ») est un texte d'un autre domaine : **91-1c** (§ 12). Tests qui attendent `'/settings'` et passent à `'/settings/fiscal-years'` : `VatFilingPanel.test.ts:233`, `VatFilingPanel.correction.test.ts:161`, `vat-returns-labels.test.ts:141` |
| `shared/utils/notify.ts:226` | `goto('/settings/fiscal-years')` | inchangé |

Aucune ancre (`#…`) ni paramètre d'adresse ne vise ces pages (`git grep -nE "/settings[a-z/-]*#|/users#"` : vide ; seul
`/settings/exchange-rates?date=` existe, hors des onglets).

### 9. Gardes et inventaires qui nomment ces fichiers ou ces chemins

- **G3-bis** `crates/kesh-i18n/src/loader.rs:1225-1290` (`les_chemins_cites_aux_catalogues_existent`, l. 1239) : tout texte
  « Paramètres → X » d'un catalogue doit commencer par le titre d'une **section de `/settings`**,
  `SECTIONS_PARAMETRES: [&str; 12]` (l. 1260 : `settings-org-title`, `settings-accounting-title`,
  `settings-bank-title`, `settings-users-title`, `settings-books-lock-title`, `settings-api-keys-title`,
  `fiscal-year-title`, `vat-rates-title`, **`vat-codes-title`, `vat-settings-card-title`** (ajoutées par les stories
  tva1-1b et tva1-4b), `email-templates-title`, `dunning-title`) ; « Administration → X » contre
  `ENTREES_ADMINISTRATION` (14 entrées du menu : **à la 91-1b**, qui change le menu ; inchangée ici). La 91-1a1 **complète** `SECTIONS_PARAMETRES` pour que les **cinq onglets** y soient : trois y sont déjà (`settings-org-title`, `settings-accounting-title`, `settings-users-title`), **deux entrent** (`settings-tab-invoicing`, `settings-tab-email-templates` ; clés de D4, L-4 de la P2') et **`settings-bank-title` sort** (clé retirée à T7, aucun texte ne cite « Paramètres → Comptes bancaires » ; laissée, elle ferait paniquer `libelle`) : `[&str; 12]` devient **`[&str; 13]`** (12 + 2 − 1 ; recomptée le 2026-12-19, la cible « 10 → 11 » de la fiche d'origine était périmée) ; elle n'en retire une entrée
  (et sa clé morte) que si plus aucun texte de catalogue ne cite « Paramètres → <ce titre> » (grep de la valeur) : les
  autres restent, la **91-1c** retire celles dont elle réécrit le dernier texte, la 97-1 la carte des rappels. La liste reste ainsi verte à chaque étape de l'epic. ⚠️ Angle mort du garde : il ne contrôle que le **préfixe**.
  **Son commentaire se réécrit** (L-3 de la P2') : `loader.rs:1230-1232` dit « le titre d'une section de la page `/settings`
  (`settings/+page.svelte`). « Facturation » n'y figure pas — il n'a pas de carte sur cette page », ce que la story rend
  faux. Il dira : « `X` commence par le libellé d'un onglet de *Paramètres* (`settings/onglets.ts`), *Facturation*
  compris, ou par un titre de section ou de carte qu'un texte cite encore ».
- **Commentaire de G3, `loader.rs:1197`** : il nomme `settings-invoicing-title`, clé que T7 retire des quatre catalogues ; la story le réécrit avec `loader.rs:1231` (le titre de l'écran est désormais celui de l'onglet, `settings-tab-invoicing`). `tab-title.test.ts:16, 28` emploient « Paramètres — Facturation » comme donnée d'exemple : sans objet.
- **G3** `loader.rs:1195-1223` : `invoice-default-revenue-account-unusable` doit contenir « nav-administration →
  nav-invoicing » (« Administration → Facturation ») dans les quatre locales. **G3 reste inchangé et vert à la
  91-1a1** : la clé n'est demandée que par `InvoiceForm.svelte`, hors de *Paramètres* ; la **91-1c** réécrit la clé, son
  repli et G3 (règle du § 12).
- `frontend/src/lib/shared/i18n-keys.test.ts` : `sitesTotal`, `sitesNonResolus` (**33**, l. 1848), `relais` (**6**, l. 1849), familles (T7). (`ANGLE_MORT_CLE_EN_COLONNE`, l. 2105, nomme
  `settings/vat-rates/+page.svelte:65` : la page ne bouge pas, inchangée ; `FAMILLES_RESOLUES` l. 2210 ; couverture close l. 2340.)
- `components/ui/button/boutons-rouges-inventory.test.ts:201` nomme `routes/(app)/settings/email-templates/+page.svelte`
  (à suivre seulement si le fichier déménage, D1).
- `shared/utils/local-date-guard.test.ts:469, 474` nomment `routes/(app)/users/+page.svelte` (le fichier déménage).
- **Gardes d'inventaire de la charte (M-2 de la revalidation), qui nomment un fichier démantelé, déplacé ou qui écrit un champ ou un titre à la main** — à mettre à jour **dans la même story**, chacune avec le chemin ou la justification que sa table demande ; une table « ne fait que se raccourcir » : une entrée neuve ou injustifiée ne passe pas :
  - `components/ui/gabarit-inventory.test.ts:80, 83-85, 92, 104` (table `H1_A_LA_MAIN` : `settings/+page.svelte`, `users/+page.svelte`, `// 94-3b`). **Les entrées des l. 80, 83-85 et 92 disparaissent** (chaque onglet ouvre par un `<h2>`, D5, le `<h1>` étant celui du layout : `users/+page.svelte: 1` de la l. 92 sort comme les autres) ; **seule la l. 104** (`PAGINATION_A_LA_MAIN`) change de chemin, `users/+page.svelte` devenant `settings/users/+page.svelte`. **Les écrans neufs commencent par `PageHeader`** (EP1, AC8), jamais par un `<h1>` à la main : le layout de D5 le suit ;
  - `components/ui/notice-inventory.test.ts:29, 33, 42` (`EMPLOIS` : « la liste ne grandit qu'avec un déploiement voulu », l. 15-16) **et une entrée neuve** : D6 donne à Comptabilité « même chaîne et même message d'échec que P1 », donc un `<Notice tone="erreur">` avec « Réessayer » (modèle `settings/+page.svelte:898-905`) dans la page neuve `settings/accounting/+page.svelte`. Ou bien l'avis vit dans **un composant partagé de `features/settings`** (DRY) que montent Organisation et Comptabilité, et la table ne gagne que ce composant ; la story choisit l'un des deux et **justifie l'entrée neuve en revue** ; `components/ui/formulaires-inventory.test.ts:75-76, 95, 102` ; `components/ui/status-badge/pastilles-inventory.test.ts:49` (`users/+page.svelte`). **Rien à faire** à `components/ui/tableaux-inventory.test.ts:89-93` : aucune de ses cinq entrées (`api-keys`, `dunning`, `opening-balances`, `vat-codes`, `vat-rates`) n'est un fichier que la story déplace ou réécrit (la page Utilisateurs emploie `ui/table`, aucun `<table>`) ;
  - `components/ui/dates-inventory.test.ts:64, 66, 160-162` : tout fichier qui écrit un champ de date natif doit être inscrit à sa table (`DEPLOIEMENT` = « à la story de déploiement de #1897 », l. 34). `BooksLockSection.svelte` reprend les deux `<Input type="date">` du verrou (`settings/+page.svelte:1356, 1379` à la tête relevée par la revalidation, FO6) : **`DateInput` est un champ texte au format suisse, sans prop `max` ni contrôle de borne** (`date-input.svelte` : un `max` passé par `...restProps` tombe sur un champ texte où l'attribut est inerte). Le `max` du verrou n'est qu'un **confort de saisie** : le refus qui fait autorité est celui du serveur (`booksLockBoundNotPast`, commentaire de `settings/+page.svelte:806-815`) ; garder le champ natif préserve la grisaille du sélecteur et **le correctif #1129 de la 110-7** (`refreshMaxLockDate`), et il n'y a pas de « code de borne » à remplacer. **Décision de la fiche (variante simple, arbitrage de l'orchestrateur du 2026-12-19)** : le verrou garde ses deux champs natifs ; **#1897 décidera du sort de ce `max`** (le test `settings-page.test.ts:333` lit l'attribut), **`BooksLockSection.svelte` est inscrite à la table avec `DEPLOIEMENT`** (en remplacement de `routes/(app)/settings/+page.svelte`, que la story retire de la table si elle n'écrit plus de champ natif ; l. 64) ; écart FO6 déclaré (*Écarts laissés*), tenu par #1897 ;
  - `shared/utils/local-date-guard.test.ts:469, 474` (ci-dessus).
- **Commentaires qui nomment un fichier supprimé ou déplacé** (L-6 de la P1') : à la 91-1a1, puisque c'est elle qui
  réécrit `settings/+page.svelte` (désormais la seule page d'Organisation : **fichier conservé**, Organisation étant servie à
  `/settings`, décision du 2026-12-19) et déplace `users/`. Ensemble clos, à relancer au T0 :

  ```sh
  git grep -nE 'settings/\+page\.svelte|settings-page\.test|users/\+page\.(svelte|ts)' -- crates frontend scripts docs
  ```

  **Vingt-deux lignes le 2026-12-19** (douze le 2026-12-06 ; ventilation : dix suivent le chemin, huit suivent le contenu,
  quatre sont laissées). **Suivent le nouveau chemin** (le fichier `users/+page.svelte`
  ou `+page.ts` qui déménage ; `gabarit-inventory.test.ts:92` **disparaît avec son entrée** au lieu de suivre le chemin, seule la l. 104 le suit) : `gabarit-inventory.test.ts:92, 104`, `notice-inventory.test.ts:29`,
  `formulaires-inventory.test.ts:102`, `pastilles-inventory.test.ts:49`, `local-date-guard.test.ts:469, 474`,
  `i18n-keys.test.ts:1540` (commentaire), `admin/backup/+page.ts:5`, `admin/restore/+page.ts:4`. **Suivent le contenu** (le
  fichier `settings/+page.svelte` reste, mais change de rôle) : `account-links-k9.spec.ts:213` (disparaît avec l'exception,
  point 10), `i18n-libelle-en-dur.test.ts:1466`, `local-date-guard.test.ts:96` (commentaire : le verrou sort de la page),
  `dates-inventory.test.ts:64`, `gabarit-inventory.test.ts:80`, `notice-inventory.test.ts:42`,
  `settings-page-load-error.test.ts:6`, `kesh-i18n/src/loader.rs:1231` (phrase entière réécrite, G3-bis ci-dessus).
  **Laissés tels quels** : `i18n-keys.test.ts:912, 953, 1065, 1158`, historique daté de `sitesTotal`, qui dit le fichier
  d'alors (angle mort assumé).
- **`frontend/src/lib/shared/e2e-selecteurs-traduits.test.ts:150`** (L-1 de la P2') porte l'entrée
  `"homepage-settings.spec.ts :: Comptabilité"`. La garde rougit sur une entrée morte et sur tout sélecteur E2E neuf écrit
  sur un libellé français, et sa liste ne se complète pas : `homepage-settings.spec.ts` et `settings-tabs.spec.ts` visent
  les onglets par `settings-tab-<segment>` (D3, `idPrefix` = `settings`), jamais par leur libellé, et l'entrée est
  **retirée**.
- `features/exchange-rates/exchange-rates-i18n.test.ts:30` balaie `src/routes/(app)/settings`.
- `scripts/lint-i18n-ownership.js` : une clé d'un fichier de `lib/features/<f>/` appartient à `<f>` ; les fichiers de
  `src/routes/` et de `lib/components/` ne sont pas contrôlés.

### 10. Tests qui visent ces pages

- **Unitaires** : `settings/settings-page.test.ts` (**2441 lignes, 24 `describe(`, 122 `it(`** le 2026-12-19 — base du « compte avant et après » de T8 : session, e-mail d'essai, carte Codes TVA (l. 158), comptes
  bancaires (l. 219), verrou, adresse, conflits, multi-devises, cours de change, nom, IDE, textes longs, **garde des huit hôtes**, l. 2268),
  `settings/settings-page-load-error.test.ts` (186 lignes, 6 `it`, Story 105-5 : il monte la page, il suit Organisation),
  `settings/invoicing/settings-invoicing-page.test.ts`,
  **cinq** fichiers `users/users-*.test.ts` — `users-page.test.ts` (6 `it`), `users-page-load-error.test.ts` (12 `it`),
  `users-password-length-page.test.ts` (7 `it`), `users-dates-page.test.ts`, `users-roles-page.test.ts` — qui montent tous la page Utilisateurs, laquelle reçoit `SessionIdleSection` : **tous** demandent les mocks de `settings.api` et de `$app/navigation` (T8),
  **`settings/fiscal-years/fiscal-years-page.test.ts`** et **`fiscal-years-page-load-error.test.ts`** (8 `it`) (M-3 de la P1' : la page reçoit le verrou ; mocks à T8),
  **`settings/email-templates/email-templates-page.test.ts`** (existe : 149 lignes, 4 `it`), et les tests de TVA des cartes
  (`vat-codes/vat-codes-page.test.ts`, `vat-rates/vat-rates-page.test.ts` : chemins et textes seulement).
  (`dunning-page.test.ts` et `dunning-fee-account-page.test.ts` : 97-1.)
- **E2E — inventaire clos** (M-1 de la P1') des specs qui visitent ou attendent `/settings…` ou `/users`, leurs liens de
  menu, une carte ou le verrou. Commande (depuis `frontend/`), **152 lignes, 54 fichiers** le 2026-12-19 (112 et 38 le
  2026-12-06 ; seize fichiers neufs), sortie dans
  `kesh-gate-logs/e91/91-1a1/e2e-settings-users-2026-12-19.txt` ; à relancer au T0 :

  ```sh
  git grep -nE "/settings|/users|\\\\/settings|\\\\/users|nav-link-(users|settings)|settings-[a-z-]*-manage-link|books-lock" \
    -- 'tests/e2e/*.ts' 'tests/e2e/**/*.ts' | grep -vE "/api/v1|/company/invoice-settings"
  ```

  **À adapter (14)** — `/settings` **reste Organisation** (aucune redirection) : une spec qui y cherche une autre section
  casse, ainsi que toute spec qui va à `/users` (retirée sans redirection) :

  | Spec | Lignes | Adaptation |
  |---|---|---|
  | `account-links-k9.spec.ts` | 202, 213-214, 224 | `goto('/settings/accounting')`, et non `/settings` ; l. 224 attend `/settings/accounting` ; l'exception axe `dl.grid-cols-2`, qui vise le `<dl>` d'Organisation (`settings/+page.svelte`), n'a plus d'objet ici et passe à `settings-tabs.spec.ts` |
  | `email-templates.spec.ts` | 143-151 | la carte `settings-email-templates-manage-link` disparaît : passer par l'onglet *E-mails* ; titre de l'onglet |
  | `error-messages.spec.ts` | 66 | `goto('/settings/fiscal-years')` (verrou) |
  | `homepage-settings.spec.ts` | 50-57 | les quatre `<h2>` d'une même page deviennent les onglets de la barre, visés par `settings-tab-<segment>` (point 9, L-1 de la P2') ; *Comptes bancaires* n'y est plus |
  | `multi-currency.spec.ts` | 135 | `goto('/settings/accounting')` |
  | `settings-email-test.spec.ts` | 84, 130-133 | Administrateur : `/settings/email-templates` ; Comptable : même adresse, la sonde positive devient « Accès réservé aux administrateurs » (le verrou n'y est plus) |
  | `sidebar-navigation.spec.ts` | 112, 224, 233, 527, 826 | AC 9 |
  | `users.spec.ts` | 21, 28-29, 46 | AC 9 |
  | **`vat-codes.spec.ts`** | 90-92, 337-340 | l. 90-92 : la carte Codes TVA s'atteint depuis `/settings/invoicing` (bas de Facturation), non `/settings` ; **l. 337-340 (« un Comptable est redirigé et ne voit pas la carte ») attend `settings-vat-rates-manage-link` visible pour un Comptable sur `/settings` (l. 338) : c'est le lien mort de #1884, que l'AC 4 retire** : le test dit désormais qu'**aucune** des quatre cartes (`settings-vat-rates-`, `-vat-codes-`, `-vat-settings-`, `-dunning-manage-link`) n'est visible pour un Comptable, sur `/settings` comme sur `/settings/invoicing` |
  | **`vat-settings.spec.ts`** | 85-87 | la carte TVA depuis `/settings/invoicing`, non `/settings` |
  | **`products-vat-disabled.spec.ts`** | 62-65 | `nav-link-settings` puis la carte Taux de TVA : passer par l'onglet Facturation (`settings-tab-invoicing`) |
  | **`session-settings-remember.spec.ts`** | 64, 100 | la section Session (délai d'inactivité et « rester connecté ») passe à l'onglet Utilisateurs : `goto('/settings/users')` |
  | **`reconciliation-import-parametres-erreur-de-chargement.spec.ts`** | 82-89 | attend `settings-books-lock` sur `/settings` : le verrou passe à *Exercices* (`/settings/fiscal-years`) |
  | **`listes-contacts-articles-utilisateurs-erreur-de-chargement.spec.ts`** | 78 | `url: '/users'` devient `'/settings/users'` (sans redirection, l'ancienne adresse n'existe plus) |

  **Valables, inchangées (5)** (Organisation reste à `/settings`) : `company-address`, `company-contact-details`,
  `company-name`, `company-ide` (quatre `goto('/settings')`) — tous leurs `data-testid` sont ceux d'Organisation — et
  `company-name-header` (l. 63 : le titre contient toujours « Paramètres » ; l. 88).
  **Onglet Facturation, adresse et `data-testid` inchangés (13)** : `account-links` (l. 1115-1141 : axe de `main`, et
  position rendue au *Retour*), `accounts`, `invoice-minimum-amount`, `invoice-rounding-5-centimes`,
  `invoice-settings-write-off-accounts`, `invoice-write-off`, `montants-ambigus`, `onboarding-fin`,
  `settings-rounding-account`, `supplier-internal-number`, plus `settings-rounding-threshold`, `theme-couleurs` (l. 89) et
  `toast-erreur-persistante` (l. 228) : 13 specs, toutes à `goto('/settings/invoicing')`.
  **Pages de travail ou liens, adresse inchangée (20)** : `api-keys`, `bank-manual-statement`, `dunning`, `dunning-roundtrip`,
  `exchange-rates`, `fiscal-year-closing-journey`, `fiscal-years`, `fx-entries`, `fx-revaluation`,
  `listes-ecritures-plan-groupes-exercices-erreur-de-chargement`, `onboarding-bank-account`, `opening-balances`,
  `projects`, `projects-conflict`, `reminder-batch-refus-pdf`, `reminder-fees`, `supplier-invoice-draft-cycle`,
  `vat-rates-form`, et les deux qui ne vérifient qu'un `href` : `vat-concordance` (l. 285, `/settings/invoicing`),
  `vat-form` (l. 127, `/settings/vat`).
  **Menu, `nav-link-settings` inchangé (2)** : `audit-log`, `export-global` (l. 133).
  **Partition des 54 fichiers** (recomptée le 2026-12-19) : 14 à adapter + 5 valables + 13 de Facturation + 20 pages de
  travail ou liens + 2 de menu = 54 ; le T0 la refait depuis la commande.
  S'y ajoute la spec neuve `settings-tabs.spec.ts`. `docs/ci.md:157` nomme `users.spec.ts` « `/users` » (91-1c).

### 11. Manuel et documentation — à la 91-1c

**Décision de Guy du 2026-12-06** (variante simple, proposée par la validation P4) : la 91-1a1 **n'écrit aucune ligne
de `docs/manual/`** ni d'aucun document (guide de l'API, `.env.example`, READMEs, `docs/ci.md`, `docs/testing.md`,
`website/`). Le manuel **entier** est à la **91-1c** : le chapitre *Paramètres* (neuf ou réécrit), la note de tête de
`user-manual.tex` et la ligne de `docs/manual/chapitres.txt`, les captures (`md-reglage-multi-devises.png`,
`md-carte-cours-de-change.png`) et leurs légendes, U5 (`gestion-de-votre-compte.tex:4-8`), la légende de
`comptabilite-multi-devises.tex:100`, les règles visibles de *Paramètres* (que la T10 de la 91-1a1 lui remet, au Dev Agent Record) et les
lignes que la 97-1 reprendra. L'inventaire du manuel que cette section portait (commande R, sites relevés, PDF) est
passé dans la fiche 91-1c (§ *Inventaire du manuel*). `docs/ci.md:157` (`users.spec.ts` — `/users`) y passe aussi. Aucun lien du manuel ne vise `/users` (PDF aplatis : 0 occurrence) ; seule cette ligne de `docs/ci.md` la nomme.

**Catalogues** (`crates/kesh-i18n/locales/*/messages.ftl`) : **95 lignes fr-CH** portent un chemin « Paramètres → X » ou
« Administration → Facturation / Utilisateurs / Modèles » (recomptées le 2026-12-19, `kesh-gate-logs/e91/91-1a1/releve-2026-12-19.txt` ; 59 le 2026-12-06 : la TVA en a
ajouté). **Presque
toutes sont des messages d'autres domaines : elles sont à la 91-1c** (messages de refus des factures, du PDF, des
écritures, du rapprochement, de l'onboarding, **de la TVA**), **y compris** `error-fiscal-year-missing`,
`opening-balances-locked-no-fiscal-year` et `onboarding-finalize-remedy-link`, dont les replis
vivent dans des fichiers de la 91-1c (`notify.ts`, `opening-balances/+page.svelte`, `OnboardingFinalizeScreen.svelte`),
et les chemins des taux de TVA et des rappels. **« Paramètres → TVA »** désigne déjà la carte TVA (`error-vat-line-year-not-set`
et quatre autres, fr-CH l. 5287-5328 ; 14 occurrences dans `user-manual.pdf`) : la 91-1c les réécrit « Paramètres →
Facturation, carte *TVA* » (la TVA n'est pas un onglet, décision du 2026-12-19) ; **à ne pas confondre** avec un
onglet TVA, que plus aucune fiche ne prévoit. **À la 91-1a1** : seulement les clés que
demandent **ses propres écrans** (`frontend/src/routes/(app)/settings/(sauf opening-balances/)` et `users/`) — les clés
des onglets et du nom de la navigation, `settings-users-title`, `settings-dunning-link` (promesse fausse), —
et le retrait des clés mortes (T7). Une clé de catalogue et son repli (Svelte ou Rust) se réécrivent **ensemble**,
**dans une seule story** : celle qui possède le fichier du repli (§ 12).

### 12. Ce que la 91-1a1 garde des textes qui nomment un lieu (validation P2, refondue en P3, bornée en P4)

**Règle par fichier** (la règle complète, la table des textes cibles et la commande de relevé sont dans la fiche
91-1c, § *Règle de partage et commande de relevé*, qui seule les tient depuis la décision du 2026-12-06) : un texte
appartient à la story qui possède **le fichier où il est écrit**. La 91-1a1 possède ses propres fichiers de code —
`frontend/src/routes/(app)/settings/**` hors `opening-balances/`, `frontend/src/routes/(app)/users/**`,
`frontend/src/lib/features/settings/**` — et, dans les catalogues, les seules clés que ces écrans demandent. **Tout texte
de ces fichiers** est à elle : libellés, replis, commentaires, JSDoc, noms de `describe` et de `it` ; et, dans les
autres fichiers de code, les seuls commentaires qui nomment un **fichier** qu'elle supprime ou déplace (§ 9). Aucun fichier de
`docs/`, du manuel ni d'un autre domaine.

**Ce que la 91-1a1 garde** (commande de relevé de la 91-1c, rejouée le 2026-12-19 sur `874da1143`, restreinte aux
chemins ci-dessus et aux clés de ses écrans : **39 lignes**, recomptées ; sortie complète dans
`kesh-gate-logs/e91/91-1a1/releve-2026-12-19.txt`). Chacune avec son sort ; le texte cible est celui de la table de la
91-1c :

| Lignes | Texte | Sort à la 91-1a1 |
|---|---|---|
| catalogues, `settings-bank-manage` et `settings-bank-manage-hint` (fr-CH l. 2301-2302 ; de-CH, en-CH, it-CH l. 2211-2212) — 8 | « Administration → Comptes bancaires » | **retirées** avec la carte P3 (T7) |
| `settings/+page.svelte:1271, 1277` — 2 | replis des deux clés ci-dessus | **retirés** avec la carte P3 |
| `settings/+page.svelte:920, 1249, 1326` — 3 | commentaires « Section Organisation / Comptabilité / Session » | suivent leur section dans l'onglet qui l'accueille ; le commentaire de la section Session nomme l'onglet *Utilisateurs* |
| `features/settings/SessionIdleSection.svelte:4` (JSDoc) et `SessionIdleSection.test.ts:2` — 2 | « Administration → Paramètres » | **réécrits** : « Paramètres → Utilisateurs » |
| `features/settings/CurrencySettingsSection.svelte:4` et `CurrencySettingsSection.test.ts:1` — 2 | « Paramètres → Comptabilité » | **vrais** après la story (onglet *Comptabilité*) : inchangés |
| `settings/exchange-rates/+page.svelte:2` — 1 | « *Paramètres → Cours de change* » | **réécrit** : « Paramètres → Comptabilité, carte *Cours de change* » |
| `settings/invoicing/settings-invoicing-page.test.ts:1, 72, 165, 232, 319, 334, 422, 508, 571, 700, 829, 965` — **12** | « Administration → Facturation » (en-tête et `describe`) | **réécrits** : « Paramètres → Facturation » |
| `settings/settings-page.test.ts:74, 1358` — 2 | « page Paramètres — section Session » ; « section Comptabilité » | suivent leur `describe` au découpage par onglet (T8) : « onglet Utilisateurs — session » ; « onglet Comptabilité » |
| `features/settings/EmailTestSection.test.ts:350, 358` — 2 | « Complétez-la dans Paramètres → Organisation » | **vrais** (onglet *Organisation*) : inchangés |
| `features/settings/settings.api.ts:105, 115` — 2 | `Promise<SessionSettings>` | **faux positifs** de la commande (le `>` d'un type) |
| **`settings/vat-codes/+page.svelte:2`** et `vat-codes/vat-codes-page.test.ts:2` — 2 | « *Paramètres → Codes TVA* » | **réécrits** : « Paramètres → Facturation, carte *Codes TVA* » (les cartes TVA s'ouvrent depuis Facturation) |
| **`settings/vat/+page.svelte:2`** — 1 | « *Paramètres → TVA* » | **réécrit** : « Paramètres → Facturation, carte *TVA* » |

Total : 8 + 2 + 3 + 2 + 2 + 1 + 12 + 2 + 2 + 2 + 2 + 1 = **39** lignes : 8 de catalogues, 12 de Svelte et TypeScript hors
tests (`settings/+page.svelte` 5, `SessionIdleSection.svelte` 1, `CurrencySettingsSection.svelte` 1, `exchange-rates` 1,
`settings.api.ts` 2, `vat-codes` 1, `vat` 1 = 12), 19 de tests unitaires (`SessionIdleSection.test.ts` 1,
`CurrencySettingsSection.test.ts` 1, `settings-invoicing-page.test.ts` 12, `settings-page.test.ts` 2,
`EmailTestSection.test.ts` 2, `vat-codes-page.test.ts` 1). La fiche d'origine en comptait 35 (8 + 10 + 17) : +1 pour le
douzième `describe` de Facturation, +3 pour les trois fichiers de la TVA. Aucune ligne de `docs/`, du manuel, de Rust ni d'E2E.
**Contrôle de l'AC 10** : la même commande, restreinte à ces chemins et à ces clés, ne rend plus que des lignes vraies
(les quatre lignes « vraies » et les deux faux positifs ci-dessus, plus celles que la story écrit), listées au Dev
Agent Record.

## Recoupements

Contrôle du 2026-12-06, au code de `origin/main` (`772c228c1`) et des branches distantes, par
`git diff --name-only origin/main...origin/<branche>` (les branches `story/…` non encore fusionnées dans leur epic
comprises : 70-1, 70-1c, 80-1a, 89-1, 89-7, 90-1, 90-3, 93-1, 94-1) ; **repris le 2026-12-19** sur `origin/main`
`8a53d2e04` et sur `epic/110-corrections-0271` et ses stories (110-7, 110-8, 110-9) : voir *Epic 110* et *Epic 97*
ci-dessous. Le contrôle des autres epics du 2026-12-06 se refait au T0.

**Sans recoupement avec la 91-1a1** : Epic 70 (aucun fichier du frontend ; catalogues sans clé des familles
`settings-`, `email-templates-`, `users-`, `nav-` ; manuels `admin-manual.tex` et `user-manual.tex` seulement), Epic 93
(dépendances, aucun fichier du frontend ni du manuel), Epic 89 hors 89-7 (89-1 : `boutons-rouges-inventory.test.ts`
l. 223, non voisine de la l. 201 ; manuel `securite.tex:70, 78`, `comptes-bancaires.tex:125, 138`, lignes distinctes des
sites de la 91-1a1), Epic 90 (ses fichiers du frontend — `settings/dunning/*`, `InvoiceForm`, `credit-notes`, `invoices`,
E2E `dunning`, `reminder-fees`, `montants-ambigus`, `helpers/api-fixtures.ts`, `credit-notes`, `invoices` — ne sont pas
touchés par la 91-1a1). **Le manuel n'est plus touché par la 91-1a1** (décision du 2026-12-06) : ses recoupements
(Epic 89 : `securite.tex`, `comptes-bancaires.tex` ; Epic 90 : `premier-demarrage.tex`, `facturation.tex` ; 94-1 :
`plan-comptable.tex:259` ; 80-1a : `plan-comptable.tex:68`, `comptabilite-multi-devises.tex:29` ; Epic 77 :
`bienvenue-dans-kesh.tex`, note de tête de `user-manual.tex`) sont passés à la fiche 91-1c, § *Recoupements du manuel*.

**Recoupements qui subsistent** (le second arrivé résout ; aucun ne demande un choix de produit, sauf mention) :

| Fichier | Autre story | Ce qu'elle y fait | Ce qu'y fait la 91-1a1 | Pour l'éviter |
|---|---|---|---|---|
| `routes/(app)/settings/email-templates/+page.svelte` | **94-1** (Epic 94, **livré**, dans `main` : `email-templates/+page.svelte:247`) | `email-templates-type-label-colon`, `-level-label-colon` | titres (D5), `EmailTestSection` ajoutée | **sans objet** (livré, plus aucun conflit possible) ; le fichier reste en place (D1) |
| `routes/(app)/settings/invoicing/+page.svelte` | **contributeur, Epics 81 à 84, 88, 104** (dans `main`) | rien (vérifié le 2026-12-19 : aucune des trois PR de la TVA ne touche `settings/invoicing/`) | titres (D5) seulement | **laisser le fichier en place** (D1) : la 91-1a1 n'y change que les niveaux de titre |
| `routes/(app)/users/+page.svelte` → `settings/users/` | **94-3** (Epic 94, **livrée**, `done` ; la **94-3b** est `drafted` et reprise par l'Epic 101) ; **story proposée « page Utilisateurs en quatre langues »** (#1777, sortie de la 94-3, décision de Guy attendue) | #1531 ; #1777 : environ cinquante chaînes de la page | déménagement (l'adresse change, sans redirection), titre en clé i18n (D5) | inévitable (l'adresse change). Proposé : un **commit de déménagement pur** (`git mv` seul), pour que la détection de renommage de git reporte les lignes de l'autre ; le titre prend la clé `settings-users-title` (Q10) ; le reste est à #1777 |
| `shared/utils/local-date-guard.test.ts` | **94-3** (livrée, dans `main` ; D5 : entrée `ALLOWLIST_INSTANTS` d'`api-keys`) | a retiré une entrée | l. 469, 474 : chemin de `users/+page.svelte` | lignes voisines : conflit probable, mécanique |
| `routes/(app)/settings/+page.svelte` (réécrite : Organisation) | **94-4** (Epic 94, **livré**, `done` : `NAME_MAX = 70` est dans le code, `settings/+page.svelte:378`) ; **110-7** (voir *Epic 110*) | garde de cohérence de la longueur du nom (déjà livrée) | le bloc du nom reste dans la page, qui devient Organisation (D7) | **sans objet** pour l'Epic 94 (rien à lui dire) ; seule la 110-7 est à reprendre (*Epic 110*) |
| `frontend/tests/e2e/company-name-header.spec.ts` | **94-4** (#1588, **livrée**) | a réécrit le test « lecture de la société en échec » | l. 63 et 88 : `['/settings', 'Paramètres']` et `goto('/settings')` (inchangées : Organisation reste à `/settings`) | tests distincts ; le second arrivé résout |
| `routes/(app)/+layout.svelte` | **94-1** (livrée, dans `main`) ; **80-1b** (Epic 80, à venir) | l. 108 (`nav-invoices`) ; entrée « Baux » | Q7 : l. 196 et `findGroupKeyForPath` (l. 258-261) | lignes distinctes |
| catalogues, `i18n-keys.test.ts` (`sitesTotal`) | Epics 89, 90, 94, 80 ; **Epics 107 et 108** (v0.27.1) | leurs blocs ; aucune clé `settings-*`, `users-*`, `nav-*` ; `email-templates-*-colon` (94-1) ; **107 et 108 : `i18n-keys.test.ts` seul (compteurs)**, par `git diff --name-only origin/main...` | clés des onglets ; chemins (Q5) | règle des fichiers communs : les deux côtés, compteurs recomptés (T7) |

**Contributeur, Epics 81 à 84, 88 et 104 (TVA), entrés dans `main`** : la 91-1a1 **ne touche pas** les pages `settings/vat-rates/`,
`settings/vat-codes/` et `settings/vat/` (sauf le commentaire de tête des deux dernières, § 12) ni la section « Comptes TVA »
de `settings/invoicing` (sauf ses niveaux de titre). Ce qui reste commun : les catalogues, un bloc chacun (les manuels sont
à la 91-1c). Le contributeur a modifié `settings/+page.svelte` (deux cartes neuves, P14 et P15) : relu ci-dessus.
**À dire à son agent** (message de synchronisation, début d'epic) : les quatre cartes de la TVA et des rappels passent en bas
de l'onglet Facturation, chacune sous `{#if isAdmin}` ; la page `/settings/vat` ne bouge pas ; la TVA **n'est pas un onglet**.

**Epic 110 (110-7, 110-8, 110-9)**, dans `epic/110-corrections-0271` (v0.27.1), pas encore dans `main` au 2026-12-19 :
- **110-7** (`origin/story/110-7-societe-et-reglages`, fusionnée dans l'epic) réécrit `settings/+page.svelte` (+110/−34) :
  `adoptCompany` perd son troisième paramètre (D7 ne cite plus `adoptCompany(company, seq, full?)`) ; `adoptBankAccounts`
  et `bankSeq` naissent pour la section Comptes bancaires (#1014), **que la 91-1a1 supprime** : ce code sort avec elle ;
  `maxLockDate` devient un `$state` relu à l'entrée de chaque champ de date (`refreshMaxLockDate`, #1129) : **`BooksLockSection`
  l'emporte** (AC 7, « mêmes bornes ») ; `settings-page.test.ts` +129 lignes (T8 : les `it` du verrou suivent le verrou, ceux des
  comptes bancaires sortent avec la section) ; fichier neuf `settings/company-conflict-describedby.test.ts` (à classer au T0).
  #1014 et #1129 figuraient dans la 91-3 (sortie vers la v0.26.0) : elles sont au milestone v0.27.1.
- **110-8** : aucun fichier de `settings/` ni de `users/` ; recoupement limité aux catalogues et à `i18n-keys.test.ts` (règle
  des fichiers communs : compteurs recomptés).
- **110-9** : aucun fichier de `settings/` ni de `users/`.
- **Ordre** : la 91-1a1 se valide et se développe **après l'entrée de l'Epic 110 dans `main`** (v0.27.1) ; **elle ne bâtit pas sur la branche de l'epic** sans accord écrit de Guy (`CLAUDE.md` § *Cadence*). Sur la tête de l'Epic 110, relevé de la revalidation P2 : `settings-page.test.ts` = **127 `it`**, 24 `describe`, 2570 lignes (cinq `it` neufs : #1129 pour le verrou, #997 et #991 pour Organisation, deux de #1014 qui sortent avec la section Comptes bancaires), soit 127 − 7 = **120 `it` déplacés** ; `settings/+page.svelte` +110/−34 (le verrou passe de la l. 1334 à la l. 1388) ; `i18n-keys.test.ts` `sitesTotal` 5545 → 5558 ; fichier neuf `settings/company-conflict-describedby.test.ts`, qui **lit la source de `+page.svelte`** (`readFileSync(resolve(ICI, '+page.svelte'))`) : il reste valable parce qu'Organisation garde ce chemin (à classer par la P3).
- **Epics 107 et 108** (v0.27.1) : seul `i18n-keys.test.ts` (compteurs, déjà couvert par T7).

**Epic 97** : `/settings/vat` est la page des réglages TVA par année du contributeur ; **le plan de la 97-1 est caduc là où il
l'est** : plus d'onglet TVA (décision du 2026-12-19, M-4), plus de redirection `/settings/vat-rates` → `/settings/vat`
(règle de Guy du 2026-12-10), plus de retrait des cartes TVA de Facturation, plus de séparation des comptes TVA. Reste à la
97-1 l'**onglet Rappels** seul (`/settings/dunning`, sixième onglet, plafond de NA8 tenu), avec le retrait de la carte des
rappels et le renvoi vers *E-mails*. À signaler à la 97-1 (fichier d'epic) et à la 91-1c (Q9 : « Taux de TVA » ne devient
pas « Paramètres → TVA », qui désigne la carte des réglages TVA).

**Epic 77** : sans objet ici (aucune ligne de manuel) ; le chapitre *Paramètres* et la coordination avec l'Epic 77 sont à la 91-1c.

**91-1b** (même epic) : part de la 91-1a1 fusionnée, **sans attendre la 97-1** (décision de Guy du 2026-12-06).
**91-3** (sortie vers la v0.26.0) : sa fiche relira les lignes après la 91-1a1.

## Questions au Project Lead

**Tranchées par Guy le 2026-12-05 (sur la 91-1a)** : Q1 à Q7 approuvées selon la recommandation, avec deux précisions,
reprises ici pour ce qui revient à la 91-1a1.
- **Q1** : l'ordre des onglets pourra être réorganisé plus tard (« on réorganisera si jamais ») ; il ne se fige
  nulle part ailleurs qu'en un seul tableau de définition des onglets (D4).
- **Q2** : chaque onglet garde son adresse, **mais on ne doit pas avoir l'impression de changer de page** : navigation
  côté client de SvelteKit, jamais un rechargement complet ; en-tête de page (titre, description), barre d'onglets et
  menu latéral **restent en place** sans clignotement, rendus par un `+layout.svelte` commun à `/settings/**` ; seul le
  contenu sous la barre change ; la position de défilement de la barre ne saute pas ; le focus va au contenu de l'onglet
  ouvert ; aucun écran de chargement plein. Un test E2E vérifie que l'en-tête et la barre sont le **même** nœud du DOM
  avant et après le changement d'onglet (pas de remontage) — AC 8.

Réponses appliquées (rappel du texte de la 91-1a, réduit au périmètre) :

- **Q1 — Noms et ordre.** *Réponse du 2026-12-05, révisée par Guy le 2026-12-19 (M-4, H-1).* **Cinq onglets** :
  Organisation `/settings` (l'onglet par défaut, à la racine du domaine : NA9), Comptabilité `/settings/accounting`,
  Facturation `/settings/invoicing`, E-mails `/settings/email-templates`, Utilisateurs `/settings/users`. « E-mails »
  plutôt que « Modèles d'e-mail » (l'onglet porte aussi l'e-mail d'essai). **La TVA n'est pas un onglet** : elle ira au
  domaine « Exercice et TVA » du futur menu par domaine. La 97-1 n'ajoute que **Rappels** (six onglets, plafond de NA8 tenu).
  L'ancien « ordre cible des sept » (avec TVA) est caduc.
- **Q2 — Composant `NavTabs`** : une **navigation** (`<nav aria-label="…">`, liste de liens, `aria-current="page"`), non
  le motif `tablist`. Clavier : Tab de lien en lien, Entrée ; pas de flèches. Filtre par rôle. **#1248 se ferme avec la
  PR de la 91-1a1** ; la variante « panneaux d'une page, `?onglet=` » s'ouvrira en issue quand une fiche la demandera
  (I-01). **Le commentaire de #1248 qui la dit livrée par la 50-5 est faux** : à rectifier sur l'issue par
  l'orchestrateur.
- **Q3 — Qui voit quel onglet** : aucun droit ne change ; Organisation et Comptabilité, tous les rôles ; Facturation,
  E-mails et Utilisateurs, l'Administrateur seul (**exception assumée à NA8**, décision du 2026-12-19 : « un onglet qui
  servirait un autre rôle que les autres » ne se regroupe pas, mais **Utilisateurs reste l'onglet réservé à l'Administrateur** ;
  la lecture ouverte à tous que la 91-1b apporte (A3, TE10) lève ce critère pour Facturation et E-mails). **#1884** est corrigée ici : les cartes Utilisateurs, Taux de TVA, Codes TVA, TVA et
  Rappels ne se montrent plus qu'à qui peut ouvrir leur page (Q8). La 91-1b élargit la lecture (A3).
- **Q4 — La carte Clés API** reste, **en bas de l'onglet Organisation**, montrée au Comptable et à l'Administrateur ; la
  91-1b la retire en créant *Intégrations*.
- **Q5 — Chemins dans les textes** : la 91-1a1 réécrit **tout texte de ses propres écrans qui désigne un lieu devenu
  onglet** (ou disparu) au format « Paramètres → *onglet* », y compris les « Administration → Facturation /
  Utilisateurs / Modèles d'e-mail » encore valides mais que la 91-1b rendra faux. **Bornée par H-1 (2026-12-06)** : les
  textes hors de l'écran *Paramètres* sont à la **91-1c**, qui écrit aussi « Paramètres → Facturation » pour les comptes
  TVA (Q9), puis « Paramètres → TVA » à la 97-1. **Bornée encore le 2026-12-06 (décision de Guy, variante simple)** : la
  91-1a1 ne réécrit que les textes de ses propres fichiers de code (§ 12) ; aucun texte de `docs/` ni du manuel.
- **Q6 — Chapitre « Paramètres » du manuel.** Réponse du 2026-12-05 : un chapitre neuf (`chapitres/utilisateur/parametres.tex`),
  selon le guide de rédaction de l'Epic 77. **Décision de Guy du 2026-12-06** : ce chapitre (neuf ou réécrit), sa ligne de
  `docs/manual/chapitres.txt` (garde G29), la note de tête de `user-manual.tex`, U5 (`gestion-de-votre-compte.tex:4-8`)
  et toutes les autres lignes du manuel sont écrits par la **91-1c**, après la 91-1b, qui décrit l'état final en une
  fois. **La 91-1a1 n'écrit aucune ligne du manuel.**
- **Q7 — Le groupe du menu** : la 91-1a1 touche `+layout.svelte` en deux points — `nav-users` mène à `/settings/users`,
  et une adresse d'onglet (liste exportée par D4) se rattache à `nav-settings` (`/settings/accounting`, la seule qu'aucune
  entrée de menu n'égale, avec les adresses d'onglet à venir).

**Questions neuves, nées du découpage** (recommandation écrite ; la fiche est rédigée avec elle) :

- **Q8 — Où vont les cartes Taux de TVA et Rappels débiteurs pendant l'intervalle ?** Elles sont le seul chemin vers
  `/settings/vat-rates` et `/settings/dunning` (point 1), et la décision du 2026-12-06 les veut « accessibles comme
  aujourd'hui, hors de la barre d'onglets ». **Recommandation** : deux cartes **en bas de l'onglet Facturation** (qui est
  réservé à l'Administrateur, comme les deux pages), mêmes `data-testid` (`settings-vat-rates-manage-link`,
  `settings-dunning-manage-link`), mêmes adresses ; le texte de la carte des rappels perd sa promesse fausse (point 3).
  *Motif* : l'onglet Facturation porte déjà les comptes TVA, et les rappels portent sur les factures. **Variante** : en
  bas de l'onglet Organisation, avec la carte Clés API, filtrées à l'Administrateur. La 97-1 retire les deux cartes.
  **Décision de Guy (2026-12-06) : « ok pour l'instant ».** Les deux cartes restent en bas de l'onglet Facturation, réservées à l'Administrateur, avec leurs `data-testid` et leurs adresses. **Reprise du 2026-12-19** : la TVA a ajouté deux cartes (Codes TVA, TVA : réglages par année) ; elles suivent la même règle, soit **quatre cartes** en bas de Facturation (Taux de TVA, Codes TVA, TVA, Rappels débiteurs), chacune sous son `{#if isAdmin}`. **La 97-1 ne retire que la carte des rappels** ; les trois cartes de la TVA restent jusqu'au domaine « Exercice et TVA » du menu futur.
- **Q9 — Les textes des taux de TVA et des rappels pendant l'intervalle.** **Décision de Guy (2026-12-06) : « ok ».** Les lignes « Paramètres → Taux de TVA » et « Paramètres → Rappels débiteurs » ne changent **pas** à la 91-1a1 (la carte du même titre reste dans *Paramètres* ; G3-bis garde `vat-rates-title` et `dunning-title` dans sa liste) ; la **91-1c** les réécrit en « Paramètres → Facturation, carte *Taux de TVA* » (M-1), dans la release de la 91-1b, et la **97-1** réécrit « Rappels débiteurs » en « Paramètres → Rappels » (**plus de « Paramètres → TVA » pour les taux** : cette formule désigne la carte des réglages TVA, décision du 2026-12-19). Les chemins « Administration → Facturation » qui désignent les comptes TVA suivent la même voie (91-1c). Le chapitre *Paramètres* du manuel, écrit par la 91-1c, dit où sont ces cartes.
- **Q10 — #1252 et la règle « une issue, une release ».** **Décision de Guy (2026-12-06) : « si livré en deux releases, alors deux epics ».** La 97-1 sort de l'Epic 91 vers l'**Epic 97** et devient la **97-1**, qui porte l'issue neuve **#1937** (« Paramètres : onglets TVA et Rappels (suite de #1252) »). **#1252 est livrée entière par la 91-1a1** et se ferme avec elle : la PR porte le mot-clé de fermeture dans son titre ou son corps, jamais dans un commit. Aucune autre story ne porte #1252. Pour la page Utilisateurs : le `<h2>` et le `<title>` de l'onglet prennent la clé existante `settings-users-title` (« Utilisateurs », G3-bis) ; le reste de la page (environ cinquante chaînes en dur) reste à la story #1777 (sortie de la 94-3).

## Réponses de Guy à la validation P1 (2026-12-06)

Les quatre points que la passe P1 laissait à Guy sont tranchés ; rien n'est plus à attendre de lui dans cette fiche. Rapport : `kesh-gate-logs/e91/91-1a1-validation-P1.md`.

- **H-1 (HIGH) — périmètre de Q5 : option « découper ».** Les textes hors de l'écran *Paramètres* qui citent « Administration → Facturation / Utilisateurs / Modèles » (messages de `kesh-api`, `kesh-db`, `kesh-qrbill`, `kesh-seed` et leurs tests Rust, replis Svelte des autres domaines, `docs/api-external.md`) passent à la story **91-1c-textes-qui-nomment-un-lieu** (`backlog`), dans la même release que la 91-1b, qui retire ces entrées du menu. La 91-1a1 **se borne** aux catalogues et replis de ses propres écrans, et au manuel : AC 10, § 11 *Catalogues* et § *Modules* sont bornés en conséquence. (Le manuel passe ensuite à la 91-1c : décision de Guy du 2026-12-06, § 11 et § 12.) La règle de splitting n'est plus franchie.
- **M-1 (MEDIUM) — « Paramètres → Taux de TVA » et « Rappels débiteurs » pendant l'intervalle : « ok ».** La **91-1c** les réécrit en « Paramètres → Facturation » pour l'intervalle ; la **97-1** les réécrit ensuite en « Paramètres → TVA » et « Paramètres → Rappels ». La 91-1a1 n'y touche pas.
- **Q9 : « ok »**, même réponse que M-1 (voir Q9).
- **Q10 : « si livré en deux releases, alors deux epics »** (voir Q10).

## Décisions de Guy du 2026-12-19 (en séance, après la revalidation P1)

**Elles font foi sur tout texte antérieur de la fiche** (dont les « Réponses de Guy » du 2026-12-06 ci-dessus, pour ce qu'elles
disent des redirections, de la TVA et du manuel). Rapport : `kesh-gate-logs/e91/91-1a1-revalidation-p1.md`.

- **H-1 — Aucune redirection ; Organisation à `/settings` même.** NA9 (`charte-interface.md:159`) l'emporte sur TE10
  (`:50`, qui donnait `/settings/organization…` en exemple) pour l'onglet par défaut : **Organisation est servie à
  `/settings`**, comme l'onglet par défaut de la charte (`/<domaine>/<sujet>`) ; les favoris et les liens du manuel vers
  `/settings` restent bons. Les quatre autres onglets sont des segments : `/settings/accounting`, `/settings/invoicing`,
  `/settings/email-templates`, `/settings/users`. **`/users` est retiré sans redirection** : l'entrée de menu `nav-users` change
  d'adresse dans la même story (AC 9), les liens du manuel se corrigent à la 91-1c dans la même release. **La fiche ne prévoit
  plus aucune redirection** (règle de Guy du 2026-12-10, `CLAUDE.md` § *Versions de l'API* et NA9). Conséquences, écrites
  aux sections concernées : D1, D2 (réécrite), D3 (Organisation, onglet de la racine, n'est courant que par égalité stricte),
  D4 (liste des adresses), AC 1, AC 2 (remplacé), AC 9, T1, T5 (retirée), T6, T8, T10, mutations des Dev Notes, *Notes de version*.
- **M-4 — Cinq onglets, TVA hors des onglets.** Organisation, Comptabilité, Facturation, E-mails, Utilisateurs. **La TVA n'est
  pas un onglet** : elle ira au domaine « Exercice et TVA » du futur menu par domaine (NA1) ; le plan à sept onglets (Q1, D4) est
  caduc, la 97-1 n'ajoute que Rappels (six onglets). **Utilisateurs est l'onglet réservé à l'Administrateur, en exception
  assumée** au critère de rôle de NA8 (Facturation et E-mails le perdent avec la lecture ouverte à tous de la 91-1b, A3 /
  TE10). Le plafond de six onglets de NA8 est tenu.
- **M-3 — Dérogation écrite : le manuel est à la 91-1c.** § 14 de la charte demande qu'un écran qui change de forme change ses
  captures et ses mots au manuel dans la même story. **Dérogation décidée par Guy le 2026-12-06 et confirmée le 2026-12-19** :
  le manuel entier, chapitre *Paramètres* compris, est écrit par la **91-1c**, après la 91-1b, **dans la même release** (la 91-1a1,
  la 91-1b et la 91-1c partent ensemble). *Motif* : la 91-1b change encore une partie des règles visibles (A3), un chapitre
  écrit ici serait faux dès la 91-1b ; la 91-1a1 remet ses règles à la 91-1c (T10).

## Écarts laissés (charte-interface.md § 14)

La 91-1a1 touche les écrans `/settings`, `/settings/invoicing`, `/settings/email-templates`, `/users` (devenu `/settings/users`) et
`/settings/fiscal-years` (le verrou) : elle les met sur la charte **pour ce qui est de son objet** (onglets, adresses, rôles
des cartes, `PageHeader`) et **déclare les écarts qu'elle laisse**, chacun avec l'issue qui le tient
(`charte-interface-ecarts.md:182-191`) :

**Variante simple (arbitrage de l'orchestrateur du 2026-12-19, M-3 de la P2).** Les écarts de `/users` (`charte-interface-ecarts.md`, l. 211-217 : refus en toast, « Nouvel utilisateur » en fenêtre de cinq champs, textes non traduits #1777, pastilles et pagination faites main, échec de chargement) et de `/settings/fiscal-years` (l. 195-198 : « Clôturer » en rouge brut, pastille faite main, fenêtres qui débordent #1963, dates natives #1897) **restent tels quels au registre** ; la story ne les traite pas et n'en crée aucun. Elle n'ajoute ci-dessous que ce qu'elle crée ou rend visible :

| Écart | Règle | Où | Issue |
|---|---|---|---|
| un rôle qui peut lire voit les valeurs en lecture seule, avec la phrase qui dit qui peut les changer : Facturation et E-mails gardent « Accès réservé aux administrateurs » (le GET de Facturation est ouvert à tous, `lib.rs:1686`) | TE10, NA4 | Facturation, E-mails | **#1885** (91-1b, A3) |
| un « Enregistrer » par section : Facturation garde **un formulaire et un bouton** (AC 6, voulu pour la sûreté du `PUT`) | TE10 | Facturation | déclaré ici, sans issue (choix de sûreté) |
| « Enregistrer » puis « Annuler » à gauche (cinq blocs d'Organisation) ; « Déverrouiller » en rouge plein | BO1, BO4 | Organisation, verrou | issue à ouvrir par l'orchestrateur à la clôture de la story (aucune à ce jour) |
| le champ du déverrouillage s'intitule « Verrouiller jusqu'au » | VO1 | verrou (*Exercices*) | issue à ouvrir par l'orchestrateur à la clôture de la story (aucune à ce jour) |
| les deux champs de date du verrou restent natifs (`DateInput` n'a pas de `max` ; le `max` du verrou n'est qu'un confort, le serveur fait autorité, et le natif préserve le correctif #1129 : § 9) | FO6 | verrou (*Exercices*) | **#1897** (story de déploiement de `DateInput`) |
| refus de format des numéros en toast qui s'efface ; refus en toast et restauration en rouge brut | FO4, BO4 | Facturation, E-mails | **#1893** |
| pastille Défaut / Personnalisé faite main | CO3 | E-mails | issue à ouvrir (aucune à ce jour) ; **#1885** tient la lecture |
| un onglet sert un autre rôle que les autres (Utilisateurs : Administrateur seul) | NA8 | barre d'onglets | décision de Guy du 2026-12-19 (M-4), sans issue |
| le verrou de période est offert à la Consultation, dont le serveur refuse la pose (`lib.rs:836`, `comptable_routes`) : « un rôle ne voit pas ce qu'il ne peut pas faire » (décision de Guy du 2026-12-15, charte § 15) | NA4 | verrou (*Exercices*) | **issue à ouvrir par l'orchestrateur à la clôture de la story** (aucune à ce jour) ; la fiche garde le formulaire visible à tous (T10, *option rejetée* : code neuf) et le remet au manuel |
| manuel et captures hors de la story | § 14 « Manuel » | 91-1c | dérogation du 2026-12-06, confirmée le 2026-12-19 (M-3) |

Les écarts « Enregistrer / Annuler », « rouge plein » et « Verrouiller jusqu'au » portent sur du code **déplacé** (Organisation,
verrou) et non modifié : ils sortent du périmètre (cosmétique, `CLAUDE.md` § *Priorités des défauts* : un LOW hors périmètre
va en issue). *EP1* (`PageHeader`) est tenu par le layout (D5) ; `NavTabs` suit § 14 (démonstration et garde, D3).

## Décisions de la fiche

- **D1 — Un layout commun à `/settings/**`, sans déménager les pages qui gardent leur adresse.** *Recommandation de la
  fiche, qui remplace le groupe `(onglets)` de la 91-1a pour supprimer les recoupements de renommage (§ Recoupements).*
  `routes/(app)/settings/+layout.svelte` rend l'en-tête « Paramètres » (`PageHeader`, D5) et `NavTabs` **seulement quand
  l'adresse est celle d'un onglet** (liste de D4 ; `/settings` par égalité stricte, D3), sinon le seul contenu de la page :
  les pages de travail (`fiscal-years/`, `opening-balances/`, `projects/`, `exchange-rates/`, `api-keys/`, `vat-rates/`,
  `vat-codes/`, `vat/`, `dunning/`) s'affichent comme aujourd'hui. **`settings/+page.svelte` devient l'onglet Organisation**
  (réécrite, même chemin : décision du 2026-12-19, il n'y a pas de dossier `organization/`) ; `invoicing/` et
  `email-templates/` **restent où ils sont** ; `accounting/` est neuf ; `users/` vient de `routes/(app)/users/`
  (déménagement pur, un commit à lui, **sans redirection**). Le layout reste
  monté d'un onglet à l'autre (exigence de Q2). **Variante** : le groupe `routes/(app)/settings/(onglets)/` de la 91-1a,
  avec `git mv` de `invoicing/` et `email-templates/` — à retenir seulement si la validation juge le layout conditionnel
  moins sûr.
- **D2 — Aucune redirection (décision de Guy du 2026-12-19, H-1).** Organisation est servie à `/settings` même (NA9 :
  l'onglet par défaut est à la racine du domaine) : l'adresse n'a pas à changer, favoris et liens du manuel restent bons. `/users`
  est **retirée sans redirection** (règle du 2026-12-10, `CLAUDE.md` § *Versions de l'API*) : le dossier `routes/(app)/users/`
  déménage à `settings/users/`, l'entrée de menu `nav-users` change d'adresse dans la même story (AC 9), les liens du manuel vers
  `/users` sont corrigés par la 91-1c dans la même release. **Aucun `+page.ts` de redirection n'est écrit**, aucun test de
  redirection (T1, T5 retirés). Une personne qui ouvrirait un ancien favori `/users` tombe sur la page d'erreur 404 de
  l'application : écrit, non codé (règle de Guy). *Écartée* : toute redirection, côté serveur ou côté client.
- **D3 — Le composant `NavTabs`**, dans `components/ui/nav-tabs/` (`nav-tabs.svelte`, `index.ts`), sans texte propre :
  - propriétés : `label` (nom accessible), `tabs: { href: string; label: string; visible?: boolean; exact?: boolean }[]`,
    `orientation: 'vertical' | 'horizontal'` (défaut `vertical`), `idPrefix` pour les `data-testid`
    (`<idPrefix>-tab-<segment>` ; le segment de l'onglet de la racine `/settings` est `organization`, écrit en dur dans la liste de D4) ;
  - l'onglet courant : celui dont `href` est **le plus long préfixe** de `page.url.pathname` (`$app/state`) **à la frontière d'un segment** (égalité, ou suivi de `/` : `/settings/users-x` n'est pas *Utilisateurs*), dérivé,
    jamais lu une seule fois au montage ; `aria-current="page"` sur lui seul. **Un onglet `exact: true` (Organisation, `href: '/settings'`, la racine du domaine) n'est courant que par égalité stricte** : sans cela, toute adresse de `/settings/**` aurait Organisation pour plus long préfixe (décision du 2026-12-19, H-1) ;
  - un onglet `visible: false` ne se rend pas ; aucun onglet visible : rien ne se rend ;
  - **étroit** (moins que `md`) : la liste passe au-dessus du contenu, en une ligne qui défile horizontalement. ⚠️ La coque de l'application ne descend pas sous 1280 px (`+layout.svelte:322`, `min-w-[1280px]`) : ce repli ne s'observe **pas** dans l'application, seulement sur le composant isolé (test de la classe appliquée sous `md`) ; aucune capture à 375 px (M-8, angle mort assumé) ;
  - jetons du thème seulement (contrôle `components/ui/jetons-non-definis.test.ts`) ;
  - **charte, § 14 (composant neuf)** : `NavTabs` a sa **démonstration sur `/design-system`** (`routes/design-system/+page.svelte` : barre verticale, horizontale, onglet courant, onglet masqué, onglet `exact`) — **sans propriété d'essai ajoutée à `NavTabs`** (code neuf) : l'onglet courant se dérivant de `page.url.pathname`, la démonstration emploie des liens vers `/design-system` et ses ancres, ou deux instances aux `href` de la page, de sorte que l'onglet courant (égal à l'adresse) et un onglet `exact` (égalité stricte, sans sous-chemin) se distinguent des autres sans rien forcer et sa **garde d'inventaire close** dans `components/ui/` (patron de `notice-inventory.test.ts` : liste des pages qui rendent un `NavTabs`, et rougit sur une page qui écrit un `tablist` ou un `<nav>` d'onglets à la main hors d'une table de dérogations nommées — `reports`, `email-templates` (onglets de langue, l. 312) et `invoices/due-dates` y sont inscrites, leur migration étant #1532) ; **pilote** : l'onglet *Paramètres* lui-même ;
  - **mécanisme de Q2 (M-6)** : sans lui, SvelteKit rend le focus au document et remonte la page à chaque lien. Les liens de la barre portent `data-sveltekit-noscroll` ; le layout pose un `afterNavigate` **borné aux pages-onglets** (l'adresse d'arrivée est celle d'un onglet de D4 : sur les autres pages de `/settings/**` il ne fait rien, pour ne pas reprendre un `[autofocus]` ni déplacer le focus « comme aujourd'hui ») qui donne le focus au conteneur du contenu (`tabindex="-1"`) par **`focus({ preventScroll: true })`** (précaution : un conteneur haut, hors de l'écran, ferait défiler la page ; **aucune mutation ne lui est prêtée**, le conteneur étant court et déjà visible au moment du focus, M-1 de la P2') ; il ne se pose pas quand la page d'arrivée porte un `[autofocus]`, et **seulement pour `navigation.type` `link`, `goto` ou `popstate`, jamais `enter`** (premier chargement, lien profond, rechargement : le focus reste où le navigateur le met ; test E2E « lien profond : focus inchangé ») ; aucun écran de chargement plein (les pages gardent leur chargement local). Le layout n'est jamais remonté d'un onglet à l'autre.
    **Angle mort assumé (M-1 de la P2')** : `data-sveltekit-noscroll` garde la position **lue après le rendu de l'onglet d'arrivée** (`client.js:1854`, `scroll_state()`), qui commence par « Chargement… » ; depuis une page défilée plus bas, le navigateur borne donc la position à la hauteur de l'onglet en chargement, et rien ne la rend ensuite. Sans effet sur les données : écrit, non codé.
- **D4 — Les onglets se définissent une fois.** Un module (`routes/(app)/settings/onglets.ts`) exporte la liste
  (adresse, clé i18n, rôles qui voient) ; le layout la rend, Q7 la lit pour le menu, et D1 pour décider d'afficher la
  barre. **La 97-1 y ajoute une ligne, Rappels** (la TVA n'est pas un onglet : décision du 2026-12-19). Les adresses : Organisation `/settings` (`exact`), Comptabilité `/settings/accounting`, Facturation `/settings/invoicing`, E-mails `/settings/email-templates`, Utilisateurs `/settings/users`. Aucune autre liste des onglets n'est écrite à la main. Le tableau reprend la forme `{ i18nKey, fallback }` du menu ; son appel `i18nMsg(tab.i18nKey, …)` est dynamique, donc compté en `sitesNonResolus`. **Les cinq clés (L-4 de la P2')** :

  | Onglet | Clé | |
  |---|---|---|
  | Organisation | `settings-org-title` | reprise |
  | Comptabilité | `settings-accounting-title` | reprise |
  | Facturation | `settings-tab-invoicing` | neuve : Facturation / Fakturierung / Fatturazione / Invoicing (valeurs de `nav-invoicing`) |
  | E-mails | `settings-tab-email-templates` | neuve : E-mails / E-Mails / E-mail / E-mails |
  | Utilisateurs | `settings-users-title` | reprise |

  Elles s'inscrivent à `FAMILLES_RESOLUES` de `i18n-keys.test.ts` (l. 2210, patron `nav-`) en une entrée :
  `'settings-': ['org-title', 'accounting-title', 'tab-invoicing', 'tab-email-templates', 'users-title']`. Les clés neuves
  ne prennent pas le préfixe `settings-invoicing-`, à couverture close (l. 2340).
- **D5 — Titres (charte EP1, AC8).** Le layout rend **`PageHeader`** (`components/ui/page-header/`) avec le titre « Paramètres »
  — **jamais un `<h1>` écrit à la main** : `gabarit-inventory.test.ts:36-92` (`H1_A_LA_MAIN`) est une table qui ne fait que se
  raccourcir (§ 9) ; chaque onglet ouvre par un `<h2>` à son nom, et ses
  sections descendent d'un niveau, `data-testid` inchangés. `<title>` : « *Onglet* - Paramètres - Kesh » (séparateur « - », comme `settings/+page.svelte`, `<svelte:head>`), **posé par chaque `+page.svelte` d'onglet** (`<svelte:head>`) et non par le layout : `titres-d-onglet.test.ts:12-18, 45-65` exige un `<title>` dans chaque `+page.svelte` de `(app)`. Le titre
  « Paramètres — Facturation » (`settings-invoicing-title`) disparaît de l'écran ; « Utilisateurs », écrit en dur dans
  `users/+page.svelte`, passe par la clé existante `settings-users-title` ; le reste de la page est à #1777 (Q10).
- **D6 — Contenu de chaque onglet.**

  | Onglet | Vient de | Contenu |
  |---|---|---|
  | Organisation (`/settings`) | `/settings` P1, P4 | **les cinq blocs** de la société (l'IDE compris), leurs conflits et leur garde ; la carte Clés API, Comptable et Admin (Q4) |
  | Comptabilité | `/settings` P2, P9 | langue comptable ; `CurrencySettingsSection` ; la carte Cours de change si multi-devises (lien gardé) |
  | Facturation | `/settings/invoicing` **entière, comptes TVA compris** ; `/settings` P10, P14, P15, P13 (Q8) | les sept sections, un formulaire, un bouton, **corps du `PUT` inchangé** ; en bas, **les quatre cartes** Taux de TVA, Codes TVA, TVA (réglages par année) et Rappels débiteurs (Q8), texte des rappels corrigé ; **les quatre cartes sont hors de la chaîne `{#if !isAdmin} / loading / loadError / settings`** de la page (`invoicing/+page.svelte:504-…`), **chacune sous son propre `{#if isAdmin}`** (ou un seul `{#if isAdmin}` qui les enveloppe) : visibles à l'Administrateur même quand le chargement des réglages échoue, absentes pour tout autre rôle (M-3 de la P3, M-1 de la revalidation ; `data-testid` : `settings-vat-rates-manage-link`, `settings-vat-codes-manage-link`, `settings-vat-settings-manage-link`, `settings-dunning-manage-link`) |
  | E-mails | `/settings/email-templates` ; `/settings` P12 | les modèles (facture et rappels par niveau, onglets de langue inchangés) ; `EmailTestSection` (Admin) |
  | Utilisateurs | `/users` ; `/settings` P6 | la liste et les formulaires des utilisateurs ; `SessionIdleSection` : **délai d'inactivité, interrupteur « rester connecté » et sa durée** (Story 2067a ; couper l'interrupteur ferme toutes les sessions « rester connecté » vivantes) |

  **Disparaissent** : P3 (Comptes bancaires, doublon), P8 (Exercices, doublon), les cartes P5 et P11 (devenues
  onglets). **Se déplacent** : P10, P14, P15 et P13 (Q8). **Déménage hors de Paramètres** : P7, le verrou de période, en tête de la
  page *Exercices comptables* (`/settings/fiscal-years`, I-08), **à l'identique** (mêmes rôles, mêmes bornes, mêmes
  refus).

  **Quand chaque section s'affiche — inventaire clos (M-2 de la P2')** : les quinze sections P1 à P15 du point 1. Règle :
  une section déplacée ne dépend que de **ses propres lectures**, comme aujourd'hui, jamais de celle de la page qui la
  reçoit ; « société lue » veut dire que `fetchCompanyCurrent` a réussi sur cette page.

  | Section | Aujourd'hui | Après la story |
  |---|---|---|
  | P1 Organisation | société lue | Organisation : même chaîne, « Chargement… », puis les blocs, ou l'avis `settings-company-load-error` avec « Réessayer » (`settings-company-retry`) si la lecture échoue (Story 105-5 ; `settings-no-company` n'existe plus) |
  | P4 Clés API | société lue | Organisation, même chaîne ; Comptable et Administrateur (Q4) |
  | P2 Comptabilité, `CurrencySettingsSection` | société lue | Comptabilité : même chaîne et même message d'échec que P1 |
  | P9 Cours de change | société lue et multi-devises | Comptabilité : inchangé |
  | P6 `SessionIdleSection` | société lue et Administrateur ; lit son réglage elle-même et dit son échec | Utilisateurs : `{#if isAdmin}` seul, **hors** de la chaîne `{#if loading && users.length === 0}` de la page ; ne dépend ni de la société, ni de la liste |
  | P7 verrou | société lue | *Exercices* : société lue, tous les rôles, **hors** du `{#if loading}` de la liste, que chaque relecture rejoue : la section y serait démontée et la saisie perdue. Société non lue ou lecture en échec : **section absente**, si bien que « Aucun verrou » (`settings-books-lock-none`) n'est **jamais** dit d'une société qu'on n'a pas lue |
  | P12 `EmailTestSection` | société lue et Administrateur | E-mails : `{#if isAdmin && société lue}`, **hors** de la chaîne des modèles : un échec de `listEmailTemplates` ne la retire pas. La société est requise parce que la section lit ses valeurs de départ **une seule fois** : montée plus tôt, elle resterait vide |
  | P10 Taux de TVA, P14 Codes TVA, P15 TVA, P13 Rappels | P10, P15, P13 : société lue (tous les rôles) ; P14 : société lue et Administrateur | Facturation : `{#if isAdmin}` seul pour **chacune des quatre**, hors de la chaîne des réglages (M-3 de la P3, M-1 de la revalidation) |
  | P3, P5, P8, P11 | société lue | supprimées |

  Les contenus qui ne changent pas de page (réglages de Facturation, modèles, liste des utilisateurs, liste des exercices)
  gardent leur propre chaîne. **Angle mort assumé** : quand la lecture de la société échoue, le verrou et l'e-mail d'essai
  sont absents sans message propre ; recharger la page les rend.
- **D7 — Une machinerie de la société, partagée.** Organisation, Comptabilité et le verrou (sur *Exercices*) lisent et
  adoptent la société par la même logique (`fetchCompanyCurrent`, `adoptCompany` par version puis séquence,
  `companyIdentity.set`) : elle sort de `settings/+page.svelte` dans un module de `features/settings/` (par exemple
  `company-state.svelte.ts`). **Portée (M-4) : une instance par page montée, relecture de la société à chaque montage, aucun état de module** (un singleton garderait une version périmée d'un onglet à l'autre et enchaînerait des `409` ; *option rejetée*). `syncOpenBlocks`, `dataSeq` et les **cinq** blocs d'édition en ligne (l'IDE compris) restent dans l'onglet Organisation ; `requestSeq` ordonne les réponses d'une même page. **Après la 110-7** (`epic/110-corrections-0271`, § *Recoupements*) : `adoptCompany(company, seq)` n'a plus de troisième paramètre ; `adoptBankAccounts`, `bankSeq` et leurs tests sortent avec la section Comptes bancaires. **E-mails dépend aussi de la société** : `EmailTestSection` reçoit `data.company.email` et `data.company.instanceLanguage`, l'onglet relit donc la société au montage ; il en va de même de *Exercices comptables* pour le verrou (AC 7). Le verrou devient `features/settings/BooksLockSection.svelte` (ses clés
  `settings-books-lock-*` restent à `settings`) avec sa garde de sortie propre (`booksLockDirty`) ; **il emporte `maxLockDate` en `$state` relu à l'entrée de chaque champ de date (`refreshMaxLockDate`, #1129, 110-7)** et ses deux champs de date **natifs** (la borne `max` l'exige ; le fichier est inscrit à `dates-inventory.test.ts`, § 9).
- **D8 — Chaque onglet garde sa saisie, comme aujourd'hui.** Chaque onglet pose `guardUnsavedChanges` sur ce qu'il garde déjà (Organisation : les cinq blocs ; Facturation : son formulaire ; Comptabilité : `CurrencySettingsSection` ; Utilisateurs : `SessionIdleSection` (délai d'inactivité et « rester connecté »), dont la garde est propre ; les saisies de la liste des utilisateurs vivent dans des dialogues modaux, sans garde d'onglet). **E-mails (modèles et e-mail d'essai) n'en a pas** (M-2, vérifié : `grep -nF guardUnsavedChanges` vide sur `email-templates/+page.svelte` et `users/+page.svelte`) : la page des modèles garde ses brouillons par type, niveau et langue (`email-templates.spec.ts:152`), changer d'onglet les perd sans dialogue — écrit au manuel par la 91-1c, non codé. *Option rejetée* : ajouter une garde à E-mails (code neuf et règle visible neuve, hors périmètre). Quitter un onglet sale, par un autre onglet, le menu ou *Retour*, ouvre le
  dialogue existant.

## Critères d'acceptation

1. **Cinq onglets, cinq adresses.** `/settings` (Organisation), `/settings/accounting`, `/settings/invoicing`,
   `/settings/email-templates` et `/settings/users` s'ouvrent chacun sur son onglet, sous le titre « Paramètres » (`PageHeader`) et la
   liste des onglets, dans l'ordre de Q1 ; l'onglet de la page porte `aria-current="page"` (Organisation seulement à `/settings`
   exactement) ; recharger la page ou suivre un lien profond mène au même onglet. Le titre du navigateur nomme l'onglet ouvert (D5).
   `/settings/vat-rates`, `/settings/vat-codes`, `/settings/vat`, `/settings/dunning`, `/settings/fiscal-years` et les autres
   pages de travail s'ouvrent **sans** barre d'onglets, comme aujourd'hui.
2. **Aucune redirection** (décision de Guy du 2026-12-19, H-1). `/settings` sert Organisation directement ; `/users` n'existe
   plus (ni page, ni redirection : la page d'erreur de l'application, test de non-régression « `/users` n'est plus une route »
   en E2E) ; `/settings/users` sert la liste des utilisateurs. Aucun `+page.ts` de redirection n'est ajouté.
3. **Composant `NavTabs`** (Q2) : navigation nommée (`<nav aria-label>`), liens atteignables au clavier dans l'ordre,
   onglet courant marqué `aria-current="page"` par le plus long préfixe à la frontière d'un segment, onglets filtrés par rôle, rien de rendu sans
   onglet visible, présentation verticale et repli horizontal défilant à faible largeur (prouvé sur le composant isolé, non dans l'application : M-8) ; aucun texte propre ; jetons du
   thème seulement. Aucune violation axe sur chaque onglet (base au code : `account-links-k9.spec.ts:214` scanne déjà Organisation et Comptabilité, `<dl>` d'Organisation écarté par son sélecteur `dl.grid-cols-2`, violation ancienne de `definition-list` ; `account-links.spec.ts:1122` scanne Facturation ; `users.spec.ts:133` scanne Utilisateurs, violations critiques seules, sans `color-contrast` ; `email-templates.spec.ts:200, 234` ne scanne que des parties d'E-mails). L'exception `dl.grid-cols-2` est reprise pour le seul onglet Organisation ; toute autre violation **ancienne** relevée au T0 n'est pas un défaut de la story, elle s'écrit en issue.
4. **Visibilité par rôle** (Q3) : Organisation et Comptabilité pour tous les rôles ; Facturation, E-mails et Utilisateurs
   pour l'Administrateur seul ; un Comptable ou une Consultation qui tape l'adresse d'un onglet qu'il ne voit pas a le
   comportement d'aujourd'hui de cette page (accueil, ou « Accès réservé aux administrateurs »). **Aucune carte ni aucun
   onglet ne mène un rôle à une page qui le renvoie à l'accueil (#1884)** : les **quatre** cartes Taux de TVA, Codes TVA, TVA
   (réglages par année, `/settings/vat`, garde `vat/+page.ts:10-11`) et Rappels débiteurs
   ne se montrent qu'à l'Administrateur. **Elles sont hors de la chaîne `{#if}` de la page** (D6), chacune sous son `{#if isAdmin}` : elles restent visibles à l'Administrateur quand `loadError` s'affiche (elles sont aujourd'hui le seul chemin vers `/settings/vat-rates`, `/settings/vat-codes`, `/settings/vat` et `/settings/dunning`), et un Comptable qui tape l'adresse lit « Accès réservé aux administrateurs » sans carte. **Inventaire des liens morts de `/settings` (clos)** : les cartes P5 (Utilisateurs), P10, P14, P15, P13 et P4 (Clés API : Consultation) ; chacune a son test par rôle (T1).
5. **Contenu** conforme à D6, **conditions d'affichage comprises** (tableau clos des sections ; M-2 de la P2') : l'e-mail d'essai reste quand la lecture des modèles échoue, le délai d'inactivité quand la liste des utilisateurs n'est pas lue ; **aucun réglage perdu** : chaque champ, bouton, avis et refus de l'ancienne page et des
   sous-pages se retrouve dans un onglet (ou sur *Exercices* pour le verrou), avec le même comportement et les mêmes
   `data-testid` ; les cartes P3, P5, P8 et P11 n'existent plus ; la carte Clés API est en bas d'Organisation (Q4) ; les
   quatre cartes Taux de TVA, Codes TVA, TVA et Rappels débiteurs sont en bas de l'onglet Facturation (Q8), et le texte de la dernière ne promet plus de textes
   d'e-mail ; la section Session de l'onglet Utilisateurs porte le délai d'inactivité **et** l'interrupteur « rester connecté » avec sa durée.
6. **Les comptes TVA restent intacts.** L'onglet Facturation envoie à `PUT /api/v1/company/invoice-settings` **le même
   corps qu'avant la story** (mêmes champs, trois comptes TVA compris, et la version ; **`groupSettlementMaxDifference` et `differenceRoundingThreshold` (Story 101-9a) ne sont envoyés que s'ils sont modifiés**, `invoicing/+page.svelte:435-445` : le test compare au corps de référence relevé avant la story, **les deux clés conditionnelles comprises**) ; un test lit le corps envoyé
   (simulation de `updateInvoiceSettings`) et rougit si l'un des trois comptes TVA en est retiré (mutation). Un
   `409 OPTIMISTIC_LOCK_CONFLICT` relit et recharge, comme aujourd'hui.
7. **Le verrou de période** s'affiche en tête de *Exercices comptables*, avec les mêmes rôles, bornes (`maxLockDate`,
   veille du jour de Zurich), refus, motif obligatoire et garde de sortie qu'aujourd'hui ; il n'est plus dans
   *Paramètres*. Il ne s'affiche qu'une fois la société lue, et « Aucun verrou » ne paraît **jamais** avant cette lecture ni
   après son échec ; il reste affiché, saisie comprise, pendant que la liste des exercices se relit (D6, M-2 de la P2').
8. **Pas d'impression de changer de page, et saisie gardée** (Q2) : passer d'un onglet à l'autre se fait sans
   rechargement complet ; l'en-tête et la barre sont le **même** nœud du DOM avant et après (test E2E) ; le focus va au
   contenu de l'onglet ouvert ; **un chargement direct ou un rechargement ne déplace pas le focus** (`enter` exclu, D3) ; aucun écran de chargement plein. Dans chaque onglet qui a **déjà** une garde de saisie (Organisation, Comptabilité, Facturation, Utilisateurs pour le délai d'inactivité ; sur *Exercices comptables*, le verrou), changer d'onglet,
   suivre le menu ou *Retour* avec une modification non enregistrée ouvre le dialogue existant ; *Quitter sans
   enregistrer* mène à l'onglet demandé. **E-mails** n'a aucune garde aujourd'hui (`guardUnsavedChanges` absent de la page des modèles) : changer d'onglet y abandonne un brouillon non enregistré, ce que le manuel dira (91-1c, d'après la remise de T10) ; aucune garde n'est ajoutée (angle mort assumé).
9. **Liens internes** : l'ensemble clos du point 8 est résolu ; `nav-users` mène à `/settings/users`, et son identifiant de test dérivé (`navTestid`, `+layout.svelte:314-317`) devient `nav-link-settings-users` : les trois sites de spec sont adaptés (`users.spec.ts:46`, `sidebar-navigation.spec.ts:112` et l'inventaire `ADMINISTRATION` l. 527) ; sur chacune des
   cinq adresses, le groupe Administration du menu s'ouvre à l'arrivée (Q7). **Test nommé** (`settings-tabs.spec.ts`, « le groupe Administration s'ouvre sur chacune des cinq adresses ») : pour chaque adresse, `partirDeZero(page, adresse)` puis `nav-group-administration-toggle` en `aria-expanded="true"` (patron de `sidebar-navigation.spec.ts:84, 224`) ; **mutation qui le fait rougir** : la liste de D4 retirée de `findGroupKeyForPath` (`/settings/accounting`, qu'aucune entrée de menu n'égale, ne l'ouvre plus). **Sites E2E de `/users` aussi adaptés (L-1 de la P3)** : `users.spec.ts:28-29` (`loginAndGoToUsers` : `goto('/users')` et `toHaveURL('/users')` vont directement à `/settings/users`) et `sidebar-navigation.spec.ts:224, 233, 826` (`partirDeZero(page, '/users')` et la liste d'adresses).
10. **Textes de ses propres fichiers** (Q5, Q9 ; bornés par H-1, puis par la décision du 2026-12-06) : aucun texte des
    fichiers de la 91-1a1 (`settings/**` hors `opening-balances/`, `users/**`, `features/settings/**`, et les clés de
    catalogue que ces écrans demandent, quatre locales) — libellés, replis, commentaires, JSDoc, noms de `describe` et
    de `it` — ne cite un lieu qui n'existe plus après la story (« Paramètres → Exercices comptables / Verrou de période /
    Session / E-mail d'essai / Comptes bancaires / Cours de change », « Administration → Paramètres », « Administration
    → Facturation / Utilisateurs / Modèles d'e-mail ») ; les **39** lignes du § 12 (recomptées le 2026-12-19) ont chacune le sort qui y est écrit ; **la
    commande de relevé de la 91-1c, restreinte à ces chemins et à ces clés, ne rend que des lignes vraies, listées au Dev
    Agent Record** (M-1 de la P4). G3-bis contrôle « Paramètres → X » contre les titres des onglets et des cartes qui
    restent (`SECTIONS_PARAMETRES` : 13 entrées), et est vert : **non-régression seule, sans mutation ni sonde positive** (L-3 de la P4 : le contrôle est écrit
    en ligne dans le `#[test]`, avec une fermeture locale, `loader.rs:1239-1290`, et ne s'extrait pas sans refonte ;
    déclaré au Dev Agent Record) ; G3, resté vert, est à la 91-1c. `settings-dunning-link` ne promet plus de textes
    d'e-mail (quatre locales). **Laissé à la 91-1c** : **tout autre texte**, dans tout fichier versionné (catalogues et
    replis des autres écrans, Rust et ses tests, **le manuel entier**, `docs/`, `.env.example`, READMEs, G3), y compris
    « Paramètres → Taux de TVA » et « Rappels débiteurs » (M-1, Q9) et le **libellé** `vat-returns-books-lock-link`
    (« Paramètres → Verrou de période », seul son `href` change ici, § 8).
11. **Aucune ligne de manuel ni de document** (décision de Guy du 2026-12-06, **dérogation à la charte § 14 « Manuel »
    confirmée le 2026-12-19**, M-3 : le manuel entier est à la 91-1c, dans la même release) : la story ne modifie aucun fichier de
    `docs/` (manuels, guide de l'API, `docs/ci.md`), ni `.env.example`, ni un README, ni `website/` (`git diff --stat`
    de la PR, cité au Dev Agent Record). Elle **remet à la 91-1c**, au Dev Agent Record, les règles visibles telles que
    le code les applique (T10) : qui voit et qui modifie chaque onglet et chaque carte, les refus par adresse directe,
    **le retrait de `/users` sans redirection**, le bouton Enregistrer par onglet, l'avertissement au changement d'onglet, l'abandon d'un
    brouillon dans E-mails, le déplacement du verrou, la section Session (délai d'inactivité, « rester connecté », sa durée,
    la fermeture des sessions à la coupure de l'interrupteur) à l'onglet Utilisateurs, l'état intermédiaire des quatre cartes (Taux de TVA, Codes TVA, TVA, Rappels débiteurs).
12. **Aucune régression** : les tests rouges de T1 (cartes par rôle, verrou sur *Exercices*, adresse `/users` retirée) rougissent sous leurs mutations ; tous les tests unitaires existants des pages touchées passent, déplacés avec elles et
    adaptés aux seuls chemins, titres, **sondes d'attente** (T8 : l. 104 et 145 de `settings-page.test.ts`) et **mocks des sections que leur page reçoit** (T8 : *Exercices* et Utilisateurs), **hors cinq `it` supprimés et listés au Dev Agent Record** : les deux de la section retirée (P3, Comptes bancaires, `settings-page.test.ts` l. 226 et 232, dans le `describe` « nom des comptes bancaires », l. 219) et les trois qui réunissent le verrou et un bloc de la société sur une même page (l. 1133, 1157 et 1176 ; règle de chacun et test qui la tient à T8, H-1 de la P2') ; **le décompte attendu est recompté sur `874da1143` : 122 − 5 = 117 `it` déplacés** (sur la tête de l'Epic 110 : 127 − 7 = **120**, les deux `it` de #1014 sortant aussi), plus ceux que la story ajoute, **à recompter après l'entrée de la v0.27.1 dans `main`** (la 110-7 ajoute des `it` pour les comptes bancaires, #1014, qui sortent avec la section, et pour le verrou, #1129, qui le suivent), et **les titres d'`it` sont comparés avant et après** (T8) : aucun des déplacés ne manque (117 à `874da1143`, 120 sur `main` après la v0.27.1) ; les E2E du point 10 passent ; les inventaires du point 9 nomment les nouveaux
    chemins.
13. **Recette visuelle** : une capture par onglet (Administrateur, base de démonstration, thème clair, 1440 px), le bas
    de l'onglet Facturation avec les **quatre cartes** (Q8), la liste des onglets vue par un Comptable et par une Consultation,
    la page *Exercices comptables* avec le verrou, `/settings/vat-rates`, `/settings/vat-codes`, `/settings/vat` et
    `/settings/dunning` sans barre, la démonstration de `NavTabs` sur `/design-system`, et le dialogue de saisie non enregistrée au changement d'onglet ; dans
    `kesh-gate-logs/e91/91-1a1/captures/`, jointes au Dev Agent Record et au prompt de la revue de code.

## Tâches

- [ ] **T0 — Recontrôles** (AC tous) : **d'abord l'étape 0 de la note d'en-tête** (TVA dans `main`, cartes neuves, nouvelle validation) ; relire les lignes citées au § *Ce qui se lit au code* sur la tête de la branche ;
  reprendre les commandes des points 8, 9 et 10, et la commande de relevé de la 91-1c restreinte aux chemins du § 12 (**39 lignes le 2026-12-19** ; 35 le 2026-12-06), et noter l'écart avec la fiche ; **ne reprendre aucune branche d'epic** : la validation attend l'entrée de la v0.27.1 dans `main`, puis la P3 recompte tout (127 `it` sur la tête de l'Epic 110, donc 120 déplacés) ; relancer le contrôle de recoupement
  (§ Recoupements) contre les branches du jour. Réponses du Project Lead à Q8, Q9 et Q10 (2026-12-06) portées à la fiche.
- [ ] **T1 — Tests rouges** (AC 1-4, 6, 9) : `NavTabs` (courant par plus long préfixe, frontière de segment comprise, `aria-current`, filtre, rien sans
  onglet visible ; **onglet `exact` : `/settings` courant seulement par égalité, jamais sur `/settings/accounting` ni sur une page de travail** ; mutation : `exact` ignoré) ; **le retrait de `/users`** (E2E : `/users` n'est plus une route, aucune redirection ; mutation : une redirection rétablie) ; le corps du `PUT` de
  Facturation (mutation de l'AC 6 ; **les deux clés conditionnelles `groupSettlementMaxDifference` et `differenceRoundingThreshold`** comprises) ; la barre absente sur `/settings/vat-rates`, `/settings/vat-codes`, `/settings/vat` et `/settings/dunning` ; G3-bis, liste complétée des cinq onglets : **vérification de non-régression seule, sans mutation ni sonde positive** (aucun texte des écrans de la 91-1a1 ne cite de chemin : une entrée ajoutée à `SECTIONS_PARAMETRES` ne rougit rien ; la sonde positive est **retirée** : le contrôle est écrit en ligne dans le `#[test]`, `loader.rs:1239-1290`, et ne s'extrait pas sans refonte — L-3 de la P4 ; déclaré au Dev Agent Record) ; la mutation sur un texte réel est à la 91-1c ; **(M-9)** les **quatre** cartes Taux de TVA, Codes TVA, TVA et Rappels, et les cartes Clés API et Cours de change, masquées ou montrées par rôle (cœur de #1884 et de l'AC 4) ; **(M-3 de la P3)** un test « chargement des réglages en échec : les quatre cartes restent » et un test « Comptable : aucune carte », dont la mutation est le retrait du `{#if isAdmin}` propre aux cartes ; **(M-4 de la P3)** le test E2E de l'AC 9 (groupe Administration ouvert sur chacune des cinq adresses) et sa mutation ; le verrou en tête d'*Exercices* (les `describe` de `settings-page.test.ts:241-392` déménagent, T8, et doivent rougir sur la mauvaise page) ; **les gardes d'inventaire du § 9** (démonstration et garde de `NavTabs`, `PageHeader` sans `<h1>` à la main, inscription de `BooksLockSection` à `dates-inventory`) ; **(M-2 de la P2') les conditions d'affichage de D6**, chacune avec sa mutation :
  - E-mails, « lecture des modèles en échec : l'e-mail d'essai reste » (`listEmailTemplates` rejeté, `settings-email-test` présent ; mutation : la section dans le `{:else}` de la chaîne) ;
  - E-mails, « société lue après les modèles : l'adresse est préremplie » (société en attente : section absente ; puis rendue : le champ porte l'e-mail de la société ; mutation : condition « société lue » retirée) ;
  - *Exercices*, « société en attente, puis en échec : ni section, ni « Aucun verrou » » (deux cas, la liste des exercices étant affichée, sonde positive ; mutation : condition « société lue » retirée) ;
  - *Exercices*, « la liste se relit : le verrou reste » (société lue, `listFiscalYears` en attente, `settings-books-lock` présent ; mutation : la section dans le `{:else}` du `{#if loading}`) ;
  - Comptabilité, « lecture de la société en échec » (`settings-page-load-error.test.ts` ne monte qu'Organisation) : l'avis et « Réessayer », ni `CurrencySettingsSection` ni la langue comptable ; mutation : l'avis retiré ;
  - Utilisateurs, « liste en attente : le délai d'inactivité reste » (Administrateur, `GET /users` en attente, `settings-session` présent ; mutation : la section dans le `{:else}` de la chaîne).

  (G3 n'est pas touché ici : il est à la 91-1c, § 12.)
- [ ] **T2 — Composant `NavTabs`** (AC 3) et sa liste d'onglets (D3, D4) ; sa démonstration sur `/design-system` et sa garde d'inventaire close (D3, charte § 14).
- [ ] **T3 — Machinerie de la société partagée et `BooksLockSection`** (D7) ; le verrou en tête de *Exercices*, rendu une fois la société lue et hors du `{#if loading}` de la liste (AC 7, D6).
- [ ] **T4 — Layout et onglets** (D1) : `settings/+layout.svelte` (`PageHeader`, D5) ; `settings/+page.svelte` **réécrite en Organisation** (même chemin) ; Comptabilité extraite dans `settings/accounting/` ;
  déménagement de `users/` à `settings/users/` (commit à lui, sans redirection) ; `EmailTestSection` dans E-mails,
  `SessionIdleSection` (délai d'inactivité et « rester connecté ») dans Utilisateurs, chacune hors de la chaîne de chargement de sa page (tableau de D6) ; carte Clés API (Q4) ; **quatre cartes** Taux de TVA, Codes TVA, TVA et Rappels (Q8), chacune sous son `{#if isAdmin}`, et texte de la
  dernière ; titres (D5) ; gardes de sortie par onglet (D8).
- [ ] **T5 — *(retirée le 2026-12-19, H-1)*** : plus aucune redirection (D2, AC 2) ; seul le retrait de `/users` demeure, au déménagement de T4.
- [ ] **T6 — Liens internes et menu** (AC 9) : les deux retouches de `+layout.svelte` (Q7) ; les deux `href` du verrou dans `features/vat-returns` (`VatFilingPanel.svelte:595`, `vat-returns-labels.ts:177`, § 8) et leurs trois tests ; `nav-link-users` devient `nav-link-settings-users` (specs ci-dessus), et l'exemple du commentaire de `navTestid` (l. 304, « `/users` → `nav-link-users` ») suit. *Option rejetée* : un `data-testid` explicite qui garde l'ancien nom (code neuf pour trois lignes de spec).
- [ ] **T7 — i18n** (AC 10) : clés des onglets (deux neuves, trois reprises : D4) et du nom de la navigation (quatre locales) ; chemins des seuls écrans de la
  91-1a1 (règle du § 12 : tout le reste est à la 91-1c) ; `settings-dunning-link`, la promesse seule retirée (L-3 de la
  P1') : fr « Configurez les niveaux de rappel (délais et frais) et la période de grâce. » (et son repli Svelte), de
  « Konfigurieren Sie die Mahnstufen (Fristen und Gebühren) und die Karenzfrist. », en « Configure reminder levels
  (delays and fees) and the grace period. », it « Configura i livelli di sollecito (scadenze e spese) e il periodo di
  tolleranza. » ; `settings-users-title` pour
  l'onglet Utilisateurs ; **clés mortes, clé par clé (L-2)** : `settings-invoicing-title` (le titre disparaît de l'écran ;
  préfixe `settings-invoicing-` à couverture close dans `i18n-keys.test.ts:2340`, sinon « aucune clé orpheline » rougit),
  `settings-bank-*`, **`settings-no-bank`** (seul site : `settings/+page.svelte:1292`, carte P3 ; le motif précédent ne la couvre pas et aucune garde ne la verrait, L-2 de la P2'), `settings-fiscal-years-link`, `settings-email-templates-link`, retirées des **quatre catalogues** après un grep de leurs sites ; **`settings-manage` reste** (M-2 de la P3 : huit sites en `settings/+page.svelte` le 2026-12-19 (l. 1320, 1406, 1425, 1442, 1457, 1471, 1484, 1508) — cartes Utilisateurs, Exercices, Cours de change, Taux de TVA, Codes TVA, TVA, Modèles d'e-mail, Rappels ; il en reste **cinq** après la story : Cours de change et les quatre cartes déplacées ; la 97-1 ne retire que celle des rappels) ; chaque retrait avec l'entrée correspondante de `SECTIONS_PARAMETRES` seulement
  si plus aucun texte ne cite « Paramètres → <titre> » ; G3-bis (deux clés ajoutées, `settings-bank-title` retirée, **longueur 13**, commentaire réécrit : § 9) ; **les fichiers neufs appellent `i18nMsg` directement**, sans recopier le relais local `function msg(…)` de `settings/+page.svelte:51` (L-1 de la P3' ; `settings/invoicing/+page.svelte` le fait déjà) ; **la page Organisation, réécrite en place, garde ou retire son relais `msg` selon ce que le code en fait** (le relais est compté si le fichier le garde) ; `sitesTotal`, familles, **`relais` (6 au 2026-12-19, à recompter : un relais de moins si la page d'Organisation n'en garde pas) et `sitesNonResolus`** (33 : moins les sites de ce relais s'il part, plus l'appel de la barre d'onglets) de `i18n-keys.test.ts` recomptés depuis la
  source ; `lint-i18n-ownership`.
- [ ] **T8 — Tests déplacés et E2E** (AC 12) : découper `settings-page.test.ts` (**2441 lignes, 24 `describe`, 122 `it`** à `874da1143`) par onglet : **122 `it` avant, 117 déplacés après** à `874da1143` (120 sur la tête de l'Epic 110, à recompter sur `main` après la v0.27.1 : voir AC 12 ; cinq supprimés et listés au Dev Agent Record : les deux de la
  carte Comptes bancaires, l. 226 et 232 du `describe` de la l. 219, avec leur section, et les trois du tableau ci-dessous ; le compte avant
  et après s'y écrit, recompté, **avec la comparaison des listes triées des titres d'`it`**, relevées avant et après : seuls
  les cinq titres supprimés manquent, L-5 de la P1') ; **les trois `it` qui ouvrent l'e-mail (Organisation) et posent le
  verrou (*Exercices*) dans un même montage (H-1 de la P2')**, que D6 et D7 rendent impossibles :

  | `it` | Règle protégée | Sort |
  |---|---|---|
  | l. 1133, « le verrou de période fait adopter la société rendue, écrite entre-temps par un autre, aux éditions inchangées » | une édition ouverte dont les champs n'ont pas bougé prend la version d'une société plus récente reçue par un autre geste de la page : pas de `409` parasite | **supprimé** : aucune édition de la société n'est ouverte sur *Exercices*, et Organisation relit la société à son montage. La règle, pour les gestes qui restent sur Organisation, est tenue par l'`it` « un autre bloc enregistré sur la page ne provoque pas de conflit parasite » (`describe` « copie et avis, par bloc », l. 934) et, pour le nom, par les `it` du `describe` « nom de la société » (l. 1416) — numéros à relever au T0 |
  | l. 1157, « verrouillage à version égale : l'écran montre la borne, l'édition ouverte garde sa version » | deux règles : a) le verrou ne change pas la version de la société, et sa réponse est adoptée quand même ; b) l'édition ouverte garde sa version | a) **garde son objet sur *Exercices*** : reprise par l'`it` neuf ci-dessous ; b) sans objet, aucune édition de la société n'y étant ouverte. L'`it` d'origine est supprimé |
  | l. 1176, « une relecture partie avant le verrou et revenue après ne réaffiche pas l'ancienne borne » | à version égale, la réponse d'une requête partie plus tôt ne remplace pas une plus récente | **supprimé** : la seule relecture qui pouvait croiser le verrou est celle du `409` d'un bloc, qui reste sur Organisation, où la borne ne s'affiche plus. Sur *Exercices*, la société n'est lue qu'au montage, la section n'existe qu'après (D6), et `lockBusy` interdit deux envois à la fois. La règle d'ordre reste tenue par `company-conflict.test.ts:31` (« version égale : la séquence de départ départage ») et, à version inférieure, par l'`it` du `describe` « deux éditions ouvertes » (l. 1011) |

  **`it` neuf** de `fiscal-years-books-lock-page.test.ts`, « verrouillage à version égale : l'écran montre la borne » :
  société lue en version 1 sans verrou (`books-lock-release-toggle` absent), `lockBooks` rend la **même** version avec la
  borne ; la date s'affiche et *Déverrouiller* paraît (mutation : une société de version égale est refusée par
  `adoptionDecision`). **Sondes d'attente des `it` « Comptable / Consultation : section absente » (l. 104 et 145)** : elles
  attendent `settings-books-lock`, absent de leurs nouvelles pages. Session (l. 104), sur Utilisateurs, attend
  `user-create-button`, rendu sans condition. E-mail d'essai (l. 145), sur E-mails (**fichier existant**
  `settings/email-templates/email-templates-page.test.ts`, 149 lignes, 4 `it`, auquel l'`it` s'ajoute ; la page a donc déjà un test unitaire), attend le message
  `common-admin-only` **et** la lecture de la société terminée (lue au montage sans condition de rôle, comme les modèles),
  sans quoi la section serait absente faute de société et l'`it` passerait à vide (mutation : `isAdmin` retiré de la
  condition de la section).
  **Contrôle clos** (2026-12-06, par relevé des `data-testid` de chaque `it` ; **à refaire au T0** sur les 122 `it` de 2026-12-19) : hors ces cinq `it` et la garde des huit
  hôtes, aucun autre ne réunit deux sections qui se séparent ; **« la garde des huit hôtes » (l. 2268, l'IDE de la Story 96-6 compris) est restructurée** : sa fonction `monter()`
  attend `settings-books-lock` et `settings-session-idle-input` sur une même page, qu'ils n'habitent plus — les hôtes
  d'Organisation (IDE compris) et de Comptabilité vont à leurs pages, l'hôte du verrou à *Exercices*, l'hôte du délai
  d'inactivité à Utilisateurs,
  chaque `describe` montant sa page ; **le verrou (M-3 de la P1')** : ses trois `describe` (l. 241-392, douze `it`) et les
  `it` de l'hôte du verrou vont dans un fichier neuf, `settings/fiscal-years/fiscal-years-books-lock-page.test.ts`, qui monte
  la page *Exercices comptables* avec un exercice dans la liste, si bien que le verrou et la liste se vérifient ensemble ;
  **`fiscal-years-page.test.ts`** reste en place et reçoit les mocks que la section montée demande :
  `$lib/features/settings/settings.api` (`fetchCompanyCurrent`, `lockBooks`, `releaseBooksLock`) et `$app/navigation`
  (`beforeNavigate`, `afterNavigate`, `goto`), sur le modèle de `settings-page.test.ts:27-65` ; **les quatre `it` existants d'`email-templates-page.test.ts`** montent la page avec un `authState` Administrateur et un `$app/navigation` réduit à `goto` : après la story ils montent `EmailTestSection` et la lecture de la société (`fetchCompanyCurrent` de `settings.api`, non simulée) : **le mock de `settings.api` (`fetchCompanyCurrent`, `sendTestEmail`) s'écrit dans ce fichier existant**, pas seulement dans l'`it` neuf ; **`fiscal-years-page-load-error.test.ts`** (8 `it`, qui monte aussi *Exercices*) reçoit les mêmes mocks ; son mock de
  `$lib/shared/utils/i18n.svelte` suffit si `BooksLockSection` prend `i18nMsg` là, comme `SessionIdleSection` ; aucune
  assertion n'y change. De même, **les cinq fichiers `users-*.test.ts`** (`users-dates-page`, `users-roles-page`, `users-page`, `users-page-load-error` — 12 `it` —, `users-password-length-page` — 7 `it`), qui montent la page Utilisateurs,
  simulent `settings.api` (`fetchSessionSettings`, `updateSessionSettings`, **et les champs « rester connecté »** que `SessionIdleSection` lit) et `$app/navigation` pour `SessionIdleSection` ; **`settings-page-load-error.test.ts`** (6 `it`, Story 105-5) monte Organisation : mêmes mocks, il suit la page ; adapter les **quatorze** specs E2E à adapter du point 10 (dont `account-links-k9.spec.ts`) ; inventaires du point 9, entrée `homepage-settings.spec.ts :: Comptabilité` retirée de `e2e-selecteurs-traduits.test.ts` (`docs/ci.md:153`, qui nomme `/users`, est à la 91-1c) ;
  une spec E2E neuve `settings-tabs.spec.ts` (onglets visés par `settings-tab-<segment>`, jamais par leur libellé : § 9 ; chaque adresse et **son titre**, `toHaveTitle` par une **expression régulière ancrée sur la fin**, `/ — <Onglet> - Paramètres$/`, patron de `company-name-header.spec.ts:67` : `tab-title.ts` décore tout titre en « Kesh — *nom* — *page* » et retire la marque finale, si bien qu'une chaîne littérale échouerait sur du code juste (L-1 de la P1', L-2 de la P3') ; lien profond, `/users` retirée (aucune redirection), visibilité par rôle, barre non
  remontée, garde au changement d'onglet, axe sur chaque onglet ; sur Organisation, le `<dl>` connu s'écarte par son sélecteur, `exclude('dl.grid-cols-2')`, repris de `account-links-k9.spec.ts:214` ; toute autre violation **ancienne** relevée au T0 s'écarte de même, par son sélecteur, avec le numéro de son issue, L-7 de la P3) ; **un test par exigence de Q2 (M-6)** : focus actif sur le contenu après le clic, **`window.scrollY` inchangé depuis une petite position** (M-1 de la P2' : `scrollTo(0, 20)`, vérifié à 20 **avant** le clic ; l'onglet en chargement dépasse toujours la fenêtre de la hauteur du pied de page, `+layout.svelte:322` et le pied de page de la coque, à relever au T0, si bien que 20 px ne sont pas bornés ; la position de la page, non le `scrollTop` de la barre, qui vaut 0 avant et après et ferait passer le test à vide ; mutation : **`data-sveltekit-noscroll` retiré**, SvelteKit fait alors `scrollTo(0, 0)` ; une position plus basse est l'angle mort assumé de D3), focus inchangé sur une page de travail de `/settings/**` (hors onglet), **« lien profond : focus inchangé »** (M-2 de la P1' : `goto` d'un onglet, puis `reload()`, contenu affiché : `document.activeElement` est `document.body` ; mutation : `enter` accepté par l'`afterNavigate`), aucun écran de chargement plein.
- [ ] **T9 — Recette visuelle** (AC 13).
- [ ] **T10 — Remise des règles visibles à la 91-1c** (AC 11 ; aucune ligne de manuel ici, décision de Guy du
  2026-12-06) : au Dev Agent Record, les règles telles que le code de la story les applique, chacune vérifiée au code
  (ligne citée), pour que la 91-1c les écrive au manuel après la 91-1b, qui en change une partie (A3) :

  | Onglet ou lieu | Qui le voit | Qui le modifie |
  |---|---|---|
  | Organisation | tous les rôles | Administrateur |
  | Comptabilité (multi-devises) | tous les rôles | Administrateur |
  | Carte Clés API (bas d'Organisation) ; **filtre neuf** (aujourd'hui, tous les rôles voient la carte) | Comptable, Administrateur | Comptable, Administrateur |
  | Facturation (comptes TVA compris) | Administrateur | Administrateur |
  | Cartes Taux de TVA, Codes TVA, TVA (réglages par année) et Rappels débiteurs (Q8) | Administrateur | Administrateur, sur leurs pages |
  | E-mails (modèles, e-mail d'essai) | Administrateur | Administrateur |
  | Utilisateurs ; section Session : délai d'inactivité, interrupteur « rester connecté » et sa durée | Administrateur (**onglet réservé : exception assumée à NA8**, M-4) | Administrateur ; couper l'interrupteur ferme toutes les sessions « rester connecté » vivantes (`SessionIdleSection.svelte`) |
  | Carte Cours de change (Comptabilité, multi-devises seulement) | tous les rôles | Comptable, Administrateur, sur sa page (`comptable_routes` : `exchange-rates/fetch` `lib.rs:733`, `exchange-rates/rates` `lib.rs:739`) ; la Consultation est refusée par le serveur (M-4 de la P4) |
  | Verrou de période (sur *Exercices comptables*) | **tous les rôles, Consultation comprise** : le formulaire n'est masqué à aucun rôle (`settings/+page.svelte`, section P7, aucun `{#if}` de rôle) ; AC 7 « mêmes rôles » = à l'identique, sans masquer le geste (*option rejetée* : le masquer à la Consultation, code neuf) | pose : Comptable, Administrateur (`lib.rs:836`) ; levée : Administrateur (`lib.rs:612`), motif obligatoire ; **la Consultation qui tente la pose est refusée par le serveur**, ce que la 91-1c écrira au manuel |

  **Refus par adresse directe (à remettre à la 91-1c)** : un Comptable ou une Consultation qui tape `/settings/users` est renvoyé à l'accueil (`users/+page.ts:8-9`) ; qui tape `/settings/invoicing` ou `/settings/email-templates` lit « Accès réservé aux administrateurs » ; `/settings/vat-rates`, `/settings/vat-codes`, `/settings/vat` et `/settings/dunning` renvoient à l'accueil. Écrire aussi : changer d'onglet depuis E-mails abandonne un brouillon non enregistré (D8, M-2).

  Plus : **`/users` n'existe plus, sans redirection** (les anciens favoris tombent sur la page d'erreur ; `/settings` reste l'adresse d'Organisation) ; le bouton Enregistrer de chaque onglet ; l'avertissement au changement d'onglet ; l'état
  intermédiaire (les taux de TVA, les codes TVA, les réglages TVA par année et les réglages des rappels s'ouvrent par quatre cartes en bas de l'onglet Facturation,
  réservées à l'Administrateur, Q8 ; la TVA n'est pas un onglet) ; **les passages du manuel qui disent « Administration → Paramètres, section *Session* »** (`securite.tex:41`, délai d'inactivité, et `securite.tex:72`, « rester connecté », dans `chapitres/administration/securite.tex` ; quatre « Administration → Paramètres » et quatre « section Session » dans le PDF `admin-manual.pdf`, **dont deux sont historiques** : `mise-a-jour-de-kesh.tex:92` et `:460`, entrées par version que la 91-1c laisse volontairement ; et, dans `user-manual.pdf`, cinq « Administration → Paramètres » et une « section Session », `premiers-pas.tex:37`, que la 91-1c reprend, numéro à recontrôler : `premiers-pas.tex:28` et `:86-87`) : elle est désormais **Paramètres → Utilisateurs**, à la **91-1c** ; les captures de l'ancienne page que le manuel montre et que la story rend fausses
  (`md-reglage-multi-devises.png`, `md-carte-cours-de-change.png`). **Ce que la 97-1 devra reprendre** est écrit par la
  91-1c, qui possède désormais tous ces textes. **Deux documents de planification** sont à mettre à jour par l'orchestrateur à la clôture, s'ils ne le sont pas déjà : `planning-artifacts/epic-97-parametres-onglets-tva-rappels.md` et `charte-interface-ecarts.md:365` (groupe Paramètres à six onglets), que les décisions du 2026-12-19 rendent caducs (une note de révision y est portée le 2026-12-19).
- [ ] **T11 — Gates** : ceux de `CLAUDE.md` (§ *Test Locally First*) — frontend complet (`check`,
  `lint-i18n-ownership`, `test:unit`, `build`), backend (`kesh-i18n` touché ; `textes_coherents` ne l'est plus : aucune ligne de manuel), E2E complet au
  dernier commit de code.

## Dev Notes

- **Aucune migration, aucune route serveur, aucun droit changé** : du frontend et des catalogues, plus les
  tests Rust de `kesh-i18n` (G3-bis) ; **aucun fichier de `docs/`** (manuel compris : décision de Guy du 2026-12-06),
  donc rien dans `kesh-api` (`textes_coherents` n'est pas touché).
- **Pas de risque de données à cette story** : la page *Facturation* garde son formulaire unique ; l'AC 6 garde son
  corps du `PUT` contre une régression née du déplacement ou des titres. La séparation des comptes TVA, et son risque,
  restent **hors de cette story** (la TVA n'est plus un onglet, décision du 2026-12-19) ; le menu futur « Exercice et TVA » les reprendra.
- **SvelteKit** : `settings/+layout.svelte` enveloppe toutes les pages de `/settings/**` ; il reste monté d'un onglet à
  l'autre (navigation côté client). Le `+layout.ts` de `(app)` (auth, onboarding) reste au-dessus. `ssr = false`
  partout (adaptateur statique, `fallback: 'index.html'`). Les gardes d'écran restent dans le `+page.ts` de chaque
  onglet qui en a une (pas de garde dans le layout : elle ferait taire les onglets ouverts à tous).
- **`$app/state`** (`page.url`) pour l'onglet courant et pour l'affichage de la barre : dérivé, jamais lu une fois au
  montage (motif de `reports/+page.svelte` : import l. 8, `page.url.search` l. 1130 et 1264 ; `journal-entries/+page.svelte:4` l'importe aussi) ; les tests simulent `$app/state` par un objet littéral.
- **Lint d'ownership** : un composant déplacé dans `lib/features/<f>/` n'emploie que des clés de `<f>`.
- **Les cas rares s'écrivent** (`CLAUDE.md`) : rien de neuf ici.
- **Tests** : unitaires pour `NavTabs` (onglet `exact` compris), le corps du `PUT`, l'affichage conditionnel de la barre ;
  E2E pour le parcours ; mutations à écrire au Dev Agent Record (au moins : un compte TVA retiré du corps,
  `aria-current` sur le mauvais onglet, `exact` ignoré, filtre par rôle retiré, barre rendue hors d'un onglet, **`{#if isAdmin}` propre aux cartes retiré (M-3), liste de D4 retirée de `findGroupKeyForPath` (M-4), `enter` accepté par l'`afterNavigate` (M-2 de la P1'), `data-sveltekit-noscroll` retiré (M-1 de la P2'), les cinq mutations des conditions d'affichage de T1 (M-2 de la P2'), société de version égale refusée au verrou (H-1 de la P2'), une redirection de `/users` rétablie, verrou resté sur la page de l'Organisation** (M-9)).

### Modules (règle de splitting)

Code de production touché, sous les recommandations : `components/ui` (`NavTabs`, **avec sa démonstration, `routes/design-system`,
comptée avec lui : la vitrine d'un composant n'est pas un domaine**), `features/settings` (machinerie
partagée, `BooksLockSection`), les routes de `(app)` (`settings`, `users`, `fiscal-years`, `+layout.svelte`),
`kesh-i18n` (catalogues et garde G3-bis), **`features/vat-returns`** (deux `href` du verrou, § 8). Soit **cinq modules**, dans la borne
(recomptés le 2026-12-19 ; quatre avant la TVA). **Signal déclaré au Project Lead** : la borne (« plus de cinq ») est **atteinte sans être franchie** : trois modules au sens strict de `CLAUDE.md` (un crate ou un domaine de `features/` dont le code de production change : `kesh-i18n`, `features/settings`, `features/vat-returns`), cinq en lecture large (`components/ui` et les routes de `(app)`, dont `routes/design-system`, qui se compte avec les routes), et aucun recyclage constaté. **Arbitrage de l'orchestrateur du 2026-12-19 : pas de découpage.** Les deux `href` de `features/vat-returns` ne s'évitent pas (`/settings` mène désormais à Organisation, le lien du verrou serait faux). **`features/onboarding` et `lib/shared`
(`notify.ts`) ne sont pas touchés** : `onboarding-finalize-remedy-link` et les deux clés des exercices sont à la 91-1c
(§ 12). **Borné par H-1** (décision de Guy du 2026-12-06) : les crates `kesh-api`, `kesh-db`, `kesh-qrbill` et
`kesh-seed`, les replis des autres domaines, `docs/api-external.md`, `.env.example` et `crates/kesh-api/README.md` sont à
la **91-1c**, non ici.
`routes/(app)/accounts` n'est plus touché (le lien d'archivage part à la 97-1). Les fichiers de test et la fiche ne comptent
pas ; la story ne touche aucun fichier de `docs/`.

### Recette visuelle

Base de démonstration jetable (jamais le NAS), thème clair, backend lancé **depuis le worktree** (les catalogues se
lisent relativement au répertoire courant : piège rencontré à la 90-3). Captures : AC 13.

## Notes de version

- *Paramètres* se range en onglets — Organisation, Comptabilité, Facturation, E-mails, Utilisateurs —, chacun à sa propre
  adresse. Le verrou de période se règle désormais sur la page *Exercices comptables*. ⚠️ La page des utilisateurs passe de
  `/users` à `/settings/users` ; l'ancienne adresse n'existe plus et ne redirige pas (Organisation reste à `/settings`). Les taux de
  TVA, les codes TVA, les réglages TVA par année et les réglages des rappels s'ouvrent depuis l'onglet Facturation. La section
  *Session* (délai d'inactivité, « rester connecté ») passe à l'onglet Utilisateurs.
  La liste des comptes bancaires quitte *Paramètres* (elle reste dans *Comptes bancaires*). La carte Clés API n'est plus
  montrée à la Consultation. Les cartes Taux de TVA, Codes TVA, TVA, Rappels et Utilisateurs ne sont plus montrées qu'à qui peut ouvrir
  leur page (#1884). Le lien « Verrou de période » du décompte de TVA mène à la page *Exercices comptables*.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche écrite par **découpage de la 91-1a** (décision de Guy du 2026-12-06 ; Opus 5.5), statut `drafted`,
  prête à valider. Reprend de la 91-1a les constats au code (relus sur `5371d3126`, frontend identique à `895fa7357`),
  les réponses Q1 à Q7 du 2026-12-05 et les AC, réduits aux cinq onglets libres. Changements par rapport à la 91-1a :
  (1) **D1** passe du groupe `(onglets)` à un layout commun à `/settings/**` qui ne montre la barre que sur un onglet,
  pour laisser `invoicing/` et `email-templates/` en place (recoupements 94-1 et contributeur) ; (2) **l'AC 6** devient
  « corps du `PUT` inchangé » (la séparation des comptes TVA part à la 91-1a2) ; (3) l'**AC 9** perd le lien
  d'archivage d'un compte TVA (91-1a2) ; (4) la promesse fausse de la carte des rappels se corrige **ici**, la carte
  restant pendant l'intervalle ; (5) **#1884** est entière ici (Q3 approuvée) ; (6) trois questions neuves : Q8 (place
  des cartes Taux de TVA et Rappels), Q9 (textes pendant l'intervalle), Q10 (#1252 et « une issue, une release » ;
  titre de la page Utilisateurs et #1777). Contrôle de recoupement fait sur les Epics 70, 80, 89, 90, 93 et 94 (§
  Recoupements).
- 2026-12-06 — **Validation P1 (Sonnet) 0/1/9/9** ; M-2..M-9 et LOW corrigés (M-2 garde d'E-mails écrite au manuel, non codée ; M-3 identifiant `nav-link-settings-users` ; M-4 une instance par page, aucun état de module ; M-5 entrées par version exclues du tri, 99 → 92 lignes ; M-6 mécanisme de focus et de défilement ; M-7 règles ajoutées à T10, verrou visible de la Consultation ; M-8 capture à 375 px retirée ; M-9 tests et mutations ; L-1 à L-9, dont L-7 confirmé : aucune base axe pour Organisation, Comptabilité ni Facturation) ; **H-1 et M-1 en attente de Guy** (section « En attente de Guy ») ; passe P2 (Opus) à suivre.
- 2026-12-06 — décisions de Guy inscrites (Q8 : « ok pour l'instant », cartes Taux de TVA et Rappels débiteurs en bas de l'onglet Facturation, réservées à l'Administrateur, « selon Q8 » retiré des AC et tâches ; section « En attente de Guy » ramenée à Q9, Q10 et H-1, M-1 lié à Q9). Entrée passée non réécrite.
- 2026-12-06 — **Réponses de Guy à la validation P1 inscrites** (H-1 : option « découper », les textes hors de l'écran *Paramètres* passent à la story **91-1c** ; M-1 et Q9 : « ok », réécriture en « Paramètres → Facturation » par la 91-1c, puis en TVA et Rappels par la 97-1 ; Q10 : « si livré en deux releases, alors deux epics » : la 91-1a2 sort vers l'Epic 97 et devient la **97-1** (#1937), #1252 est livrée entière ici et se ferme avec la PR). AC 10, § 11 *Catalogues* et § *Modules* bornés à ce que la 91-1a1 garde (catalogues et replis de ses propres écrans, manuel) ; section « En attente de Guy » remplacée par les réponses ; « 91-1a2 » renommé « 97-1 » dans le corps de la fiche (les entrées du Change Log antérieures ne sont pas réécrites).
- 2026-12-06 — **Validation P2 (Opus) 0/1/5/7** ; recyclage constaté (M-1, M-2 et M-4 naissent du partage avec la 91-1c) : principe « vrai à la fin de l'epic » et partage clos avec la 91-1c (table du § 12, couplage de release 91-1a1/91-1b/91-1c) ; H-1 (AC 12, T8 : 96 `it` déplacés, garde des sept hôtes restructurée), M-5 (`afterNavigate` borné, `preventScroll`, `window.scrollY`), L-1 à L-7 corrigés ; passe P3 (Sonnet) à suivre.
- 2026-12-06 — **Validation P3 (Sonnet) 0/1/4/10 ; partage par règle et commande de relevé (l'énumération fuyait) ; passe P4 (Opus) à suivre.** H-1 et M-1 : la table énumérée du § 12 est remplacée, dans les deux fiches et à l'identique, par une règle (le texte appartient à qui possède son fichier ; le manuel hors du chapitre *Paramètres* passe à la 91-1c) et une commande de relevé qui part du symptôme (555 lignes : 34 ici, 521 à la 91-1c) ; cible des textes d'après le menu cible de la 91-1b (fichier d'epic) ; couplage écrit en en-tête (L-5). M-2 : `settings-manage` reste (trois sites). M-3 : cartes Taux de TVA et Rappels hors de la chaîne `{#if}`, sous leur `{#if isAdmin}` (AC 4, D6, T1). M-4 : test nommé et mutation de l'AC 9. L-1 à L-8 appliqués (sondes de G3-bis : non-régression et sonde positive) ; L-9 corrigé au `sprint-status.yaml` ; L-10 reporté à la 91-1c.
- 2026-12-06 — **Validation P4 (Opus) 0/1/4/5, deuxième recyclage ; décision de Guy du 2026-12-06 : 91-1a1 limitée au code, 91-1c reprend tous les textes dont le manuel ; contenu neuf décidé par Guy : boucle neuve ouverte**, prochaine passe P1' (Sonnet). Remédiation : en-tête (variante simple) ; § 11 réduit (l'inventaire du manuel, la commande R, les PDF et `docs/ci.md:153` passent à la 91-1c) ; § 12 réécrit : la règle, la table des cibles et la commande de relevé ne vivent plus que dans la 91-1c, la 91-1a1 énumère ce qu'elle garde (M-1 : 35 lignes de ses propres fichiers, dont `SessionIdleSection.svelte:4`, les `describe` de `settings-invoicing-page.test.ts` et `exchange-rates/+page.svelte:2`, chacune avec son sort) ; AC 10 tient ces textes (commande restreinte, lignes vraies au Dev Agent Record) ; AC 11 et T10 : aucune ligne de manuel, remise des règles visibles à la 91-1c (M-2 et M-3 sans objet) ; Q5, Q6, Q9, D8, AC 8, T11, Dev Notes, § *Modules* et recoupements du manuel suivent ; M-4 : carte Cours de change modifiée par le Comptable et l'Administrateur (`lib.rs:622, 647-653`) ; L-1 : pose du verrou en `POST` ; L-2 : quatre lignes ajoutées à la table des cibles (dans la 91-1c) ; L-3 : sonde positive de G3-bis retirée (contrôle non extractible), non-régression seule ; L-4 : ventilation recomptée (647 = 35 + 612) ; L-5 : sites sans flèche nommés au T0 de la 91-1c. H-1 : commande élargie dans la 91-1c, avec sondes.
- 2026-12-06 — **Validation P1' (Sonnet) 0/0/3/8 remédiée ; passe P2' (Opus) à suivre.** M-1 : inventaire clos des specs (38 fichiers, huit à adapter) ; AC 3 corrigé. Deux prémisses du rapport rectifiées au code : `/settings` mène à Organisation, non à Comptabilité (`account-links-k9` et `multi-currency` changent d'adresse de départ) ; Facturation est déjà scannée par axe (`account-links.spec.ts:1122`). M-2 : AC 8, test et mutation de l'exclusion de `enter`. M-3 : mocks de `fiscal-years-page.test.ts` et des deux tests de la page Utilisateurs, fichier des `describe` du verrou. L-1 à L-6 corrigés ; L-7 et L-8 au fichier d'epic (`ENTREES_ADMINISTRATION` à la 91-1b).
- 2026-12-06 — **Validation P2' (Opus) 0/1/2/4 remédiée ; passe P3' (Sonnet) à suivre.** Aucun recyclage. H-1 : trois `it` réunissent le verrou et l'e-mail de la société sur une page (l. 1081, 1105, 1124) ; règle de chacun écrite à T8, deux supprimés sans reste, le troisième supprimé avec sa moitié « verrou » reprise par un `it` neuf sur *Exercices* ; décompte recompté : 98 − 5 = 93 (au lieu de 96) ; sondes des `it` l. 98 et 135 changées. M-1 : `scrollY` mesuré depuis 20 px, mutation sur `data-sveltekit-noscroll`, borne écrite en angle mort assumé (D3). M-2 : tableau clos des conditions d'affichage des treize sections (D6), cinq tests et leurs mutations (T1), AC 5 et 7. L-1 : garde `e2e-selecteurs-traduits.test.ts` au § 9. L-2 : `settings-no-bank` aux clés mortes. L-3 : commentaire de G3-bis réécrit. L-4 : les cinq clés des onglets nommées (trois reprises, deux neuves).
- 2026-12-06 — **Validation P3' (Sonnet) 0/0/0/3 : validation terminée**, sur `main` d'avant la TVA. Tendance de la boucle neuve : P1' (Sonnet) 0/0/3/8, P2' (Opus) 0/1/2/4, P3' (Sonnet) 0/0/0/3, sans recyclage. LOW corrigés, texte seul : L-1 (`i18nMsg` direct dans les fichiers neufs ; `relais` et `sitesNonResolus` recomptés), L-2 (`toHaveTitle` en expression régulière), L-3 (`SECTIONS_PARAMETRES` à 11, `settings-bank-title` sort ; le commentaire `loader.rs:1132` est à la 91-1c). **Ordre voulu par Guy le même jour** : la TVA du contributeur (Epics 81 à 83, « gels » de l'Epic 88) sort avant l'Epic 91 ; note d'en-tête, étape 0 et **nouvelle validation** après son entrée dans `main` ; release visée à fixer.
- 2026-12-19 — **Reprise après la TVA : revalidation P1 (Opus) 0/1/9/4, remédiée ; décisions de Guy du 2026-12-19 (H-1, M-4, M-3) ; passe P2 (Sonnet) à suivre.** Boucle neuve (reprise sur un `main` qui a changé), aucun recyclage : tous les constats naissent de code entré depuis le 2026-12-06 ou de la charte du 2026-12-10. Rapport : `kesh-gate-logs/e91/91-1a1-revalidation-p1.md`. **Décisions de Guy (en séance)** : **H-1** Organisation est servie à `/settings` même (NA9 l'emporte sur TE10), `/users` est retirée sans redirection, la fiche ne prévoit plus aucune redirection (D2 réécrite, AC 2 remplacé, T5 retirée, D3 : onglet `exact`) ; **M-4** cinq onglets, la TVA n'est pas un onglet (domaine « Exercice et TVA » du menu futur), Utilisateurs réservé à l'Administrateur en exception assumée à NA8, plafond de six tenu, la 97-1 n'ajoute que Rappels ; **M-3** dérogation écrite : manuel à la 91-1c, même release, et section *Écarts laissés* (TE10, #1885, #1893, #1897). **Remédiation** : M-1 quinze sections au lieu de treize, quatre cartes en bas de Facturation chacune sous son `{#if isAdmin}`, la carte TVA (`/settings/vat`, lien mort de #1884) comprise ; avis `settings-company-load-error`, cinq blocs d'édition, huit hôtes ; M-2 `PageHeader` (D5), démonstration et garde d'inventaire de `NavTabs` (D3), gardes d'inventaire nommées (§ 9), `BooksLockSection` inscrite à `dates-inventory` (`DateInput` n'a pas de `max` : variante simple, écart FO6 déclaré) ; M-5 numéros et décomptes recomptés (`SECTIONS_PARAMETRES` 12 → 13, `settings-page.test.ts` 122 `it` / 24 `describe`, 122 − 5 = 117 `it` déplacés, `sitesNonResolus` 33, 39 lignes au § 12, 95 lignes fr-CH, 22 sites de commentaires) ; M-6 cinq fichiers `users-*.test.ts`, `email-templates-page.test.ts` existant, `settings-page-load-error.test.ts`, `fiscal-years-page-load-error.test.ts` ; M-7 E2E 152 lignes / 54 fichiers, quatorze specs à adapter dont `vat-codes.spec.ts:331-340` mis en cohérence avec l'AC 4 ; M-8 la section Session porte « rester connecté » (D6, AC 5, T10) et `securite.tex:41` et `:72` sont remis à la 91-1c ; M-9 recoupement 110-7 (branche `epic/110-corrections-0271`, pas encore dans `main` : étape 0) et plan de la 97-1 déclaré caduc là où il l'est ; **deux sites neufs trouvés au grep du symptôme** : `features/vat-returns/VatFilingPanel.svelte:595` et `vat-returns-labels.ts:177` mènent au verrou par `/settings` (deux `href` à changer, cinquième module) ; L-1 (`differenceRoundingThreshold` conditionnel au corps du `PUT`), L-2 (modules recomptés : cinq, signal déclaré), L-3 (release visée : après la v0.27.1), L-4 (`components/ui/` : 19 dossiers). **Prémisse du rapport précisée au code** : la 110-7 est dans `epic/110-corrections-0271`, non dans `main` (`origin/main` à `8a53d2e04`) ; elle y entre avant le développement, d'où l'étape 0. Contrôlé : aucune des trois PR de la TVA ne touche `settings/invoicing/`. Passe suivante : P2 (Sonnet), prompt `91-1a1-validate-prompt-reprise-p2.md`.
- 2026-12-19 — **Passe P2 de la reprise (Sonnet) 0/0/4/11, remédiée ; arbitrages de l'orchestrateur ; validation suspendue jusqu'à l'entrée de la v0.27.1 dans `main`, puis P3 complète (Opus) avec recomptage.** Tendance de la boucle neuve : P1 (Opus) 0/1/9/4, P2 (Sonnet) 0/0/4/11 ; modèles employés : Opus, Sonnet. Rapport : `kesh-gate-logs/e91/91-1a1-revalidation-p2.md`. Recomptages de la remédiation P1 tous confirmés au code par la passe (12 → 13 entrées de `SECTIONS_PARAMETRES`, 122 `it`, 152 lignes et 54 fichiers E2E, 39 lignes du § 12). **Arbitrages (règles écrites ou choix sans effet sur le produit ; aucun ne demande Guy)** : **M-1** règle du 2026-12-04 : une fiche dont le code change dans un epic absent de `main` se valide après son entrée ; l'Epic 110 (110-7) entre avec la v0.27.1 ; l'étape 0 ne bâtit sur aucune branche d'epic ; la validation reprend après la v0.27.1 par une P3 complète (Opus) qui recompte (127 `it` sur la tête de l'Epic 110, donc 120 déplacés au lieu de 117) ; en-tête, T0, AC 12, T8, *Recoupements* et `sprint-status.yaml` en portent la mention. **Verrou** (L-1) : champs de date natifs conservés ; `DateInput` n'a pas de `max`, le `max` du verrou n'est qu'un confort, le serveur fait autorité, le natif préserve le correctif #1129 de la 110-7 ; #1897 décidera du sort du `max`. **Splitting** (L-2) : borne atteinte sans être franchie (trois modules au sens strict, cinq en lecture large), aucun recyclage ; pas de découpage ; « décision attendue » retiré, signal déclaré. **M-3** variante simple : § *Écarts laissés* renvoie au registre `charte-interface-ecarts.md` pour `/users` (l. 211-217) et `/settings/fiscal-years` (l. 195-198), et ajoute le verrou offert à la Consultation (NA4, décision du 2026-12-15 ; issue à ouvrir à la clôture). **Corrigés** : M-2 (Epic 94 livré : 94-1, 94-3, 94-4 « sans objet », 94-3b à l'Epic 101, Epics 107 et 108 nommés pour les compteurs) ; M-4 (§ 9 : entrée neuve de `notice-inventory` pour l'avis de Comptabilité, ou composant partagé ; `gabarit-inventory.test.ts:92` disparaît ; `tableaux-inventory` sans objet) ; L-3 (citations de ligne : 527, 826, `docs/ci.md:157`, `company_invoice_settings.rs:121`, 1423, 337-340, `vat/+page.ts:10-11`, `users/+page.ts:8-9`) ; L-4 (la 97-1 ne retire que la carte des rappels) ; L-5 (T10 : deux passages de `securite`/`mise-a-jour-de-kesh` historiques, `premiers-pas.tex:37` repris par la 91-1c) ; L-6 (`loader.rs:1197`) ; L-7 (mock de `settings.api` dans `email-templates-page.test.ts`) ; L-8 (test d'échec de lecture de Comptabilité, T1) ; L-9 (note de révision portée à `epic-97-parametres-onglets-tva-rappels.md` et `charte-interface-ecarts.md:365`, planification seule) ; L-10 (aucun lien du manuel ne vise `/users`) ; L-11 (démonstration de `NavTabs` sans propriété d'essai). **Non exercés par la passe** : mutations de T1, `client.js:1854` de SvelteKit, états des issues, manuels DE, IT, EN, rendu réel. Passe suivante : P3 complète (Opus) après l'entrée de la v0.27.1 dans `main`.
