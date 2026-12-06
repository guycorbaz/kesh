# Story 91-1a1 : Paramètres en cinq onglets à adresse propre, et le composant d'onglets (#1248, #1252, #1884)

Status: drafted

> **Née du découpage de la 91-1a** (décision de Guy du 2026-12-06). La 91-1a rangeait *Paramètres* en sept onglets ;
> deux d'entre eux, **Rappels** et **TVA**, déplacent du code que des epics absents de `main` changent (Epic 90 : 90-3,
> page `settings/dunning` ; Epic 89 : 89-7, page `settings/vat-rates` ; Epics 81 à 83 du contributeur : TVA). Ils partent
> à la **97-1** (`backlog`, ex-91-1a2, sortie vers l'Epic 97 le 2026-12-06 : Q10). Cette fiche-ci porte le composant d'onglets et les **cinq onglets libres** :
> Organisation, Comptabilité, Facturation (avec ses comptes TVA, inchangés), E-mails et Utilisateurs. Elle est prête à
> valider : le contrôle de recoupement est au § *Recoupements*. Fiche d'origine : `91-1a-menu-parametres-onglets.md`
> (statut `split`), dont les constats, les questions Q1 à Q7 et leurs réponses sont repris ici pour ce qui revient à la
> 91-1a1.
>
> **Couplage de release (validation P2).** Les textes doivent être vrais **à la fin de l'Epic 91**, qui part en une
> seule release, et non entre deux stories de l'epic. La **91-1a1, la 91-1b et la 91-1c partent ensemble** : la 91-1c ne
> sort pas de l'epic à la coupure si la 91-1a1 ou la 91-1b y reste, et réciproquement. Le partage des textes entre la
> 91-1a1 et la 91-1c est **clos** par la règle et la commande de relevé du § 12 (identiques dans les deux fiches) : chaque texte n'a qu'une
> story. **La fiche 91-1b n'existe pas encore** : le fichier d'epic lui impose ce couplage et le menu cible dont les textes dépendent.

*Fiche écrite le 2026-12-06 par découpage de la 91-1a (Opus 5.5), sur la branche `epic/91-nettoyage-menu-parametres`
après la reprise de `main` (`5371d3126`, fusion de `origin/main` à `772c228c1`). Epic 91 (nettoyage de la semaine, et
Menu et Paramètres, tranche 1). Issues : **#1248** (`technical-debt`, P4, « Composant d'onglets réutilisable »),
**#1252** (`enhancement`, P4, CR « Page Paramètres : rubriques en onglets, sans doublon du menu ») et **#1884** (cartes
montrées à des rôles qui ne peuvent pas ouvrir leur page ; passée de la 91-1b à la 91-1a par Q3, approuvée le
2026-12-05). Release visée **v0.25.0** si la story est close à la coupure **avec la 91-1b et la 91-1c, qui partent ensemble**, sinon **v0.26.0** (décision de Guy du
2026-12-06). **Aucune migration. Aucun changement du contrat de l'API. Aucun droit changé.** Code lu à `5371d3126` :
le frontend et `kesh-api` y sont identiques à `895fa7357` (`git diff --stat 895fa7357 5371d3126 -- frontend
crates/kesh-api/src crates/kesh-i18n/locales` : seuls `frontend/npm-audit-exceptions.txt` et `crates/kesh-i18n/Cargo.toml`
changent), donc les numéros de ligne de la 91-1a valent ici ; le manuel est lu sur la tête fusionnée (= `origin/main`
`772c228c1`, manuels coupés par la 77-0).*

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

Chemins relatifs à `frontend/src/` sauf mention. Lignes lues à `5371d3126` (identiques à `895fa7357` pour le frontend).

### 1. La page `/settings` : treize sections, une seule page

`routes/(app)/settings/+page.svelte` (1316 lignes, pas de `+page.ts` : ouverte à tout utilisateur connecté). Sections,
dans l'ordre :

| # | Section | Lignes | Visible pour | Contenu, et ce qui l'enregistre |
|---|---|---|---|---|
| P1 | Organisation | 790-1076 | tous (édition : Admin, `isAdmin` l. 250) | nom, type, adresse, IDE, langue des documents, e-mail de réponse, téléphone et site ; quatre blocs d'édition en ligne, chacun avec sa version et son conflit (`CompanyConflictNotice`, Story 34-6) |
| P2 | Comptabilité | 1078-1091 | tous | langue comptable (lecture) ; `CurrencySettingsSection` (multi-devises, édition Admin) |
| P3 | Comptes bancaires | 1095-1123 | tous | **liste en lecture** et bouton « Gérer dans Administration → Comptes bancaires » (`/bank-accounts`) — doublon (D-03 de l'audit) |
| P4 | Clés API | 1127-1141 | tous | carte « Gérer » → `/settings/api-keys` |
| P5 | Utilisateurs | 1145-1150 | **tous** | carte « Gérer » → `/users`, page réservée à l'Admin : **lien mort** pour le Comptable et la Consultation (#1884) |
| P6 | Session | 1156-1160 | Admin | `SessionIdleSection` (délai d'inactivité ; le GET rend 403 aux autres rôles) |
| P7 | Verrou de période | 1163-1227 | tous | `lockBooks` / `releaseBooksLock` (`features/settings/settings.api.ts`) ; borne `maxLockDate` (veille du jour de Zurich) ; motif obligatoire au déverrouillage |
| P8 | Exercices comptables | 1231-1241 | tous | carte « Gérer » → `/settings/fiscal-years` — doublon de l'entrée de menu (D-01) |
| P9 | Cours de change | 1244-1263 | tous, **si multi-devises** | carte « Gérer » → `/settings/exchange-rates` |
| P10 | Taux de TVA | 1267-1276 | **tous** | carte → `/settings/vat-rates` (l. 1270, `settings-vat-rates-manage-link`), réservée à l'Admin : **lien mort** (#1884) |
| P11 | Modèles d'e-mail | 1280-1290 | tous | carte → `/settings/email-templates` |
| P12 | E-mail d'essai | 1294-1300 | Admin | `EmailTestSection` (la route rend 403 aux autres rôles) |
| P13 | Rappels débiteurs | 1304-1313 | **tous** | carte → `/settings/dunning` (l. 1307, `settings-dunning-manage-link`), réservée à l'Admin : **lien mort** (#1884) ; son texte (`settings-dunning-link`, fr-CH l. 3068 : « … et personnalisez les textes d'e-mail de rappel par niveau ») promet **ce que la page des rappels ne fait pas** (point 3) |

La page tient une machinerie commune aux blocs de la société et au verrou : `fetchCompanyCurrent`, `adoptCompany(company,
seq, full?)` (l. 221, ordonne les réponses par version puis par séquence `nextSeq` l. 163), `companyIdentity.set` (l. 229,
le nom affiché dans l'en-tête). Une seule garde de sortie : `guardUnsavedChanges({ isDirty: () => companyBlocksDirty() ||
booksLockDirty() })` (l. 773) ; `CurrencySettingsSection` et `SessionIdleSection` gardent chacune la leur.

**Aucune entrée de menu ne mène aux taux de TVA ni aux réglages des rappels** (`routes/(app)/+layout.svelte:165-215` :
`items` et `adminOnly` du groupe Administration ne nomment ni `/settings/vat-rates` ni `/settings/dunning`) : les cartes
P10 et P13 sont **leur seul chemin**. Tant que la 97-1 n'en a pas fait des onglets, elles doivent rester quelque part
(Q8).

### 2. Les sous-pages et leurs gardes

| Page | Garde d'écran (`+page.ts`) | Ce que voit un non-Admin | Routes serveur (`crates/kesh-api/src/lib.rs`) | Story |
|---|---|---|---|---|
| `/settings/invoicing` | **aucune** | la page s'ouvre et dit « Accès réservé aux administrateurs » (`+page.svelte:454`) | GET : tous (`authenticated_routes`, l. 1407) ; PUT : Admin (`admin_routes`, l. 351) | 91-1a1 |
| `/settings/email-templates` | **aucune** | « Accès réservé aux administrateurs » (`+page.svelte:228`) | GET et PUT : Admin (l. 509-516) | 91-1a1 |
| `/users` | Admin, sinon `redirect(302, '/')` | renvoyé à l'accueil | Admin (l. 334-346) | 91-1a1 |
| `/settings/fiscal-years` | aucune | la page | — | 91-1a1 (verrou) |
| `/settings/vat-rates` | Admin, sinon accueil (`vat-rates/+page.ts`) | renvoyé à l'accueil | GET : tous (l. 1325) ; POST/PUT : Admin (l. 357-360) | **97-1** |
| `/settings/dunning` | Admin, sinon accueil | renvoyé à l'accueil | GET réglages et niveaux : tous (l. 1329-1334) ; écritures : Admin (l. 364-374) | **97-1** |
| `/settings/api-keys` | (hors périmètre, 91-1b) | — | — | 91-1b |

Verrou de période côté serveur : pose `PUT …/books-lock` dans `comptable_routes` (l. 688, Comptable et Admin) ; levée
`…/books-lock/release` dans `admin_routes` (l. 562).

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

`settings/invoicing/+page.svelte` : sept sections dans **un seul `<form>`** (l. 463), dont « Comptes TVA » (l. 657-724).
`save()` (l. 336-445) envoie **tous** les champs à `PUT /api/v1/company/invoice-settings` avec `version`.
`UpdateInvoiceSettingsRequest` (`crates/kesh-api/src/routes/company_invoice_settings.rs:113-119`) : les trois comptes TVA
sont des `Option<i64>` **sans préservation** : un champ absent ou `null` **efface la désignation**. La séparation des
comptes TVA (le risque de données de l'ancienne 91-1a) est **à la 97-1**. Ici, la page devient l'onglet Facturation
**avec ses sept sections**, comptes TVA compris ; seuls changent ses titres (D5). **Le corps du `PUT` ne doit pas
changer d'un octet** (AC 6).

### 5. Il n'existe aucun composant d'onglets — le commentaire de #1248 est faux

Le commentaire du 2026-11-24 sur #1248 dit le composant « livré par la story 50-5 … dans `components/ui/tabs/` ». **C'est
faux à `5371d3126` comme à `origin/main`** : `components/ui/` ne contient pas de `tabs/` (`button dialog dropdown-menu
input select separator sonner table tooltip`) ; la branche `story/50-5-page-sauvegarde-export` ne porte que la fiche,
n'est pas dans `main`. #1248 est encore **ouverte**. La fiche 50-5 (D3) reste une étude utile : enveloppe de `bits-ui`
`Tabs` (installé, `"bits-ui": "^2.16.5"`, `package.json:46`), forme des enveloppes `ui/dialog/` et `ui/separator/`.

Trois pages écrivent leur `tablist` à la main : `routes/(app)/reports/+page.svelte` (`?tab=`),
`settings/email-templates/+page.svelte:310-337` (onglets de langue) et `invoices/due-dates/+page.svelte`. Leur migration
n'est pas dans cette story (#1532, écartée par l'Epic 94 jusqu'après la 91-1a).

### 6. La garde des saisies non enregistrées couvre déjà un changement d'onglet par adresse

`shared/navigation/unsaved-changes.svelte.ts` : `guardUnsavedChanges` pose un `beforeNavigate` qui retient toute
navigation `link`, `goto` et `popstate` quand l'hôte est sale, avec un seul dialogue même pour plusieurs gardes. Un onglet
qui est une **adresse** est une navigation : l'exigence de #1248 est tenue **sans code neuf**, pourvu que chaque onglet
pose sa garde. Utilisée par `settings/+page.svelte`, `settings/invoicing/+page.svelte`, `CurrencySettingsSection`,
`SessionIdleSection` (et deux composants hors périmètre).

### 7. Le menu et le repérage du groupe

`routes/(app)/+layout.svelte:165-215`, groupe Administration : `nav-settings` → `/settings` (l. 174, `items`, tous les
rôles) ; `adminOnly` : `nav-users` → `/users` (l. 190), `nav-invoicing` → `/settings/invoicing` (l. 191),
`nav-email-templates` → `/settings/email-templates` (l. 196). `findGroupKeyForPath` (l. 252-260) compare
**`it.href === pathname`** : sur `/settings/organization`, `/settings/accounting` et `/settings/users`, aucune entrée
n'égale l'adresse, et le groupe Administration ne s'ouvre pas à l'arrivée (Q7). `navTestid` dérive `nav-link-…` de
l'adresse (l. 308-311) ; des E2E cliquent `nav-link-users`, `nav-link-settings`.

### 8. Liens internes vers les adresses qui changent — ensemble clos

```sh
git grep -nE "['\"\`(]/settings(/vat-rates|/invoicing|/dunning|/email-templates)?([#?'\"\`)]|$)|['\"\`(]/users([#?'\"\`)/]|$)" \
  -- frontend/src ':!*.test.ts' | grep -v '/api/v1'
git grep -nE "goto\(['\"\`]/(settings|users)|redirect\([0-9]+, *['\"\`]/(settings|users)" -- frontend/src
```

| Site | Cible | Suite (91-1a1) |
|---|---|---|
| `routes/(app)/+layout.svelte:174, 190, 191, 196` | `/settings`, `/users`, `/settings/invoicing`, `/settings/email-templates` | menu : 91-1b ; ici, Q7 (l. 190 et repérage) |
| `settings/+page.svelte:1148, 1270, 1283, 1307` | cartes | 1148 et 1283 disparaissent avec la page ; **1270 et 1307 (taux de TVA, rappels) se déplacent en bas de Facturation (Q8)** |
| `components/invoices/InvoiceForm.svelte:1006` | `/settings/invoicing` | inchangé : l'adresse reste |
| `features/onboarding/OnboardingFinalizeScreen.svelte:89` | `/settings/invoicing` | adresse inchangée ; libellé `onboarding-finalize-remedy-link` : **91-1c** (§ 12) |
| `routes/(app)/accounts/+page.svelte:1018` | `/settings/invoicing` (archivage d'un compte désigné) | **inchangé ici** : les comptes TVA restent dans Facturation ; le lien vers `/settings/vat` est à la 97-1 |
| `features/dunning/FeeAccountMissingNotice.svelte:34` | `/settings/dunning` | adresse inchangée (97-1) |
| `shared/utils/notify.ts:118` | `goto('/settings/fiscal-years')` | inchangé |

Aucune ancre (`#…`) ni paramètre d'adresse ne vise ces pages (`git grep -nE "/settings[a-z/-]*#|/users#"` : vide ; seul
`/settings/exchange-rates?date=` existe, hors des onglets).

### 9. Gardes et inventaires qui nomment ces fichiers ou ces chemins

- **G3-bis** `crates/kesh-i18n/src/loader.rs:1160-1240` (`les_chemins_cites_aux_catalogues_existent`) : tout texte
  « Paramètres → X » d'un catalogue doit commencer par le titre d'une **section de `/settings`**,
  `SECTIONS_PARAMETRES: [&str; 10]` (l. 1191-1202 : `settings-org-title`, `settings-accounting-title`,
  `settings-bank-title`, `settings-users-title`, `settings-books-lock-title`, `settings-api-keys-title`,
  `fiscal-year-title`, `vat-rates-title`, `email-templates-title`, `dunning-title`) ; « Administration → X » contre
  `ENTREES_ADMINISTRATION` (14 entrées du menu). La 91-1a1 y **ajoute** les **cinq onglets** ; elle n'en retire une entrée
  (et sa clé morte) que si plus aucun texte de catalogue ne cite « Paramètres → <ce titre> » (grep de la valeur) : les
  autres restent, la **91-1c** retire celles dont elle réécrit le dernier texte, la 97-1 les deux cartes (Taux de TVA,
  Rappels débiteurs). La liste reste ainsi verte à chaque étape de l'epic. ⚠️ Angle mort du garde : il ne contrôle que le **préfixe**.
- **G3** `loader.rs:1127-1158` : `invoice-default-revenue-account-unusable` doit contenir « nav-administration →
  nav-invoicing » (« Administration → Facturation ») dans les quatre locales. **G3 reste inchangé et vert à la
  91-1a1** : la clé n'est demandée que par `InvoiceForm.svelte`, hors de *Paramètres* ; la **91-1c** réécrit la clé, son
  repli et G3 (règle du § 12).
- `frontend/src/lib/shared/i18n-keys.test.ts` : `sitesTotal`, familles. (L. 1546 `ANGLE_MORT_CLE_EN_COLONNE`, qui nomme
  `settings/vat-rates/+page.svelte`, est à la 97-1 ; la 89-7 la change aussi.)
- `components/ui/button/boutons-rouges-inventory.test.ts:201` nomme `routes/(app)/settings/email-templates/+page.svelte`
  (à suivre seulement si le fichier déménage, D1).
- `shared/utils/local-date-guard.test.ts:481, 486` nomment `routes/(app)/users/+page.svelte` (le fichier déménage).
- `features/exchange-rates/exchange-rates-i18n.test.ts:30` balaie `src/routes/(app)/settings`.
- `scripts/lint-i18n-ownership.js` : une clé d'un fichier de `lib/features/<f>/` appartient à `<f>` ; les fichiers de
  `src/routes/` et de `lib/components/` ne sont pas contrôlés.

### 10. Tests qui visent ces pages

- **Unitaires** : `settings/settings-page.test.ts` (1986 lignes, 22 `describe(` dont 15 de premier niveau, 98 `it(` — base du « compte avant et après » de T8 ; recomptée le 2026-12-06 : session, e-mail d'essai, comptes
  bancaires, verrou, adresse, conflits, multi-devises, cours de change, nom, textes longs, garde des sept hôtes),
  `settings/invoicing/settings-invoicing-page.test.ts`, `users/users-*.test.ts` (trois). (`vat-rates-page.test.ts`,
  `dunning-page.test.ts` et `dunning-fee-account-page.test.ts` : 97-1.)
- **E2E** : la commande de la 91-1a donne 26 fichiers ; **ceux que la 91-1a1 touche** sont ceux qui passent par
  `/settings`, `/users` ou une carte retirée (`settings-(bank|api-keys|email-templates|exchange-rates)-manage-link`,
  `settings-books-lock`, `books-lock-`) : à relever au T0 par la même commande, restreinte. `dunning.spec.ts`,
  `reminder-fees.spec.ts`, `vat-rates-form.spec.ts`, `dunning-roundtrip.spec.ts` et `reminder-batch-refus-pdf.spec.ts`
  ne passent que par `/settings/dunning` ou `/settings/vat-rates`, adresses **inchangées ici** : ils ne se touchent pas.
  `montants-ambigus.spec.ts` ouvre `/settings/invoicing` (l. 614) et `/settings/dunning` (l. 555) par `data-testid`
  inchangés : ne se touche pas. `docs/ci.md:153` nomme `users.spec.ts` « `/users` ». **Touchés aussi par M-3** : `users.spec.ts` et `sidebar-navigation.spec.ts` (identifiant `nav-link-users`), et `homepage-settings.spec.ts:46-57`, `company-name-header.spec.ts:63, 88` (relevés par la validation P1). La commande d'E2E de la 91-1a1 est celle du § 10 de la 91-1a, étendue à ces quatre specs et à la spec neuve `settings-tabs.spec.ts`.

### 11. Manuel et documentation — inventaire par le symptôme

Le manuel n'a **pas de chapitre « Paramètres »** : la page est décrite par morceaux, dans les chapitres des fonctions,
et par « Gestion de votre compte » (U5, `utilisateur/gestion-de-votre-compte.tex:4-8`).

Commande (sur la tête fusionnée), **92 lignes candidates** — **à la 91-1c** (règle du § 12), hors le chapitre neuf *Paramètres* que la 91-1a1 écrit ; la 91-1c les trie une à une (résolue, laissée à la 97-1 ou sans objet) :

```sh
R='Paramètres|Administration\}? *(→|\$\\rightarrow\$) *\\?(emph|textbf)?\{?(Facturation|Utilisateurs|Modèles)|[Vv]errou de période|Taux de TVA|Modèles d.e-mail|Rappels débiteurs|keshpath\{/(settings|users)|texttt\{/(settings|users)|E-mail d.essai|section *\\?(emph|textbf)?\{?Session|[Cc]omptes (de )?TVA'
git grep -nE "$R" -- 'docs/manual/fr/*.tex' 'docs/manual/fr/**/*.tex' \
  | grep -vE 'installation.tex:469|sauvegarde-et-restauration.tex:(605|636)|configuration.tex:336|mise-a-jour-de-kesh.tex|utilisateur/annexes.tex' \
  > "$KESH_GATE_LOGS/e91/91-1a1/manuel-lignes.txt"
```

(recompté le 2026-12-06 sur `5371d3126` : 99 lignes avec les trois exclusions de la 91-1a, **92 avec les deux dernières** — M-5 : `mise-a-jour-de-kesh.tex` et `utilisateur/annexes.tex` sont des **entrées par version**, qui décrivent la version d'alors et ne se réécrivent pas (règle du `CLAUDE.md` : l'annexe porte l'historique). La sortie s'écrit dans un fichier du journal, et le T10 y coche chaque ligne.) **Règle de partage** : celle du § 12 (par fichier, plus par sujet). Une ligne mêlée (par exemple `plan-comptable.tex:259`, « Administration → Facturation — créance, produit, TVA, … ») prend « Paramètres → Facturation », vrai pendant l'intervalle, et la 97-1 la reprend.

Sites du manuel qui deviennent **faux** (à la **91-1c**, hors du chapitre *Paramètres* ; relevé, non exhaustif — la commande fait foi, sortie écrite dans un fichier du journal ; y figurent aussi `facturation.tex:644`, `comptabilite-multi-devises.tex:72`, `premier-demarrage.tex:192` et `securite.tex:69, 120`, à trier au T10) :
`ecritures-comptables.tex:170` (« Dans Paramètres → Verrou de période » : le verrou part aux Exercices),
`ecritures-comptables.tex:162` (`\label{sec:verrou-periode}`, cible de renvois), `securite.tex:41` et `premiers-pas.tex:28`
(« Administration → Paramètres, section Session » → onglet Utilisateurs), `premier-demarrage.tex:120, 211-212` (« E-mail
d'essai » → onglet E-mails), `comptabilite-multi-devises.tex:10, 98, 100` (section et **carte** Cours de change, capture
`md-carte-cours-de-change.png`), `premiers-pas.tex:45` (capture `md-reglage-multi-devises.png`, « section
Comptabilité »), `facturation.tex:315, 343, 514` (« section Organisation »), `facturation.tex:657` (« Paramètres →
Modèles d'e-mail »), `comptes-bancaires.tex:143, 194` (la liste des comptes dans *Paramètres*),
`gestion-de-votre-compte.tex:4-8, 25`. (`bienvenue-dans-kesh.tex:20`, « Paramètres → Utilisateurs », **devient vraie** :
l'onglet existe pour l'Administrateur ; l'Epic 77 la réécrit sur sa branche, voir § *Recoupements*.)
**Les lieux des taux de TVA et des rappels sont à la 91-1c** (M-4 de la P2 les avait mis ici ; la règle par fichier les y place), puis la 97-1 les
reprend : `premier-demarrage.tex:333` et `:347` (§ *Rappels débiteurs (réglages)*, que la 90-3 réécrit : le second
arrivé résout) — **la l. 347 saute une étape** : « Administration → Paramètres → Rappels débiteurs → Gérer » devient
« *Paramètres* → onglet *Facturation* → carte *Rappels débiteurs* → *Gérer* » —, `facturation.tex:1017` et la ligne
que la 90-3 y ajoute, `carnet-d-adresses.tex:94` (« Paramètres → Taux de TVA »), et les autres « Paramètres → Taux de
TVA » du manuel : chacun dit **« Paramètres → Facturation, carte *Taux de TVA* »** (ou *Rappels débiteurs*), le chemin
vrai à la fin de l'Epic 91. **Les comptes TVA désignés comme lieu à part** (H-1 de la P3) suivent la même voie : **toute** ligne du manuel qui dit « Administration → Facturation » (37 lignes au `git grep` du 2026-12-06 sur `docs/manual/fr`, dont `conformite-legale-suisse.tex:59` et `onboarding.tex:51`) prend « Paramètres → Facturation » à la 91-1c ; la 97-1 reprend celles qui désignent les comptes TVA, liste écrite au Dev Agent Record de la 91-1c.

**PDF** (`origin/main`, aplatis par `pdftotext … - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`) : manuel utilisateur —
« Administration → Facturation » ×35, « Administration → Paramètres » ×7, « Verrou de période » ×15, « Paramètres → »
vers Organisation, Clés, Modèles, Utilisateurs, Verrou ; manuel d'administration — « Administration → Facturation » ×6,
« Administration → Paramètres » ×3, « section Session » ×2, « Paramètres → E-mail d'essai » ×2 ; brochure : rien. Les
PDF ne se commitent pas dans l'epic : ils se régénèrent à la release, et se recontrôlent alors par la même commande.

**Autres documents** : `docs/ci.md:153` (`users.spec.ts` — `/users`) est à la 91-1a1. `docs/api-external.md` (dont
l. 57, « Paramètres → Clés API »), **`.env.example` l. 160-162 et `crates/kesh-api/README.md` l. 47** (« Administration →
Paramètres, section Session », M-3 de la P2) sont à la **91-1c** (règle du § 12). `README.md` et `website/` : rien.
`docs/kesh-specifications.txt` : non réécrit.

**Catalogues** (`crates/kesh-i18n/locales/*/messages.ftl`) : **59 lignes fr-CH** portent un chemin « Paramètres → X » ou
« Administration → Facturation / Utilisateurs / Modèles » (`kesh-gate-logs/e91/91-1a/i18n-chemins-fr.txt`). **Presque
toutes sont des messages d'autres domaines : elles sont à la 91-1c** (messages de refus des factures, du PDF, des
écritures, du rapprochement, de l'onboarding), **y compris** `error-fiscal-year-missing` (l. 1357),
`opening-balances-locked-no-fiscal-year` (l. 1377) et `onboarding-finalize-remedy-link` (l. 3707), dont les replis
vivent dans des fichiers de la 91-1c (`notify.ts`, `opening-balances/+page.svelte`, `OnboardingFinalizeScreen.svelte`),
et les chemins des taux de TVA et des rappels (l. 401, 429, 4926, 4957-4959). **À la 91-1a1** : seulement les clés que
demandent **ses propres écrans** (`frontend/src/routes/(app)/settings/(sauf opening-balances/)` et `users/`) — les clés
des onglets et du nom de la navigation, `settings-users-title`, `settings-dunning-link` (l. 3068, promesse fausse) —,
et le retrait des clés mortes (T7). **Règle de partage** : une clé de catalogue et son repli (Svelte ou Rust) se
réécrivent **ensemble**, **dans une seule story** ; la règle du § 12 dit laquelle (la story qui possède le fichier du repli) et la commande de relevé en donne le décompte.

### 12. Règle de partage des textes avec la 91-1c et la 97-1 (validation P2, refondue en P3)

Principe : les textes sont vrais **à la fin de l'Epic 91** (une seule release), non entre deux stories. La 91-1a1, la 91-1b
et la 91-1c partent ensemble. **Seuls** les textes qui dépendent de l'Epic 97 (rappels, taux de TVA) doivent rester vrais
au-delà : ils disent le chemin réel à la fin de l'Epic 91, « Paramètres → Facturation, carte… » ; la 97-1 les réécrit.

**Règle de partage (identique dans la 91-1a1 et la 91-1c ; elle remplace la table énumérée, qui fuyait : validation P3, H-1 et M-1).** Un texte appartient à la story qui possède **le fichier où il est écrit** ; on ne dresse plus la liste des textes, on applique la règle et la commande de relevé ci-dessous.

- **91-1a1** : les clés de catalogue que demandent **ses propres écrans** (`frontend/src/routes/(app)/settings/**` hors `opening-balances/`, `frontend/src/routes/(app)/users/**` et `frontend/src/lib/features/settings/**`), leurs replis, les tests qui épinglent ces textes, et **le seul chapitre du manuel qui décrit *Paramètres*** (`docs/manual/fr/chapitres/utilisateur/parametres.tex`, neuf).
- **91-1c** : **tout autre texte**, dans n'importe quel fichier versionné, qui nomme un emplacement du menu ou de *Paramètres*. Cela couvre tous les « Administration → … » (Facturation, Utilisateurs, Modèles d'e-mail, Comptes bancaires, Profils bancaires, Sauvegarde, Exercices, Plan comptable…) et tous les « Paramètres → … » : catalogues (clés demandées hors des écrans ci-dessus) et replis, Rust (production et tests), manuel hors du chapitre *Paramètres*, `.env.example`, README, `docs/api-external.md` (dont la l. 57, « Paramètres → Clés API », **à la 91-1c seule**), tests qui épinglent ces textes.
- Une clé de catalogue et son repli se réécrivent **ensemble**, dans la même story, celle qui possède le fichier du repli ; une clé demandée par un écran de la 91-1a1 est à la 91-1a1.
- **Texte cible** : le chemin réel **à la fin de l'Epic 91**, d'après le menu cible de la 91-1b (fichier d'epic, § *Menu cible de la 91-1b* ; A6). Forme préférée : le nom de la page sans chemin de menu (« la page Comptes bancaires »), qui survit à la tranche 2 ; à défaut, le chemin ci-dessous.

  | Texte actuel | Texte cible à la fin de l'Epic 91 |
  |---|---|
  | Administration → Facturation / Utilisateurs / Modèles d'e-mail | Paramètres → Facturation / Utilisateurs / E-mails |
  | Administration → Paramètres (, section Session / Comptabilité / Organisation) | Paramètres → Utilisateurs (délai d'inactivité) / Comptabilité / Organisation |
  | Administration → Comptes bancaires / Profils bancaires / Plan comptable / Exercices comptables / Soldes de départ / Comptes analytiques / Règles d'affectation | Référentiels → *même entrée* (groupe d'attente, A6) ; ou « la page … » |
  | Administration → Sauvegarde complète / Restaurer-Importer | Administration → Sauvegarde et restauration |
  | Administration → Serveur MCP / Envois ; Paramètres → Clés API | Administration → Intégrations (onglet Serveur MCP / Envois / Clés API) |
  | Administration → Export global | Administration → Export des données |
  | Paramètres → Exercices comptables / Verrou de période | la page Exercices comptables (verrou en tête) |
  | Paramètres → Comptes bancaires | la page Comptes bancaires |
  | Paramètres → Taux de TVA / Rappels débiteurs, et les comptes TVA | Paramètres → Facturation, carte *Taux de TVA* / *Rappels débiteurs* (comptes TVA : « Paramètres → Facturation ») ; la **97-1** les réécrit en « Paramètres → TVA » et « Paramètres → Rappels » |

- **Angles morts assumés** (écrits, non codés) : les migrations appliquées, qui ne se touchent pas (P8), dont le commentaire de `20261104000001_installation_settings.sql:3` ; les entrées par version (CHANGELOG, `mise-a-jour-de-kesh.tex`, annexe « Ce qui a changé ») ; `docs/kesh-specifications.txt`, spécification d'origine non réécrite ; les `Settings →` de GitHub (`docs/ci.md:200`, `website/README.md:38`), qui ne sont pas des lieux de Kesh.

**Commande de relevé** (part du symptôme, tout le dépôt versionné ; à relancer au T0 et avant chaque passe, sortie écrite dans le journal) :

```sh
git grep -InE '(Administration|Amministrazione|Paramètres|Settings|Einstellungen|Impostazioni) *(→|->|>|\$\\rightarrow\$) |(Administration|Amministrazione) → (Paramètres|Settings|Einstellungen|Impostazioni), (section|Abschnitt|sezione)|[Ss]ection \\?(emph|textbf)?\{?(Session|Comptabilité|Organisation)' -- . \
  ':(exclude)_bmad-output' ':(exclude)_bmad' ':(exclude).claude' \
  ':(exclude)crates/kesh-db/migrations' ':(exclude)CHANGELOG.md' \
  ':(exclude)docs/known-failures.md' ':(exclude)docs/change_request.md' \
  ':(exclude)docs/manual/*/chapitres/*/mise-a-jour-de-kesh.tex' ':(exclude)docs/manual/*/chapitres/utilisateur/annexes.tex' | wc -l
```

Exclusions motivées : `_bmad-output` et `_bmad` (fiches et cadre, qui citent les chemins sans les promettre) ; migrations (P8) ; historique (CHANGELOG, fichiers archivés, entrées par version). Sans le `| wc -l`, la commande rend les lignes, que la répartition ci-dessus trie par **chemin de fichier** (catalogues : par clé, selon qu'un écran de la 91-1a1 la demande). **Décompte du 2026-12-06 sur ce worktree : 555 lignes, dont 34 à la 91-1a1 et 521 à la 91-1c.**

| | 91-1a1 (34) | 91-1c (521) |
|---|---|---|
| Catalogues (quatre locales) | 8 | 280 (70 par locale) |
| Rust, production | 0 | 99 |
| Rust, tests | 0 | 22 |
| Svelte et TypeScript, hors tests | 10 | 36 |
| Tests unitaires du frontend | 16 | 9 |
| E2E | 0 | 13 |
| Manuel (`docs/manual/`) | 0 (le chapitre *Paramètres* est neuf) | 35 |
| `docs/api-external.md` | 0 | 7 |
| Autres documents (`docs/user-guide`, `.env.example`, `website/`, `docs/testing.md`, audit des migrations, `docs/kesh-specifications.txt`, `docs/ci.md`) | 0 | 20, dont les angles morts ci-dessus |

Un décompte brut, faux positifs compris : il se recompte au T0. Le relevé **part du symptôme** (les flèches), non d'une liste de fichiers ou de clés ; ce qu'il ne désigne pas (texte qui nomme le lieu sans flèche : « dans les paramètres », « la page Facturation », « section X » sans chemin) est l'ensemble des **sites non résolus** que le T0 inventorie, chacun résolu ou écrit comme angle mort.

## Recoupements

Contrôle du 2026-12-06, au code de `origin/main` (`772c228c1`) et des branches distantes, par
`git diff --name-only origin/main...origin/<branche>` (les branches `story/…` non encore fusionnées dans leur epic
comprises : 70-1, 70-1c, 80-1a, 89-1, 89-7, 90-1, 90-3, 93-1, 94-1).

**Sans recoupement avec la 91-1a1** : Epic 70 (aucun fichier du frontend ; catalogues sans clé des familles
`settings-`, `email-templates-`, `users-`, `nav-` ; manuels `admin-manual.tex` et `user-manual.tex` seulement), Epic 93
(dépendances, aucun fichier du frontend ni du manuel), Epic 89 hors 89-7 (89-1 : `boutons-rouges-inventory.test.ts`
l. 223, non voisine de la l. 201 ; manuel `securite.tex:70, 78`, `comptes-bancaires.tex:125, 138`, lignes distinctes des
sites de la 91-1a1), Epic 90 (ses fichiers du frontend — `settings/dunning/*`, `InvoiceForm`, `credit-notes`, `invoices`,
E2E `dunning`, `reminder-fees`, `montants-ambigus`, `helpers/api-fixtures.ts`, `credit-notes`, `invoices` — ne sont pas
touchés par la 91-1a1 ; son manuel `premier-demarrage.tex:337-349` et `facturation.tex` aux lignes 35, 278, 713, 728,
923, 1062 ne recoupe aucun site de la 91-1a1).

**Recoupements qui subsistent** (le second arrivé résout ; aucun ne demande un choix de produit, sauf mention) :

| Fichier | Autre story | Ce qu'elle y fait | Ce qu'y fait la 91-1a1 | Pour l'éviter |
|---|---|---|---|---|
| `routes/(app)/settings/email-templates/+page.svelte` | **94-1** (Epic 94, close, dans `epic/94`) | l. 245 et 269 : `email-templates-type-label-colon`, `-level-label-colon` | titres (D5), `EmailTestSection` ajoutée | **laisser le fichier en place** (D1, recommandation) : plus aucun conflit de renommage ; seules des lignes distinctes |
| `routes/(app)/settings/invoicing/+page.svelte` | **contributeur, Epics 81 à 83** (hors de notre dépôt, non vérifiable) | probablement la section « Comptes TVA » | titres (D5) seulement | **laisser le fichier en place** (D1) : la 91-1a1 n'y change que les niveaux de titre |
| `routes/(app)/users/+page.svelte` → `settings/users/` | **94-3** (Epic 94, `drafted`) ; **story proposée « page Utilisateurs en quatre langues »** (#1777, sortie de la 94-3, décision de Guy attendue) | #1531 : l. 367-368 ; #1777 : environ cinquante chaînes de la page | déménagement (l'adresse change), titre l. 297 en clé i18n (D5) | inévitable (l'adresse change). Proposé : un **commit de déménagement pur** (`git mv` seul), pour que la détection de renommage de git reporte les lignes de l'autre ; le titre l. 297 prend la clé `settings-users-title` (Q10) ; le reste est à #1777 |
| `shared/utils/local-date-guard.test.ts` | **94-3** (D5 : l. 476, entrée `ALLOWLIST_INSTANTS` d'`api-keys`) | retire une entrée | l. 481, 486 : chemin de `users/+page.svelte` | lignes voisines : conflit probable, mécanique |
| `routes/(app)/settings/+page.svelte` (démantelée) | **94-4** (Epic 94, `backlog`, #1244 : `NAME_MAX = 70` l. 356) | garde de cohérence de la longueur du nom | le bloc du nom part dans l'onglet Organisation (D7) | **ordre** : la 94-4 relit #1244 après la 91-1a1, sur le fichier de l'onglet Organisation (à dire à l'Epic 94) |
| `frontend/tests/e2e/company-name-header.spec.ts` | **94-4** (#1588, `backlog`) | réécrit le test « lecture de la société en échec » | l. 63 et 88 : `['/settings', 'Paramètres']` et `goto('/settings')` (titre après redirection, D5) | tests distincts ; le second arrivé résout |
| `routes/(app)/+layout.svelte` | **94-1** (dans `epic/94`) ; **80-1b** (Epic 80, à venir) | l. 108 (`nav-invoices`) ; entrée « Baux » | Q7 : l. 190 et `findGroupKeyForPath` (l. 252-260) | lignes distinctes |
| `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex:259` | **94-1** (dans `epic/94`) | même ligne : énumération des comptes TVA | Q5 : « Administration → Facturation » → « Paramètres → Facturation » | même ligne : conflit certain, mécanique |
| `…/utilisateur/plan-comptable.tex:68` et `…/comptabilite-multi-devises.tex:29` | **80-1a** (`story/80-1a-fiche-de-bail`) | mêmes lignes (comptes d'un bail) | Q5, idem | mêmes lignes : conflit certain, mécanique |
| `docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex` (l. 20 ; l. 81 sur la branche de l'Epic 77), `user-manual.tex` (note de tête) | **Epic 77** (`origin/epic/77-documentation-langage-clair`) | réécrit `bienvenue-dans-kesh.tex` et `conseils-d-utilisation-au-quotidien.tex` ; l'exemple devient « *Administration* → *Utilisateurs* », **faux après la 91-1b** ; porte la note de tête et la liste fermée des chapitres mesurés (D16), non posées à ce jour | `bienvenue-dans-kesh.tex` : **la 91-1a1 ne la touche pas**, et annonce à l'agent de l'Epic 77 que le chemin devient « Paramètres → Utilisateurs » ; la **note de tête de `user-manual.tex`** est créée ici (T10), l'Epic 77 la reprend ; le chapitre *Paramètres* entre dans la liste D16 si l'Epic 77 le décide |
| catalogues, `i18n-keys.test.ts` (`sitesTotal`) | Epics 89, 90, 94, 80 | leurs blocs ; aucune clé `settings-*`, `users-*`, `nav-*` ; `email-templates-*-colon` (94-1) | clés des onglets ; chemins (Q5) | règle des fichiers communs : les deux côtés, compteurs recomptés |

**Contributeur, Epics 81 à 88 (TVA)** : la 91-1a1 **ne touche plus** `settings/vat-rates/` ni la section « Comptes TVA »
de `settings/invoicing` (sauf ses niveaux de titre si D1 garde le fichier en place). Ce qui reste commun : catalogues et
manuels, un bloc chacun. À lui annoncer avec la synchro de l'epic : l'onglet TVA (`/settings/vat`) viendra à la 97-1,
après l'entrée de sa PR TVA dans `main`.

**Epic 77** : pas de chapitre « Paramètres » aujourd'hui (Q6) ; toute phrase écrite suit `docs/manual/guide-de-redaction.md`.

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

- **Q1 — Noms et ordre.** Ordre cible des sept : Organisation, Comptabilité, TVA, Facturation, Rappels, E-mails,
  Utilisateurs. **À la 91-1a1, cinq** : Organisation `/settings/organization`, Comptabilité `/settings/accounting`,
  Facturation `/settings/invoicing`, E-mails `/settings/email-templates`, Utilisateurs `/settings/users`. « E-mails »
  plutôt que « Modèles d'e-mail » (l'onglet porte aussi l'e-mail d'essai). La 97-1 insère TVA et Rappels à leur place.
- **Q2 — Composant `NavTabs`** : une **navigation** (`<nav aria-label="…">`, liste de liens, `aria-current="page"`), non
  le motif `tablist`. Clavier : Tab de lien en lien, Entrée ; pas de flèches. Filtre par rôle. **#1248 se ferme avec la
  PR de la 91-1a1** ; la variante « panneaux d'une page, `?onglet=` » s'ouvrira en issue quand une fiche la demandera
  (I-01). **Le commentaire de #1248 qui la dit livrée par la 50-5 est faux** : à rectifier sur l'issue par
  l'orchestrateur.
- **Q3 — Qui voit quel onglet** : aucun droit ne change ; Organisation et Comptabilité, tous les rôles ; Facturation,
  E-mails et Utilisateurs, l'Administrateur seul. **#1884** est corrigée ici : les cartes Utilisateurs, Taux de TVA et
  Rappels ne se montrent plus qu'à qui peut ouvrir leur page (Q8). La 91-1b élargit la lecture (A3).
- **Q4 — La carte Clés API** reste, **en bas de l'onglet Organisation**, montrée au Comptable et à l'Administrateur ; la
  91-1b la retire en créant *Intégrations*.
- **Q5 — Chemins dans les textes** : la 91-1a1 réécrit **tout texte de ses propres écrans qui désigne un lieu devenu
  onglet** (ou disparu) au format « Paramètres → *onglet* », y compris les « Administration → Facturation /
  Utilisateurs / Modèles d'e-mail » encore valides mais que la 91-1b rendra faux. **Bornée par H-1 (2026-12-06)** : les
  textes hors de l'écran *Paramètres* sont à la **91-1c**, qui écrit aussi « Paramètres → Facturation » pour les comptes
  TVA (Q9), puis « Paramètres → TVA » à la 97-1.
- **Q6 — Chapitre neuf « Paramètres »** au manuel utilisateur (`chapitres/utilisateur/parametres.tex`, `\input` après
  *Gestion de votre compte* dans `user-manual.tex`, et sa ligne dans `docs/manual/chapitres.txt`, **obligatoire** : le fichier l'exige et la garde G29 de `textes_coherents.rs` la contrôle), selon le guide de rédaction de l'Epic 77 ; U5 perd son énumération de cartes et y renvoie. Le chapitre se déclare
  « réécrit » dans la note de tête du manuel : **cette note n'existe pas encore** (seule l'annexe `annexes.tex:73-78` parle des chapitres réécrits), la T10 la crée dans `user-manual.tex`.
- **Q7 — Le groupe du menu** : la 91-1a1 touche `+layout.svelte` en deux points — `nav-users` mène à `/settings/users`,
  et une adresse d'onglet (liste exportée par D4) se rattache à `nav-settings`.

**Questions neuves, nées du découpage** (recommandation écrite ; la fiche est rédigée avec elle) :

- **Q8 — Où vont les cartes Taux de TVA et Rappels débiteurs pendant l'intervalle ?** Elles sont le seul chemin vers
  `/settings/vat-rates` et `/settings/dunning` (point 1), et la décision du 2026-12-06 les veut « accessibles comme
  aujourd'hui, hors de la barre d'onglets ». **Recommandation** : deux cartes **en bas de l'onglet Facturation** (qui est
  réservé à l'Administrateur, comme les deux pages), mêmes `data-testid` (`settings-vat-rates-manage-link`,
  `settings-dunning-manage-link`), mêmes adresses ; le texte de la carte des rappels perd sa promesse fausse (point 3).
  *Motif* : l'onglet Facturation porte déjà les comptes TVA, et les rappels portent sur les factures. **Variante** : en
  bas de l'onglet Organisation, avec la carte Clés API, filtrées à l'Administrateur. La 97-1 retire les deux cartes.
  **Décision de Guy (2026-12-06) : « ok pour l'instant ».** Les deux cartes restent en bas de l'onglet Facturation, réservées à l'Administrateur, avec leurs `data-testid` et leurs adresses ; la 97-1 les retire.
- **Q9 — Les textes des taux de TVA et des rappels pendant l'intervalle.** **Décision de Guy (2026-12-06) : « ok ».** Les lignes « Paramètres → Taux de TVA » et « Paramètres → Rappels débiteurs » ne changent **pas** à la 91-1a1 (la carte du même titre reste dans *Paramètres* ; G3-bis garde `vat-rates-title` et `dunning-title` dans sa liste) ; la **91-1c** les réécrit en « Paramètres → Facturation » pour l'intervalle (M-1), dans la release de la 91-1b, et la **97-1** les réécrit une seule fois en « Paramètres → TVA » et « Paramètres → Rappels ». Les chemins « Administration → Facturation » qui désignent les comptes TVA suivent la même voie (91-1c). Le chapitre *Paramètres* du manuel dit où sont ces cartes.
- **Q10 — #1252 et la règle « une issue, une release ».** **Décision de Guy (2026-12-06) : « si livré en deux releases, alors deux epics ».** La 97-1 sort de l'Epic 91 vers l'**Epic 97** et devient la **97-1**, qui porte l'issue neuve **#1937** (« Paramètres : onglets TVA et Rappels (suite de #1252) »). **#1252 est livrée entière par la 91-1a1** et se ferme avec elle : la PR porte le mot-clé de fermeture dans son titre ou son corps, jamais dans un commit. Aucune autre story ne porte #1252. Pour la page Utilisateurs : le `<h2>` et le `<title>` de l'onglet prennent la clé existante `settings-users-title` (« Utilisateurs », G3-bis) ; le reste de la page (environ cinquante chaînes en dur) reste à la story #1777 (sortie de la 94-3).

## Réponses de Guy à la validation P1 (2026-12-06)

Les quatre points que la passe P1 laissait à Guy sont tranchés ; rien n'est plus à attendre de lui dans cette fiche. Rapport : `kesh-gate-logs/e91/91-1a1-validation-P1.md`.

- **H-1 (HIGH) — périmètre de Q5 : option « découper ».** Les textes hors de l'écran *Paramètres* qui citent « Administration → Facturation / Utilisateurs / Modèles » (messages de `kesh-api`, `kesh-db`, `kesh-qrbill`, `kesh-seed` et leurs tests Rust, replis Svelte des autres domaines, `docs/api-external.md`) passent à la story **91-1c-textes-qui-nomment-un-lieu** (`backlog`), dans la même release que la 91-1b, qui retire ces entrées du menu. La 91-1a1 **se borne** aux catalogues et replis de ses propres écrans, et au manuel : AC 10, § 11 *Catalogues* et § *Modules* sont bornés en conséquence. La règle de splitting n'est plus franchie.
- **M-1 (MEDIUM) — « Paramètres → Taux de TVA » et « Rappels débiteurs » pendant l'intervalle : « ok ».** La **91-1c** les réécrit en « Paramètres → Facturation » pour l'intervalle ; la **97-1** les réécrit ensuite en « Paramètres → TVA » et « Paramètres → Rappels ». La 91-1a1 n'y touche pas.
- **Q9 : « ok »**, même réponse que M-1 (voir Q9).
- **Q10 : « si livré en deux releases, alors deux epics »** (voir Q10).

## Décisions de la fiche

- **D1 — Un layout commun à `/settings/**`, sans déménager les pages qui gardent leur adresse.** *Recommandation de la
  fiche, qui remplace le groupe `(onglets)` de la 91-1a pour supprimer les recoupements de renommage (§ Recoupements).*
  `routes/(app)/settings/+layout.svelte` rend le titre « Paramètres » et `NavTabs` **seulement quand l'adresse est celle
  d'un onglet** (liste de D4), sinon le seul contenu de la page : les pages de travail (`fiscal-years/`,
  `opening-balances/`, `projects/`, `exchange-rates/`, `api-keys/`) et, pendant l'intervalle, `vat-rates/` et `dunning/`
  s'affichent comme aujourd'hui. `invoicing/` et `email-templates/` **restent où ils sont** ; `organization/` et
  `accounting/` sont neufs ; `users/` vient de `routes/(app)/users/` (déménagement pur, un commit à lui). Le layout reste
  monté d'un onglet à l'autre (exigence de Q2). **Variante** : le groupe `routes/(app)/settings/(onglets)/` de la 91-1a,
  avec `git mv` de `invoicing/` et `email-templates/` — à retenir seulement si la validation juge le layout conditionnel
  moins sûr.
- **D2 — Redirections.** `/settings` → `/settings/organization` ; `/users` → `/settings/users`. Chaque ancienne adresse
  garde un `+page.ts` (`ssr = false`) dont le `load` lève `redirect(301, cible + url.search)`, sans condition de rôle
  (la page cible garde sa propre garde). L'ancien `+page.svelte` est retiré. *Motif* : favoris, liens des PDF publiés du
  manuel, et l'entrée de menu `/users` tant que la 91-1b ne l'a pas changée. Le `301` d'un `redirect` levé côté client n'a **aucune valeur HTTP** (SPA, `ssr = false`) : il ne sert que de convention. **Aucun précédent** d'une `+page.ts` sans `+page.svelte` dans le dépôt (même `accounts/groups/` a les deux) ; SvelteKit 2.55 l'accepte (`write_client_manifest.js:32`, `if (node.component)`), mais l'inventaire `titres-d-onglet.test.ts:12-18` ne parcourt que les `+page.svelte` et ne rougit pas : la **sonde positive** est l'E2E de T8 (`/settings` et `/users`, lien profond et rechargement). *Écartée* : redirection côté serveur (Axum
  sert `index.html` à toute adresse inconnue). (`/settings/vat-rates` → `/settings/vat` : 97-1.)
- **D3 — Le composant `NavTabs`**, dans `components/ui/nav-tabs/` (`nav-tabs.svelte`, `index.ts`), sans texte propre :
  - propriétés : `label` (nom accessible), `tabs: { href: string; label: string; visible?: boolean }[]`,
    `orientation: 'vertical' | 'horizontal'` (défaut `vertical`), `idPrefix` pour les `data-testid`
    (`<idPrefix>-tab-<segment>`) ;
  - l'onglet courant : celui dont `href` est **le plus long préfixe** de `page.url.pathname` (`$app/state`), dérivé,
    jamais lu une seule fois au montage ; `aria-current="page"` sur lui seul ;
  - un onglet `visible: false` ne se rend pas ; aucun onglet visible : rien ne se rend ;
  - **étroit** (moins que `md`) : la liste passe au-dessus du contenu, en une ligne qui défile horizontalement. ⚠️ La coque de l'application ne descend pas sous 1280 px (`+layout.svelte:316`, `min-w-[1280px]`) : ce repli ne s'observe **pas** dans l'application, seulement sur le composant isolé (test de la classe appliquée sous `md`) ; aucune capture à 375 px (M-8, angle mort assumé) ;
  - jetons du thème seulement (contrôle `components/ui/jetons-non-definis.test.ts`) ;
  - **mécanisme de Q2 (M-6)** : sans lui, SvelteKit rend le focus au document et remonte la page à chaque lien. Les liens de la barre portent `data-sveltekit-noscroll` ; le layout pose un `afterNavigate` **borné aux pages-onglets** (l'adresse d'arrivée est celle d'un onglet de D4 : sur les autres pages de `/settings/**` il ne fait rien, pour ne pas reprendre un `[autofocus]` ni déplacer le focus « comme aujourd'hui ») qui donne le focus au conteneur du contenu (`tabindex="-1"`) par **`focus({ preventScroll: true })`** (sans `preventScroll`, le focus fait défiler et annule `data-sveltekit-noscroll`) ; il ne se pose pas quand la page d'arrivée porte un `[autofocus]`, et **seulement pour `navigation.type` `link`, `goto` ou `popstate`, jamais `enter`** (premier chargement, lien profond, rechargement : le focus reste où le navigateur le met ; test E2E « lien profond : focus inchangé ») ; aucun écran de chargement plein (les pages gardent leur chargement local). Le layout n'est jamais remonté d'un onglet à l'autre.
- **D4 — Les onglets se définissent une fois.** Un module (`routes/(app)/settings/onglets.ts`) exporte la liste
  (adresse, clé i18n, rôles qui voient) ; le layout la rend, Q7 la lit pour le menu, et D1 pour décider d'afficher la
  barre. La 97-1 y ajoute deux lignes. Aucune autre liste des onglets n'est écrite à la main. Le tableau reprend la forme `{ i18nKey, fallback }` du menu ; son appel `i18nMsg(tab.i18nKey, …)` est dynamique, donc compté en `sitesNonResolus` : la famille neuve (préfixe des clés d'onglets) s'inscrit à `FAMILLES_RESOLUES` de `i18n-keys.test.ts` (patron `nav-`, l. 256 et 731).
- **D5 — Titres.** Le layout porte le seul `<h1>` « Paramètres » ; chaque onglet ouvre par un `<h2>` à son nom, et ses
  sections descendent d'un niveau, `data-testid` inchangés. `<title>` : « *Onglet* - Paramètres - Kesh » (séparateur « - », comme `settings/+page.svelte:778`), **posé par chaque `+page.svelte` d'onglet** (`<svelte:head>`) et non par le layout : `titres-d-onglet.test.ts:12-18, 45-65` exige un `<title>` dans chaque `+page.svelte` de `(app)`. Le titre
  « Paramètres — Facturation » (`settings-invoicing-title`) disparaît de l'écran ; « Utilisateurs », écrit en dur dans
  `users/+page.svelte:297`, passe par la clé existante `settings-users-title` ; le reste de la page est à #1777 (Q10).
- **D6 — Contenu de chaque onglet.**

  | Onglet | Vient de | Contenu |
  |---|---|---|
  | Organisation | `/settings` P1, P4 | les quatre blocs de la société, leurs conflits et leur garde ; la carte Clés API, Comptable et Admin (Q4) |
  | Comptabilité | `/settings` P2, P9 | langue comptable ; `CurrencySettingsSection` ; la carte Cours de change si multi-devises (lien gardé) |
  | Facturation | `/settings/invoicing` **entière, comptes TVA compris** ; `/settings` P10, P13 (Q8) | les sept sections, un formulaire, un bouton, **corps du `PUT` inchangé** ; en bas, les cartes Taux de TVA et Rappels débiteurs (Q8), texte des rappels corrigé ; **les deux cartes sont hors de la chaîne `{#if !isAdmin} / loading / loadError / settings`** de la page (`invoicing/+page.svelte:454-918`), sous leur propre `{#if isAdmin}` : visibles à l'Administrateur même quand le chargement des réglages échoue, absentes pour tout autre rôle (M-3 de la P3) |
  | E-mails | `/settings/email-templates` ; `/settings` P12 | les modèles (facture et rappels par niveau, onglets de langue inchangés) ; `EmailTestSection` (Admin) |
  | Utilisateurs | `/users` ; `/settings` P6 | la liste et les formulaires des utilisateurs ; `SessionIdleSection` |

  **Disparaissent** : P3 (Comptes bancaires, doublon), P8 (Exercices, doublon), les cartes P5 et P11 (devenues
  onglets). **Se déplacent** : P10 et P13 (Q8). **Déménage hors de Paramètres** : P7, le verrou de période, en tête de la
  page *Exercices comptables* (`/settings/fiscal-years`, I-08), **à l'identique** (mêmes rôles, mêmes bornes, mêmes
  refus).
- **D7 — Une machinerie de la société, partagée.** Organisation, Comptabilité et le verrou (sur *Exercices*) lisent et
  adoptent la société par la même logique (`fetchCompanyCurrent`, `adoptCompany` par version puis séquence,
  `companyIdentity.set`) : elle sort de `settings/+page.svelte` dans un module de `features/settings/` (par exemple
  `company-state.svelte.ts`). **Portée (M-4) : une instance par page montée, relecture de la société à chaque montage, aucun état de module** (un singleton garderait une version périmée d'un onglet à l'autre et enchaînerait des `409` ; *option rejetée*). `syncOpenBlocks`, `dataSeq` et les quatre blocs d'édition en ligne restent dans l'onglet Organisation ; `requestSeq` ordonne les réponses d'une même page. **E-mails dépend aussi de la société** : `EmailTestSection` reçoit `data.company.email` et `data.company.instanceLanguage` (`+page.svelte:1292-1297`), l'onglet relit donc la société au montage ; il en va de même de *Exercices comptables* pour le verrou (AC 7). Le verrou devient `features/settings/BooksLockSection.svelte` (ses clés
  `settings-books-lock-*` restent à `settings`) avec sa garde de sortie propre (`booksLockDirty`).
- **D8 — Chaque onglet garde sa saisie, comme aujourd'hui.** Chaque onglet pose `guardUnsavedChanges` sur ce qu'il garde déjà (Organisation : les quatre blocs ; Facturation : son formulaire ; Comptabilité : `CurrencySettingsSection` ; Utilisateurs : `SessionIdleSection`, dont la garde est propre ; les saisies de la liste des utilisateurs vivent dans des dialogues modaux, sans garde d'onglet). **E-mails (modèles et e-mail d'essai) n'en a pas** (M-2, vérifié : `grep -nF guardUnsavedChanges` vide sur `email-templates/+page.svelte` et `users/+page.svelte`) : la page des modèles garde ses brouillons par type, niveau et langue (`email-templates.spec.ts:152`), changer d'onglet les perd sans dialogue — écrit au manuel, non codé. *Option rejetée* : ajouter une garde à E-mails (code neuf et règle visible neuve, hors périmètre). Quitter un onglet sale, par un autre onglet, le menu ou *Retour*, ouvre le
  dialogue existant.

## Critères d'acceptation

1. **Cinq onglets, cinq adresses.** `/settings/organization`, `/settings/accounting`, `/settings/invoicing`,
   `/settings/email-templates` et `/settings/users` s'ouvrent chacun sur son onglet, sous le titre « Paramètres » et la
   liste des onglets, dans l'ordre de Q1 ; l'onglet de la page porte `aria-current="page"` ; recharger la page ou suivre
   un lien profond mène au même onglet. `/settings/vat-rates` et `/settings/dunning` s'ouvrent **sans** barre d'onglets,
   comme aujourd'hui.
2. **Redirections.** `/settings` et `/users` mènent respectivement à `/settings/organization` et `/settings/users`,
   paramètres d'adresse conservés ; *Retour* depuis l'onglet atteint ne ramène pas en boucle sur la redirection
   (comportement de l'historique constaté en E2E, et écrit au Dev Agent Record).
3. **Composant `NavTabs`** (Q2) : navigation nommée (`<nav aria-label>`), liens atteignables au clavier dans l'ordre,
   onglet courant marqué `aria-current="page"` par le plus long préfixe, onglets filtrés par rôle, rien de rendu sans
   onglet visible, présentation verticale et repli horizontal défilant à faible largeur (prouvé sur le composant isolé, non dans l'application : M-8) ; aucun texte propre ; jetons du
   thème seulement. Aucune violation axe sur chaque onglet (base relevée au T0 : aucune spec n'a jamais scanné Organisation, Comptabilité ni Facturation — `company-name-header.spec.ts:159-166` scanne l'accueil — ; une violation **ancienne** relevée là n'est pas un défaut de la story, elle s'écrit en issue).
4. **Visibilité par rôle** (Q3) : Organisation et Comptabilité pour tous les rôles ; Facturation, E-mails et Utilisateurs
   pour l'Administrateur seul ; un Comptable ou une Consultation qui tape l'adresse d'un onglet qu'il ne voit pas a le
   comportement d'aujourd'hui de cette page (accueil, ou « Accès réservé aux administrateurs »). **Aucune carte ni aucun
   onglet ne mène un rôle à une page qui le renvoie à l'accueil (#1884)** : les cartes Taux de TVA et Rappels débiteurs
   ne se montrent qu'à l'Administrateur. **Elles sont hors de la chaîne `{#if}` de la page** (D6), sous leur propre `{#if isAdmin}` : elles restent visibles à l'Administrateur quand `loadError` s'affiche (elles sont aujourd'hui le seul chemin vers `/settings/vat-rates` et `/settings/dunning`), et un Comptable qui tape l'adresse lit « Accès réservé aux administrateurs » sans carte.
5. **Contenu** conforme à D6 ; **aucun réglage perdu** : chaque champ, bouton, avis et refus de l'ancienne page et des
   sous-pages se retrouve dans un onglet (ou sur *Exercices* pour le verrou), avec le même comportement et les mêmes
   `data-testid` ; les cartes P3, P5, P8 et P11 n'existent plus ; la carte Clés API est en bas d'Organisation (Q4) ; les
   cartes Taux de TVA et Rappels débiteurs sont en bas de l'onglet Facturation (Q8), et le texte de la seconde ne promet plus de textes
   d'e-mail.
6. **Les comptes TVA restent intacts.** L'onglet Facturation envoie à `PUT /api/v1/company/invoice-settings` **le même
   corps qu'avant la story** (mêmes champs, trois comptes TVA compris, et la version ; `groupSettlementMaxDifference` n'est envoyé que s'il est modifié, `invoicing/+page.svelte:393-397` : le test compare au corps de référence relevé avant la story, clé conditionnelle comprise) ; un test lit le corps envoyé
   (simulation de `updateInvoiceSettings`) et rougit si l'un des trois comptes TVA en est retiré (mutation). Un
   `409 OPTIMISTIC_LOCK_CONFLICT` relit et recharge, comme aujourd'hui.
7. **Le verrou de période** s'affiche en tête de *Exercices comptables*, avec les mêmes rôles, bornes (`maxLockDate`,
   veille du jour de Zurich), refus, motif obligatoire et garde de sortie qu'aujourd'hui ; il n'est plus dans
   *Paramètres*.
8. **Pas d'impression de changer de page, et saisie gardée** (Q2) : passer d'un onglet à l'autre se fait sans
   rechargement complet ; l'en-tête et la barre sont le **même** nœud du DOM avant et après (test E2E) ; le focus va au
   contenu de l'onglet ouvert ; aucun écran de chargement plein. Dans chaque onglet qui a **déjà** une garde de saisie (Organisation, Comptabilité, Facturation, Utilisateurs pour le délai d'inactivité ; sur *Exercices comptables*, le verrou), changer d'onglet,
   suivre le menu ou *Retour* avec une modification non enregistrée ouvre le dialogue existant ; *Quitter sans
   enregistrer* mène à l'onglet demandé. **E-mails** n'a aucune garde aujourd'hui (`guardUnsavedChanges` absent de la page des modèles) : changer d'onglet y abandonne un brouillon non enregistré, ce que le manuel dit (T10) ; aucune garde n'est ajoutée (angle mort assumé).
9. **Liens internes** : l'ensemble clos du point 8 est résolu ; `nav-users` mène à `/settings/users`, et son identifiant de test dérivé (`navTestid`, `+layout.svelte:308-311`) devient `nav-link-settings-users` : les trois sites de spec sont adaptés (`users.spec.ts:46`, `sidebar-navigation.spec.ts:112` et l'inventaire `ADMINISTRATION` l. 524) ; sur chacune des
   cinq adresses, le groupe Administration du menu s'ouvre à l'arrivée (Q7). **Test nommé** (`settings-tabs.spec.ts`, « le groupe Administration s'ouvre sur chacune des cinq adresses ») : pour chaque adresse, `partirDeZero(page, adresse)` puis `nav-group-administration-toggle` en `aria-expanded="true"` (patron de `sidebar-navigation.spec.ts:84, 224`) ; **mutation qui le fait rougir** : la liste de D4 retirée de `findGroupKeyForPath` (`/settings/organization` et `/settings/accounting`, qu'aucune entrée de menu n'égale, ne l'ouvrent plus). **Sites E2E de `/users` aussi adaptés (L-1 de la P3)** : `users.spec.ts:28-29` (`loginAndGoToUsers` : `goto('/users')` et `toHaveURL('/users')` vont directement à `/settings/users`) et `sidebar-navigation.spec.ts:224, 233, 823` (`partirDeZero(page, '/users')` et la liste d'adresses).
10. **Textes** (Q5, Q9 ; bornés par H-1) : aucun catalogue (quatre locales) ni repli Svelte **de ses propres écrans** (ceux de `settings/**` hors `opening-balances/`, et `users/`, `features/settings/` : règle du § 12), ni le chapitre *Paramètres* du manuel (le seul que cette story possède), ne cite un lieu
    qui n'existe plus après la story (« Paramètres → Exercices comptables / Verrou de période / Session / E-mail
    d'essai / Comptes bancaires », carte Cours de change…) ; les « Administration → Facturation / Utilisateurs / Modèles
    d'e-mail » de ces écrans deviennent « Paramètres → *onglet* » ; G3-bis contrôle « Paramètres → X » contre les titres des onglets
    et des cartes qui restent ; G3-bis est vert (**non-régression, sans mutation**, et sonde positive de T1 : L-8 de la P3 ; G3, resté vert, est à la 91-1c) ; `settings-dunning-link` ne promet plus de textes d'e-mail
    (quatre locales). **Laissés à la 91-1c** : **tout autre texte**, dans tout fichier versionné (règle du § 12 : catalogues et replis des autres écrans, Rust et ses tests, manuel hors du chapitre *Paramètres*, `docs/api-external.md`, `.env.example`, READMEs, G3), y compris « Paramètres → Taux de TVA » et « Rappels débiteurs » dans les catalogues et le code (M-1, Q9) ; le manuel (hors du chapitre *Paramètres*) dit « Paramètres → Facturation, carte… » pour ces deux lieux, par la 91-1c (règle du § 12).
11. **Manuel** (Q6) : *Paramètres* est décrit onglet par onglet, avec **qui voit et qui modifie chaque onglet** (tableau
    de la tâche T10), le bouton Enregistrer par onglet, l'avertissement au changement d'onglet, les deux redirections, le
    déplacement du verrou vers *Exercices comptables*, et **l'état intermédiaire** : où sont les taux de TVA et les
    réglages des rappels, et qui y accède ; les lignes du manuel hors du chapitre *Paramètres* sont à la 91-1c (règle du § 12), qui les trie une à une et liste pour la 97-1 celles qui lui reviennent ; l'annexe « Ce qui a changé » et les entrées par version de `mise-a-jour-de-kesh.tex` ne sont pas réécrites (elles disent la version d'alors) ; aucun PDF commité.
12. **Aucune régression** : les tests rouges de T1 (cartes par rôle, verrou sur *Exercices*, redirections) rougissent sous leurs mutations ; tous les tests unitaires existants des pages touchées passent, déplacés avec elles et
    adaptés aux seuls chemins et titres, **hors les `it` des sections retirées** (P3, Comptes bancaires : deux `it`, `settings-page.test.ts` l. 171-188), **supprimés et listés au Dev Agent Record** ; **le décompte attendu est recompté : 98 − 2 = 96 `it` déplacés**, plus ceux que la story ajoute ; les E2E du point 10 passent ; les inventaires du point 9 nomment les nouveaux
    chemins.
13. **Recette visuelle** : une capture par onglet (Administrateur, base de démonstration, thème clair, 1440 px), le bas
    de l'onglet Facturation avec les deux cartes (Q8), la liste des onglets vue par un Comptable et par une Consultation,
    la page *Exercices comptables* avec le verrou, `/settings/vat-rates` et
    `/settings/dunning` sans barre, et le dialogue de saisie non enregistrée au changement d'onglet ; dans
    `kesh-gate-logs/e91/91-1a1/captures/`, jointes au Dev Agent Record et au prompt de la revue de code.

## Tâches

- [ ] **T0 — Recontrôles** (AC tous) : relire les lignes citées au § *Ce qui se lit au code* sur la tête de la branche ;
  reprendre les commandes des points 8, 9, 10 et 11 et noter l'écart avec la fiche ; relancer le contrôle de recoupement
  (§ Recoupements) contre les branches du jour. Réponses du Project Lead à Q8, Q9 et Q10 (2026-12-06) portées à la fiche.
- [ ] **T1 — Tests rouges** (AC 1-4, 6, 9) : `NavTabs` (courant par plus long préfixe, `aria-current`, filtre, rien sans
  onglet visible) ; les deux redirections (`load` lève `redirect(301, …)`, requête gardée) ; le corps du `PUT` de
  Facturation (mutation de l'AC 6) ; la barre absente sur `/settings/vat-rates` et `/settings/dunning` ; G3-bis, liste complétée des cinq onglets : **vérification de non-régression, sans mutation** (aucun texte des écrans de la 91-1a1 ne cite de chemin : une entrée ajoutée à `SECTIONS_PARAMETRES` ne rougit rien), **plus une sonde positive** si la logique de contrôle est extractible (« Paramètres → *chacun des cinq onglets* » accepté, « Paramètres → Inexistant » refusé ; mutation : une entrée retirée de `SECTIONS_PARAMETRES`), sinon le contrôle de G3-bis est retiré de T1 ; la mutation sur un texte réel est à la 91-1c ; **(M-9)** les cartes Taux de TVA, Rappels, Clés API et Cours de change masquées ou montrées par rôle (cœur de #1884 et de l'AC 4) ; **(M-3 de la P3)** un test « chargement des réglages en échec : les deux cartes restent » et un test « Comptable : aucune carte », dont la mutation est le retrait du `{#if isAdmin}` propre aux cartes ; **(M-4 de la P3)** le test E2E de l'AC 9 (groupe Administration ouvert sur chacune des cinq adresses) et sa mutation ; le verrou en tête d'*Exercices* (le test existant `settings-page.test.ts:193-345` déménage et doit rougir sur la mauvaise page). (G3 n'est pas touché ici : il est à la 91-1c, § 12.)
- [ ] **T2 — Composant `NavTabs`** (AC 3) et sa liste d'onglets (D3, D4).
- [ ] **T3 — Machinerie de la société partagée et `BooksLockSection`** (D7) ; le verrou en tête de *Exercices* (AC 7).
- [ ] **T4 — Layout et onglets** (D1) : `settings/+layout.svelte` ; Organisation et Comptabilité extraites de
  `settings/+page.svelte` ; déménagement de `users/` (commit à lui) ; `EmailTestSection` dans E-mails,
  `SessionIdleSection` dans Utilisateurs ; carte Clés API (Q4) ; cartes Taux de TVA et Rappels (Q8) et texte de la
  seconde ; titres (D5) ; gardes de sortie par onglet (D8).
- [ ] **T5 — Redirections** (D2, AC 2) ; anciens `+page.svelte` retirés.
- [ ] **T6 — Liens internes et menu** (AC 9) : les deux retouches de `+layout.svelte` (Q7) ; `nav-link-users` devient `nav-link-settings-users` (specs ci-dessus). *Option rejetée* : un `data-testid` explicite qui garde l'ancien nom (code neuf pour trois lignes de spec).
- [ ] **T7 — i18n** (AC 10) : clés des onglets et du nom de la navigation (quatre locales) ; chemins des seuls écrans de la
  91-1a1 (règle du § 12 : tout le reste est à la 91-1c) ; `settings-dunning-link` ; `settings-users-title` pour
  l'onglet Utilisateurs ; **clés mortes, clé par clé (L-2)** : `settings-invoicing-title` (le titre disparaît de l'écran ;
  préfixe `settings-invoicing-` à couverture close dans `i18n-keys.test.ts:1688`, sinon « aucune clé orpheline » rougit),
  `settings-bank-*`, `settings-fiscal-years-link`, `settings-email-templates-link`, retirées des **quatre catalogues** après un grep de leurs sites ; **`settings-manage` reste** (M-2 de la P3 : trois sites en `settings/+page.svelte`, les cartes Cours de change, Taux de TVA et Rappels ; la 97-1 la retire avec les deux dernières cartes) ; chaque retrait avec l'entrée correspondante de `SECTIONS_PARAMETRES` seulement
  si plus aucun texte ne cite « Paramètres → <titre> » ; G3-bis (ajout des cinq onglets) ; `sitesTotal` et familles de `i18n-keys.test.ts` recomptés depuis la
  source ; `lint-i18n-ownership`.
- [ ] **T8 — Tests déplacés et E2E** (AC 12) : découper `settings-page.test.ts` par onglet : **98 `it` avant, 96 déplacés après** (les deux `it` de la
  carte Comptes bancaires, l. 171-188, sont supprimés avec leur section et listés au Dev Agent Record ; le compte avant
  et après s'y écrit, recompté) ; **« la garde des sept hôtes » (l. 1824) est restructurée** : sa fonction `monter()`
  attend `settings-books-lock` et `settings-session-idle-input` sur une même page, qu'ils n'habitent plus — les hôtes 1
  à 5 vont à Organisation et Comptabilité, l'hôte 6 (verrou) à *Exercices*, l'hôte 7 (délai d'inactivité) à Utilisateurs,
  chaque `describe` montant sa page ; adapter les E2E du point 10 ; inventaires du point 9 ; `docs/ci.md:153` ;
  une spec E2E neuve `settings-tabs.spec.ts` (chaque adresse, lien profond, redirections, visibilité par rôle, barre non
  remontée, garde au changement d'onglet, axe sur chaque onglet ; la règle axe **ancienne** relevée au T0 s'exclut par `disableRules`, nommée, avec le numéro de son issue : sans cela la spec rougit sur une base qui n'a jamais été scannée, L-7 de la P3) ; **un test par exigence de Q2 (M-6)** : focus actif sur le contenu après le clic, **`window.scrollY` inchangé** (la position de la page, non le `scrollTop` de la barre, qui vaut 0 avant et après et ferait passer le test à vide ; mutation : `preventScroll` retiré), focus inchangé sur une page de travail de `/settings/**` (hors onglet), aucun écran de chargement plein.
- [ ] **T9 — Recette visuelle** (AC 13).
- [ ] **T10 — Manuel** (AC 11, Q6) — **règles visibles à écrire**, chacune vérifiée au code :

  | Onglet ou lieu | Qui le voit | Qui le modifie |
  |---|---|---|
  | Organisation | tous les rôles | Administrateur |
  | Comptabilité (multi-devises) | tous les rôles | Administrateur |
  | Carte Clés API (bas d'Organisation) ; **filtre neuf** (aujourd'hui, tous les rôles voient la carte) | Comptable, Administrateur | Comptable, Administrateur |
  | Facturation (comptes TVA compris) | Administrateur | Administrateur |
  | Cartes Taux de TVA et Rappels débiteurs (Q8) | Administrateur | Administrateur, sur leurs pages |
  | E-mails (modèles, e-mail d'essai) | Administrateur | Administrateur |
  | Utilisateurs (et délai d'inactivité) | Administrateur | Administrateur |
  | Carte Cours de change (Comptabilité, multi-devises seulement) | tous les rôles | Administrateur, sur sa page |
  | Verrou de période (sur *Exercices comptables*) | **tous les rôles, Consultation comprise** : le formulaire n'est masqué à aucun rôle (`settings/+page.svelte:1162-1227`, aucun `{#if}` de rôle) ; AC 7 « mêmes rôles » = à l'identique, sans masquer le geste (*option rejetée* : le masquer à la Consultation, code neuf) | pose : Comptable, Administrateur (`lib.rs:688`) ; levée : Administrateur (`lib.rs:562`), motif obligatoire ; **la Consultation qui tente la pose est refusée par le serveur**, ce que le manuel écrit |

  **Refus par adresse directe (à écrire au manuel)** : un Comptable ou une Consultation qui tape `/settings/users` est renvoyé à l'accueil (`users/+page.ts:7-10`) ; qui tape `/settings/invoicing` ou `/settings/email-templates` lit « Accès réservé aux administrateurs » ; `/settings/vat-rates` et `/settings/dunning` renvoient à l'accueil. Écrire aussi : changer d'onglet depuis E-mails abandonne un brouillon non enregistré (D8, M-2).

  Plus : les deux redirections ; le bouton Enregistrer de chaque onglet ; l'avertissement au changement d'onglet.
  Chapitre *Paramètres* selon le guide de l'Epic 77 (**seul chapitre du manuel que cette story possède** : règle du § 12 ; la note de tête de `user-manual.tex` se pose entre `\clearpage` et le premier `\input`, la garde G29 d bis de `textes_coherents.rs:33` n'admettant que des `\input`, des lignes vides ou des commentaires entre le premier `\input` et le `\clearpage` final : L-6 de la P3) ; **tri des lignes du point 11 : à la 91-1c** ; captures
  du manuel à reprendre (`md-carte-cours-de-change.png` : la carte Cours de change **reste**, dans Comptabilité ; sa
  légende « d'Administration → Paramètres » se corrige) ou à retirer si la carte qu'elles montrent disparaît ;
  **les lieux des taux de TVA et des rappels** (**à la 91-1c**, § 11 : `premier-demarrage.tex:333, 347`, `facturation.tex:1017`,
  `carnet-d-adresses.tex:94`, les autres « Paramètres → Taux de TVA ») en « Paramètres → Facturation, carte… » ; propagation par grep
  du symptôme sur tout le dépôt avant chaque passe ; aucun PDF commité. **État intermédiaire au manuel** : un
  paragraphe du chapitre *Paramètres* dit que les taux de TVA et les réglages des rappels s'ouvrent par deux cartes en
  bas de l'onglet Facturation (Q8), réservées à l'Administrateur, sur leurs propres pages. **Ce que la 97-1 devra
  reprendre** (écrit au Dev Agent Record, et copié dans la fiche de la 97-1) : ce paragraphe, remplacé par les
  sections *TVA* et *Rappels* ; les comptes TVA, de « Paramètres → Facturation » vers « Paramètres → TVA » (catalogues
  et manuel, liste des lignes touchées par la 91-1c) ; les lignes du point 11 laissées à la 97-1.
- [ ] **T11 — Gates** : ceux de `CLAUDE.md` (§ *Test Locally First*) — frontend complet (`check`,
  `lint-i18n-ownership`, `test:unit`, `build`), backend (`kesh-i18n` et `textes_coherents` touchés), E2E complet au
  dernier commit de code.

## Dev Notes

- **Aucune migration, aucune route serveur, aucun droit changé** : du frontend, des catalogues et du manuel, plus les
  tests Rust de `kesh-i18n` (G3-bis) et, si la liste des chapitres change, rien d'autre dans `kesh-api`
  (dérivation des `\input`, 77-0).
- **Pas de risque de données à cette story** : la page *Facturation* garde son formulaire unique ; l'AC 6 garde son
  corps du `PUT` contre une régression née du déplacement ou des titres. La séparation des comptes TVA, et son risque,
  sont à la 97-1.
- **SvelteKit** : `settings/+layout.svelte` enveloppe toutes les pages de `/settings/**` ; il reste monté d'un onglet à
  l'autre (navigation côté client). Le `+layout.ts` de `(app)` (auth, onboarding) reste au-dessus. `ssr = false`
  partout (adaptateur statique, `fallback: 'index.html'`). Les gardes d'écran restent dans le `+page.ts` de chaque
  onglet qui en a une (pas de garde dans le layout : elle ferait taire les onglets ouverts à tous).
- **`$app/state`** (`page.url`) pour l'onglet courant et pour l'affichage de la barre : dérivé, jamais lu une fois au
  montage (motif de `reports/+page.svelte` : import l. 8, `page.url.search` l. 1179 et 1313 ; `journal-entries/+page.svelte:4` l'importe aussi) ; les tests simulent `$app/state` par un objet littéral.
- **Lint d'ownership** : un composant déplacé dans `lib/features/<f>/` n'emploie que des clés de `<f>`.
- **Les cas rares s'écrivent** (`CLAUDE.md`) : rien de neuf ici.
- **Tests** : unitaires pour `NavTabs`, les redirections, le corps du `PUT`, l'affichage conditionnel de la barre ;
  E2E pour le parcours ; mutations à écrire au Dev Agent Record (au moins : un compte TVA retiré du corps,
  `aria-current` sur le mauvais onglet, filtre par rôle retiré, barre rendue hors d'un onglet, **`{#if isAdmin}` propre aux cartes retiré (M-3), liste de D4 retirée de `findGroupKeyForPath` (M-4), redirection retirée, verrou resté sur la page de l'Organisation** (M-9)).

### Modules (règle de splitting)

Code de production touché, sous les recommandations : `components/ui` (`NavTabs`), `features/settings` (machinerie
partagée, `BooksLockSection`), les routes de `(app)` (`settings`, `users`, `fiscal-years`, `+layout.svelte`),
`kesh-i18n` (catalogues et garde G3-bis). Soit **quatre modules**, dans la borne. **`features/onboarding` et `lib/shared`
(`notify.ts`) ne sont pas touchés** : `onboarding-finalize-remedy-link` et les deux clés des exercices sont à la 91-1c
(§ 12). **Borné par H-1** (décision de Guy du 2026-12-06) : les crates `kesh-api`, `kesh-db`, `kesh-qrbill` et
`kesh-seed`, les replis des autres domaines, `docs/api-external.md`, `.env.example` et `crates/kesh-api/README.md` sont à
la **91-1c**, non ici.
`routes/(app)/accounts` n'est plus touché (le lien d'archivage part à la 97-1). Les fichiers de test, la fiche et le
manuel ne comptent pas.

### Recette visuelle

Base de démonstration jetable (jamais le NAS), thème clair, backend lancé **depuis le worktree** (les catalogues se
lisent relativement au répertoire courant : piège rencontré à la 90-3). Captures : AC 13.

## Notes de version

- *Paramètres* se range en onglets — Organisation, Comptabilité, Facturation, E-mails, Utilisateurs —, chacun à sa propre
  adresse. Le verrou de période se règle désormais sur la page *Exercices comptables*. Les anciennes adresses `/settings`
  et `/users` mènent au bon onglet. Les taux de TVA et les réglages des rappels s'ouvrent depuis l'onglet Facturation.
  La liste des comptes bancaires quitte *Paramètres* (elle reste dans *Comptes bancaires*). La carte Clés API n'est plus
  montrée à la Consultation. Les cartes Taux de TVA, Rappels et Utilisateurs ne sont plus montrées qu'à qui peut ouvrir
  leur page (#1884).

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
