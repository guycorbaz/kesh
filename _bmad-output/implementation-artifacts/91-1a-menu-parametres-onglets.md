# Story 91-1a : Paramètres en sept onglets à adresse propre, et le composant d'onglets (#1252, #1248)

Status: split

> **Découpée le 2026-12-06** (décision de Guy) en deux fiches, qui la remplacent :
> - **91-1a1** — `91-1a1-parametres-onglets-libres.md` (`drafted`) : le composant d'onglets (#1248) et les cinq onglets
>   libres (Organisation, Comptabilité, Facturation avec ses comptes TVA, E-mails, Utilisateurs), leurs adresses, les
>   redirections de `/settings` et `/users`, les rôles, le manuel ; #1884 ;
> - **91-1a2** — sortie vers l'Epic 97 le 2026-12-06, devenue **97-1** : `97-1-onglets-rappels-et-tva.md` (`backlog`) : les onglets Rappels et TVA, la séparation des comptes
>   TVA, la redirection `/settings/vat-rates` → `/settings/vat` ; validée après l'entrée de l'Epic 90 et de la PR TVA du
>   contributeur dans `main`, ou sur la branche de release qui les porte.
>
> Cette fiche reste en archive, inchangée ci-dessous hormis la dernière entrée du Change Log ; elle ne se développe pas.

> **⚠️ Validation différée.** Le code que cette fiche change est aussi changé par la **90-3** (Epic 90, page
> `settings/dunning`), qui n'est pas dans `main` à la rédaction. Règle de `CLAUDE.md` (§ *Cadence*, décision de Guy du
> 2026-12-04) : **cette fiche se valide après l'entrée de l'Epic 90 dans `main`, ou sur la branche de release qui le
> porte** ; d'ici là, elle attend. Les recoupements sont au § *Recoupements*.
>
> **⚠️ Manuel.** La branche `epic/91-nettoyage-menu-parametres` est partie de `main` à `895fa7357`, **avant la 77-0**
> (manuels coupés en un fichier par chapitre, `a3edf190c`). Toute référence de manuel de cette fiche est lue sur
> `origin/main` (`772c228c1`). L'epic reprend `main` avant toute écriture au manuel (fichier d'epic, § *Recoupements*).

*Fiche rédigée le 2026-12-05 par l'agent de rédaction de l'Epic 91 (Opus 5.5), workflow `bmad-create-story`. Epic 91
(nettoyage de la semaine, et Menu et Paramètres, tranche 1), première des deux stories du menu (la 91-1 découpée par le
Project Lead le 2026-12-04). Issues : **#1252** (`enhancement`, P4, CR « Page Paramètres : rubriques en onglets, sans
doublon du menu ») et **#1248** (`technical-debt`, P4, « Composant d'onglets réutilisable »), milestone v0.25.0. Release
visée **v0.25.0** (provisoire ; release `b` de toute façon, par la migration de la 89-1). **Aucune migration. Aucun
changement du contrat de l'API.** Code lu à `895fa7357` (tête de l'epic), identique à `origin/main` pour les fichiers
cités du frontend et de `kesh-api` ; diff de la 90-3 lu sur `origin/story/90-3-rappels-frais-sans-compte`.*

Plan de référence : `kesh-gate-logs/ux-audit/analyses/architecture.md` (§ 1.2, § 2, § 4, § 6 « Tranche 1 ») et sa
maquette `maquette-menu.html` ; décisions A1 à A6 approuvées par le Project Lead (page de décision
`gestion/pages-de-decision/2026-12-05-audit-interface-reponses.html` du dossier de projet).

## Story

En tant qu'administrateur de Kesh,
je veux une page *Paramètres* rangée en sept onglets — Organisation, Comptabilité, TVA, Facturation, Rappels, E-mails,
Utilisateurs —, chacun à sa propre adresse, sans carte qui ne fasse que renvoyer ailleurs,
afin de trouver chaque réglage à un seul endroit, d'y revenir par un lien ou un favori, et de ne plus chercher les
réglages de facturation hors des Paramètres.

En tant que comptable ou utilisateur en consultation,
je veux ne voir dans *Paramètres* que les onglets que je peux ouvrir,
afin de ne plus tomber, par une carte, sur une page qui me renvoie à l'accueil.

## Ce qui se lit au code

Chemins relatifs à `frontend/src/` sauf mention.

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
| P10 | Taux de TVA | 1267-1276 | **tous** | carte → `/settings/vat-rates`, réservée à l'Admin : **lien mort** (#1884) |
| P11 | Modèles d'e-mail | 1280-1290 | tous | carte → `/settings/email-templates` |
| P12 | E-mail d'essai | 1294-1300 | Admin | `EmailTestSection` (la route rend 403 aux autres rôles) |
| P13 | Rappels débiteurs | 1304-1313 | **tous** | carte → `/settings/dunning`, réservée à l'Admin : **lien mort** (#1884) ; son texte (`settings-dunning-link`) promet « personnalisez les textes d'e-mail de rappel par niveau », **ce que la page des rappels ne fait pas** (point 3) |

La page tient une machinerie commune aux blocs de la société et au verrou : `fetchCompanyCurrent`, `adoptCompany(company,
seq, full?)` (l. 221, ordonne les réponses par version puis par séquence `nextSeq` l. 163), `companyIdentity.set` (l. 229,
le nom affiché dans l'en-tête). Une seule garde de sortie : `guardUnsavedChanges({ isDirty: () => companyBlocksDirty() ||
booksLockDirty() })` (l. 773) ; `CurrencySettingsSection` et `SessionIdleSection` gardent chacune la leur.

### 2. Les sous-pages et leurs gardes

| Page | Garde d'écran (`+page.ts`) | Ce que voit un non-Admin | Routes serveur (`crates/kesh-api/src/lib.rs`) |
|---|---|---|---|
| `/settings/invoicing` | **aucune** | la page s'ouvre et dit « Accès réservé aux administrateurs » (`+page.svelte:454`) | GET : tous (`authenticated_routes`, l. 1407) ; PUT : Admin (`admin_routes`, l. 351) |
| `/settings/vat-rates` | Admin, sinon `redirect(302, '/')` | renvoyé à l'accueil | GET : tous (l. 1325) ; POST/PUT : Admin (l. 357-360) |
| `/settings/dunning` | Admin, sinon accueil | renvoyé à l'accueil | GET réglages et niveaux : tous (l. 1329-1334) ; écritures : Admin (l. 364-374) |
| `/settings/email-templates` | **aucune** | « Accès réservé aux administrateurs » (`+page.svelte:228`) | GET et PUT : Admin (l. 509-516) |
| `/users` | Admin, sinon accueil | renvoyé à l'accueil | Admin (l. 334-346) |
| `/settings/fiscal-years` | aucune | la page | — |
| `/settings/api-keys` | (hors périmètre, 91-1b) | — | — |

Verrou de période côté serveur : pose `PUT …/books-lock` dans `comptable_routes` (l. 688, Comptable et Admin) ; levée
`…/books-lock/release` dans `admin_routes` (l. 562).

### 3. Les textes des rappels vivent déjà dans *Modèles d'e-mail* (décision A2)

`routes/(app)/settings/dunning/+page.svelte` ne contient **aucun** texte d'e-mail (`grep -ic mail` : 0) : le formulaire
d'un niveau ne porte que le délai et les frais (l. 442-489). Les textes de rappel par niveau sont déjà dans
`settings/email-templates/+page.svelte` : types `invoice_send` et `invoice_reminder` (l. 37), sélecteur de niveau
(l. 263-284), API `getEmailTemplate('invoice_reminder', lang, level)`. **La décision A2 (« réunir les textes dans
l'onglet E-mails, avec un renvoi depuis Rappels ») est donc déjà tenue par le code** : il ne reste que le renvoi, et à
retirer la promesse fausse de la carte P13 (`settings-dunning-link`) et du manuel d'administration
(`premier-demarrage.tex:333`, « Les réglages se trouvent dans Paramètres → Rappels … »).

### 4. La page *Facturation* enregistre les comptes TVA d'un seul `PUT`

`settings/invoicing/+page.svelte` : sept sections dans **un seul `<form>`** (l. 463), dont « Comptes TVA » (l. 657-724 :
TVA due, TVA récupérable, décompte TVA). `save()` (l. 336-445) envoie **tous** les champs à `PUT
/api/v1/company/invoice-settings` avec `version` ; sur `OPTIMISTIC_LOCK_CONFLICT`, il relit et recharge tout.

Côté serveur, `UpdateInvoiceSettingsRequest` (`crates/kesh-api/src/routes/company_invoice_settings.rs:113-119`) :
`default_vat_payable_account_id`, `default_vat_recoverable_account_id`, `default_vat_decompte_account_id` sont des
`Option<i64>` **sans `#[serde(default)]` de préservation** : un champ absent ou `null` **efface la désignation**
(contrairement aux champs ajoutés plus tard, `Option<Option<…>>` « préservés si absents », l. 122-167).
⇒ **Séparer les comptes TVA de la page Facturation est un geste qui peut effacer des données** : si l'onglet Facturation
cessait d'envoyer les trois comptes TVA, chaque enregistrement de la facturation effacerait les comptes TVA désignés, et
les factures avec TVA seraient refusées (`DESIGNATED_ACCOUNT_*`). C'est le seul risque de données de la story (AC 6).

### 5. Il n'existe aucun composant d'onglets — le commentaire de #1248 est faux

Le commentaire du 2026-11-24 sur #1248 dit le composant « livré par la story 50-5 … dans `components/ui/tabs/` ». **C'est
faux à `895fa7357` comme à `origin/main`** : `components/ui/` ne contient pas de `tabs/` (`button dialog dropdown-menu
input select separator sonner table tooltip`) ; la branche `story/50-5-page-sauvegarde-export` ne porte que la fiche (deux
commits `docs(50-5)`), n'est pas dans `main`, et la 50-5 n'est plus au `sprint-status.yaml`. #1248 est d'ailleurs encore
**ouverte**. La fiche 50-5 (D3) reste une étude utile : enveloppe de `bits-ui` `Tabs` (installé, `"bits-ui": "^2.16.5"`,
`package.json:46`), forme des enveloppes `ui/dialog/` et `ui/separator/`.

Trois pages écrivent leur `tablist` à la main : `routes/(app)/reports/+page.svelte` (`?tab=`),
`settings/email-templates/+page.svelte:310-337` (onglets de langue) et `invoices/due-dates/+page.svelte`. Leur migration
n'est pas dans cette story.

### 6. La garde des saisies non enregistrées couvre déjà un changement d'onglet par adresse

`shared/navigation/unsaved-changes.svelte.ts` : `guardUnsavedChanges` pose un `beforeNavigate` qui retient toute
navigation `link`, `goto` et `popstate` quand l'hôte est sale, avec un seul dialogue même pour plusieurs gardes. Un onglet
qui est une **adresse** est une navigation : l'exigence de #1248 (« avertissement si l'on change d'onglet en laissant
des modifications non enregistrées ») est tenue **sans code neuf**, pourvu que chaque onglet pose sa garde. Utilisée
aujourd'hui par `settings/+page.svelte`, `settings/invoicing/+page.svelte`, `CurrencySettingsSection`,
`SessionIdleSection` (et deux composants hors périmètre).

### 7. Le menu (hors périmètre, 91-1b) et le repérage du groupe

`routes/(app)/+layout.svelte:165-215`, groupe Administration : `nav-settings` → `/settings` (l. 174, `items`, tous les
rôles) ; `adminOnly` : `nav-users` → `/users` (l. 190), `nav-invoicing` → `/settings/invoicing` (l. 191),
`nav-email-templates` → `/settings/email-templates` (l. 196). `findGroupKeyForPath` (l. 252-260) compare
**`it.href === pathname`** : sur `/settings/organization`, `/settings/accounting`, `/settings/vat` et
`/settings/dunning`, aucune entrée n'égale l'adresse, et le groupe Administration ne s'ouvre pas à l'arrivée (Q7).
`navTestid` dérive `nav-link-…` de l'adresse (l. 296-300) ; des E2E cliquent `nav-link-users`, `nav-link-settings`.

### 8. Liens internes vers les adresses qui changent — ensemble clos

```sh
git grep -nE "['\"\`(]/settings(/vat-rates|/invoicing|/dunning|/email-templates)?([#?'\"\`)]|$)|['\"\`(]/users([#?'\"\`)/]|$)" \
  -- frontend/src ':!*.test.ts' | grep -v '/api/v1'
git grep -nE "goto\(['\"\`]/(settings|users)|redirect\([0-9]+, *['\"\`]/(settings|users)" -- frontend/src
```

| Site | Cible | Suite |
|---|---|---|
| `routes/(app)/+layout.svelte:174, 190, 191, 196` | `/settings`, `/users`, `/settings/invoicing`, `/settings/email-templates` | menu : 91-1b ; ici, Q7 |
| `settings/+page.svelte:1148, 1270, 1283, 1307` | cartes | disparaissent avec la page |
| `components/invoices/InvoiceForm.svelte:1006` | `/settings/invoicing` (« Configurez les comptes de facturation », comptes créance et produit) | inchangé : l'adresse reste |
| `features/onboarding/OnboardingFinalizeScreen.svelte:89` | `/settings/invoicing` (remède d'un réglage de facturation) | adresse inchangée ; libellé `onboarding-finalize-remedy-link` (Q5) |
| `routes/(app)/accounts/+page.svelte:1018` | `/settings/invoicing` (« Modifier les paramètres de facturation », archivage d'un compte désigné) | ⚠️ **devient faux pour un compte TVA** : `designatedSettingLabel` (l. 463-488) couvre `vatPayable`, `vatRecoverable`, `vatDecompte` — le lien doit mener à `/settings/vat` quand les réglages en cause sont des comptes TVA (AC 9) |
| `features/dunning/FeeAccountMissingNotice.svelte:34` | `/settings/dunning` | adresse inchangée |
| `shared/utils/notify.ts:118` | `goto('/settings/fiscal-years')` | inchangé |

Aucune ancre (`#…`) ni paramètre d'adresse ne vise ces pages (`git grep -nE "/settings[a-z/-]*#|/users#"` : vide ; seul
`/settings/exchange-rates?date=` existe, hors des onglets).

### 9. Gardes et inventaires qui nomment ces fichiers ou ces chemins

- **G3-bis** `crates/kesh-i18n/src/loader.rs:1160-1240` (`les_chemins_cites_aux_catalogues_existent`) : tout texte
  « Paramètres → X » d'un catalogue doit commencer par le titre d'une **section de `/settings`**,
  `SECTIONS_PARAMETRES: [&str; 10]` (l. 1191-1202 : `settings-org-title`, `settings-accounting-title`,
  `settings-bank-title`, `settings-users-title`, `settings-books-lock-title`, `settings-api-keys-title`,
  `fiscal-year-title`, `vat-rates-title`, `email-templates-title`, `dunning-title`) ; « Administration → X » contre
  `ENTREES_ADMINISTRATION` (14 entrées du menu). La liste deviendra celle des **onglets**. ⚠️ Angle mort du garde : il
  ne contrôle que le **préfixe** (« Paramètres → Rappels débiteurs » passe contre un onglet « Rappels »).
- **G3** `loader.rs:1127-1158` : `invoice-default-revenue-account-unusable` doit contenir « nav-administration →
  nav-invoicing » (« Administration → Facturation ») dans les quatre locales (Q5).
- `frontend/src/lib/shared/i18n-keys.test.ts` : `sitesTotal`, familles ; l. 1546 `ANGLE_MORT_CLE_EN_COLONNE =
  'routes/(app)/settings/vat-rates/+page.svelte:63'` et l. 1672 nomment le fichier qui déménage.
- `components/ui/button/boutons-rouges-inventory.test.ts:201` nomme `routes/(app)/settings/email-templates/+page.svelte`.
- `shared/utils/local-date-guard.test.ts:481, 486` nomment `routes/(app)/users/+page.svelte`.
- `features/exchange-rates/exchange-rates-i18n.test.ts:30` balaie `src/routes/(app)/settings`.
- `scripts/lint-i18n-ownership.js` : une clé d'un fichier de `lib/features/<f>/` appartient à `<f>` ; les fichiers de
  `src/routes/` et de `lib/components/` ne sont pas contrôlés.

### 10. Tests qui visent ces pages

- **Unitaires** (déménagent avec leur page) : `settings/settings-page.test.ts` (1986 lignes, 20 `describe` : session,
  e-mail d'essai, comptes bancaires, verrou, adresse, conflits, multi-devises, cours de change, nom, textes longs,
  garde des sept hôtes), `settings/invoicing/settings-invoicing-page.test.ts`, `settings/vat-rates/vat-rates-page.test.ts`,
  `settings/dunning/dunning-page.test.ts` et `dunning-fee-account-page.test.ts`, `users/users-*.test.ts` (trois).
- **E2E** qui passent par ces adresses ou ces cartes (26 fichiers ; commande : `git grep -nE
  "['\"\`]/settings(/vat-rates|/invoicing|/dunning|/email-templates)?['\"\`?#]|['\"\`]/users['\"\`?#]|settings-(bank|api-keys|vat-rates|email-templates|dunning|exchange-rates)-manage-link|settings-books-lock|books-lock-"
  -- frontend/tests/e2e`) : `error-messages` (6), `company-contact-details` (6), `company-address` (5), `dunning` (4),
  `sidebar-navigation` (3), `settings-email-test` (3), `email-templates` (3), `company-name` (3), `vat-rates-form`,
  `users`, `settings-rounding-account`, `reminder-fees`, `reminder-batch-refus-pdf`, `montants-ambigus`,
  `invoice-settings-write-off-accounts`, `invoice-rounding-5-centimes`, `invoice-minimum-amount`,
  `company-name-header` (2 chacun), `supplier-internal-number`, `multi-currency`, `invoice-write-off`,
  `homepage-settings`, `dunning-roundtrip`, `accounts`, `account-links`, `account-links-k9` (1 chacun).
  `docs/ci.md:153` nomme `users.spec.ts` « `/users` ».

### 11. Manuel et documentation — inventaire par le symptôme

Le manuel n'a **pas de chapitre « Paramètres »** : la page est décrite par morceaux, dans les chapitres des fonctions,
et par « Gestion de votre compte » (U5, `utilisateur/gestion-de-votre-compte.tex:4-8`, qui énumère des cartes que la
story retire et dit « Administration → Facturation, réservé aux administrateurs »).

Commande (sur `origin/main`, manuels coupés), **99 lignes candidates** à trier une à une — résolue, ou sans objet
(nom commun, chemin du menu qui ne change pas) :

```sh
R='Paramètres|Administration\}? *(→|\$\\rightarrow\$) *\\?(emph|textbf)?\{?(Facturation|Utilisateurs|Modèles)|[Vv]errou de période|Taux de TVA|Modèles d.e-mail|Rappels débiteurs|keshpath\{/(settings|users)|texttt\{/(settings|users)|E-mail d.essai|section *\\?(emph|textbf)?\{?Session|[Cc]omptes (de )?TVA'
git grep -nE "$R" -- 'docs/manual/fr/*.tex' 'docs/manual/fr/**/*.tex' \
  | grep -vE 'installation.tex:469|sauvegarde-et-restauration.tex:(605|636)|configuration.tex:336'
```

(les trois lignes exclues parlent des « Paramètres » d'un NAS ou de LaTeX). Ventilation : `utilisateur/facturation.tex`
24, `administration/premier-demarrage.tex` 9, `utilisateur/plan-comptable.tex` 7, `administration/mise-a-jour-de-kesh.tex`
7 (historique des versions : **ne se réécrit pas**), `utilisateur/onboarding.tex` 6,
`utilisateur/comptabilite-multi-devises.tex` 6, `administration/securite.tex` 6, `utilisateur/premiers-pas.tex` 4,
`utilisateur/factures-fournisseurs-et-paiements.tex` 4, `utilisateur/ecritures-comptables.tex` 4,
`administration/conformite-legale-suisse.tex` 4, `utilisateur/reconciliation-bancaire.tex` 3,
`utilisateur/rapports-comptables.tex` 3, `utilisateur/lettrage-et-postes-ouverts.tex` 3,
`utilisateur/gestion-de-votre-compte.tex` 3, `utilisateur/comptes-bancaires.tex` 3,
`utilisateur/exports-de-souverainete.tex` 1, `utilisateur/carnet-d-adresses.tex` 1,
`utilisateur/bienvenue-dans-kesh.tex` 1 (= 99). Liste à la rédaction : `kesh-gate-logs/e91/91-1a/inventaire-manuel-court.txt`.

Sites qui deviennent **faux** quoi qu'on décide en Q5 (relevé, non exhaustif — la commande fait foi) :
`ecritures-comptables.tex:170` (« Dans Paramètres → Verrou de période » : le verrou part aux Exercices),
`ecritures-comptables.tex:162` (`\label{sec:verrou-periode}`, cible de renvois), `securite.tex:41` et `premiers-pas.tex:28`
(« Administration → Paramètres, section Session » → onglet Utilisateurs), `premier-demarrage.tex:120, 211-212` (« E-mail
d'essai » → onglet E-mails), `premier-demarrage.tex:333, 342` (réglages des rappels ; les modèles par niveau),
`comptabilite-multi-devises.tex:10, 98, 100` (section et **carte** Cours de change, capture `md-carte-cours-de-change.png`),
`premiers-pas.tex:45` (capture `md-reglage-multi-devises.png`, « section Comptabilité »), `facturation.tex:315, 343, 514`
(« section Organisation »), `facturation.tex:657` (« Paramètres → Modèles d'e-mail »), `facturation.tex:1017`
(« Paramètres → Rappels débiteurs », et la ligne R447 que la **90-3** ajoute au même chapitre),
`comptes-bancaires.tex:143, 194` (la liste des comptes dans *Paramètres*), `gestion-de-votre-compte.tex:4-8, 25`,
`bienvenue-dans-kesh.tex:20` (l'exemple « Paramètres → Utilisateurs »), et tout « Administration → Facturation » qui
désigne les **comptes TVA** (`onboarding`, `conformite-legale-suisse.tex:59`, `facturation.tex`, `plan-comptable.tex`).

**PDF** (`origin/main`, aplatis par `pdftotext … - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`) : manuel utilisateur —
« Administration → Facturation » ×35, « Administration → Paramètres » ×7, « Verrou de période » ×15, « Taux de TVA » ×3,
« Rappels débiteurs » ×2, « Paramètres → » vers Organisation, Clés, Modèles, Utilisateurs, Verrou ; manuel
d'administration — « Administration → Facturation » ×6, « Administration → Paramètres » ×3, « section Session » ×2,
« Rappels débiteurs » ×4, « Paramètres → E-mail d'essai » ×2 ; brochure : rien. Les PDF ne se commitent pas dans
l'epic : ils se régénèrent à la release, et se recontrôlent alors par la même commande.

**Autres documents** : `docs/api-external.md:57` (« Paramètres → Clés API », 91-1b), `docs/ci.md:153`
(`users.spec.ts` — `/users`). `README.md` et `website/` : rien. `docs/kesh-specifications.txt` (spécification
d'origine) : non réécrit.

**Catalogues** (`crates/kesh-i18n/locales/*/messages.ftl`) : **59 lignes fr-CH** portent un chemin « Paramètres → X » ou
« Administration → Facturation / Utilisateurs / Modèles » (refus du serveur, avis de l'écran), et leurs pendants dans
les trois autres locales (`kesh-gate-logs/e91/91-1a/i18n-chemins-fr.txt`). Ceux qui deviennent faux : « Paramètres →
Taux de TVA » (`vat-purchase-no-rates`, l. 429), « Paramètres → Exercices comptables » (l. 1357, 1377 : la carte
disparaît), « Paramètres → Rappels débiteurs » (l. 401, 4926, 4957-4959, si l'onglet s'appelle « Rappels »), et les
« Administration → Facturation » qui parlent des comptes TVA (`error-settlement-vat-payable-account-is-receivable`
l. 39, `vat-purchase-config-required` l. 428, `onboarding-done-todo-vat` l. 3710, `error-designated-account-wrong-type`
l. 377 quand `$setting` est un compte TVA).

## Recoupements

- **90-3 (Epic 90, revue close, gate en cours, pas dans `main`)** — diff frontend lu
  (`git diff origin/main...origin/story/90-3-rappels-frais-sans-compte -- frontend`) :
  - `settings/dunning/+page.svelte` : l. 180-186 (refus `DUNNING_FEE_ACCOUNT_REQUIRED` : le sélecteur revient au compte
    enregistré) et l. 350-353 (texte de l'avertissement). Le fichier **déménage** ici dans le groupe d'onglets : son
    contenu passe tel quel, **dans sa version 90-3**.
  - `dunning-fee-account-page.test.ts` (+14), `dunning-page.test.ts` (+17) : déménagent avec la page.
  - E2E `dunning.spec.ts` (fixture du compte des frais), `reminder-fees.spec.ts`, `montants-ambigus.spec.ts`,
    `helpers/api-fixtures.ts` : la 91-1a y change les adresses ou les sélecteurs de cartes, la 90-3 le montage.
  - Manuel : `administration/premier-demarrage.tex` (§ *Niveaux de rappel* et *Compte de produit des frais de rappel*,
    « Administration → Paramètres → Rappels débiteurs → Gérer ») et `utilisateur/facturation.tex` (ligne R447,
    « Paramètres → Rappels débiteurs »). Ces phrases neuves sont dans l'inventaire de cette story.
  - Catalogues : la 90-3 modifie `dunning-fee-account-warning` et ajoute `error-dunning-fee-account-required` dans les
    quatre locales ; à relire contre Q5 après fusion.
  - ⇒ La 91-1a part de la 90-3 fusionnée (fichier d'epic, § *Dépendances*) ; à défaut, le second arrivé résout.
- **91-1b** (même epic, part de la 91-1a fusionnée) : menu final, Intégrations (Clés API), droits de lecture A3 et A4,
  #1883 à #1887. Partage de frontière proposé en Q3, Q4 et Q7.
- **91-3** (sortie vers la v0.26.0) : corrige des écrans que la 91-1a déplace (société, verrou de période) ; sa fiche
  relira les lignes après la 91-1a.
- **Contributeur, Epics 81 à 88 (TVA)** : la 91-1a crée l'onglet TVA (`/settings/vat`) où ses réglages prendront place,
  et y **déplace** la section « Comptes TVA » de `settings/invoicing` et la page `settings/vat-rates` (annoncé à son agent
  le 2026-12-04). L'adresse `/settings/vat-rates` reste servie par redirection.
- **Epic 77** : pas de chapitre « Paramètres » aujourd'hui (Q6) ; toute phrase écrite suit `docs/manual/guide-de-redaction.md`.
- **Epic 89** et **Epic 70** : aucun fichier commun.

## Questions au Project Lead

Les choix d'organisation lui reviennent. Chacun porte une recommandation ; la fiche est écrite **avec les
recommandations**, et se reprend si une réponse diffère.

**Tranchées par Guy le 2026-12-05** : Q1 à Q7 approuvées selon la recommandation, avec deux précisions.
- **Q1** : l'ordre des onglets pourra être réorganisé plus tard (« on réorganisera si jamais ») ; il ne se fige
  nulle part ailleurs qu'en un seul tableau de définition des onglets.
- **Q2** : chaque onglet garde son adresse, **mais on ne doit pas avoir l'impression de changer de page**. Exigences
  qui en découlent (à porter aux AC et à la recette) : navigation côté client de SvelteKit, jamais un rechargement
  complet ; en-tête de page (titre, description), barre d'onglets et menu latéral **restent en place** sans
  clignotement, rendus par un `+layout.svelte` commun à `/settings/**` ; seul le contenu sous la barre change ; la
  position de défilement de la barre ne saute pas ; le focus va au contenu de l'onglet ouvert ; aucun écran de
  chargement plein. Un test E2E vérifie que l'en-tête et la barre sont le **même** nœud du DOM avant et après le
  changement d'onglet (pas de remontage).

- **Q1 — Noms et ordre des onglets.** Recommandation : ceux du plan approuvé, dans cet ordre — **Organisation,
  Comptabilité, TVA, Facturation, Rappels, E-mails, Utilisateurs** —, aux adresses `/settings/organization`,
  `/settings/accounting`, `/settings/vat`, `/settings/invoicing`, `/settings/dunning`, `/settings/email-templates`,
  `/settings/users`. « Rappels » plutôt que « Rappels débiteurs » (l'onglet est sous *Paramètres* : « Paramètres →
  Rappels » ne se confond pas avec l'écran d'envoi « Rappels » du menu, R-05 de l'audit) ; « E-mails » plutôt que
  « Modèles d'e-mail » (l'onglet porte aussi l'e-mail d'essai). Variante : garder « Rappels débiteurs » et « Modèles
  d'e-mail », ce qui épargne la réécriture de ces deux noms dans les catalogues et le manuel.
- **Q2 — La forme du composant d'onglets, et #1248.** Tous les onglets de la tranche 1 ont **une adresse propre** (les
  sept de *Paramètres* ici ; *Intégrations* et *Sauvegarde et restauration* à la 91-1b gardent leurs adresses). Un
  onglet qui change d'adresse est une **navigation**, non un panneau de la même page. Recommandation : un composant
  `NavTabs` (`components/ui/nav-tabs/`) qui rend une **navigation** — `<nav aria-label="…">`, une liste de liens,
  `aria-current="page"` sur l'onglet de la page — et non le motif ARIA `tablist`/`tab`/`tabpanel`, fait pour des
  panneaux d'une même page. Clavier : Tab de lien en lien, Entrée pour ouvrir ; pas de flèches (un lien qui
  naviguerait au déplacement des flèches ferait perdre la saisie). Filtre par rôle (`visible`). L'avertissement de
  saisie non enregistrée vient de la garde existante (point 6). **#1248 se ferme avec la PR de la 91-1a** : ses
  exigences tiennent (accessibilité, onglet porté par l'adresse, un bouton Enregistrer par onglet, avertissement,
  filtre par rôle), sous la forme de la navigation ; la variante « panneaux d'une page, `?onglet=` » qu'elle décrivait
  n'a pas d'appelant dans la tranche 1, et s'ouvrira en issue le jour où une fiche à onglets sans adresse la demandera
  (I-01, fiche de facture). **Le commentaire de #1248 qui la dit livrée par la 50-5 est faux** (point 5) : à rectifier
  sur l'issue par l'orchestrateur. Variante : le motif `tablist` sur des liens, avec flèches (activation manuelle).
- **Q3 — Qui voit quel onglet, dans la 91-1a.** Recommandation : la 91-1a ne change **aucun droit** ; un onglet se
  montre aux rôles qui ouvrent sa page aujourd'hui, et la 91-1b élargit la lecture (décision A3). Donc : Organisation et
  Comptabilité, tous les rôles ; TVA, Facturation, Rappels, E-mails et Utilisateurs, l'Administrateur seul (TVA, Rappels
  et Utilisateurs renvoient aujourd'hui les autres rôles à l'accueil ; Facturation et E-mails leur disent « Accès réservé
  aux administrateurs »). Conséquence : **#1884** (cartes Utilisateurs, Taux de TVA et Rappels montrées à tous) est
  **corrigée par la 91-1a**, puisque ces cartes disparaissent et que leurs onglets ne se montrent qu'à qui peut les
  ouvrir : elle passe de la 91-1b à la 91-1a (le fichier d'epic le prévoit : « si l'une des issues #1883 à #1887 porte
  sur une page que la 91-1a déplace »). Entre les deux stories, sur la branche d'epic seulement, le Comptable ne voit
  plus les comptes TVA (aujourd'hui lisibles sur `/settings/invoicing`, qui leur dit pourtant « Accès réservé ») ; la
  91-1b les lui rouvre dans la même release.
- **Q4 — La carte Clés API, d'ici la 91-1b.** `/settings/api-keys` n'a pas d'entrée de menu : la carte de *Paramètres*
  est son seul chemin, et *Intégrations* n'existe qu'à la 91-1b. Recommandation : la carte reste, **en bas de l'onglet
  Organisation**, montrée au Comptable et à l'Administrateur seulement (rôles de la page, `gestion-de-votre-compte.tex:25`) ;
  la 91-1b la retire en créant *Intégrations*. Variante : la 91-1a crée déjà l'entrée de menu (fichier de la 91-1b).
- **Q5 — Jusqu'où réécrire les chemins dans les textes.** Recommandation : la 91-1a réécrit **tout texte qui désigne un
  lieu devenu onglet de Paramètres**, au format « Paramètres → *onglet* », y compris les « Administration →
  Facturation », « Administration → Utilisateurs » et « Administration → Modèles d'e-mail » qui sont encore valides
  pendant la 91-1a mais que la 91-1b rendra faux en retirant ces entrées du menu (« ne jamais déplacer deux fois la même
  chose ») : catalogues (59 lignes fr-CH et leurs pendants), manuel (inventaire du point 11), G3 et G3-bis. La 91-1b
  n'a plus alors que les chemins du menu qui ne vont pas dans *Paramètres*. Variante minimale : ne réécrire que ce que la
  91-1a rend faux (verrou, session, e-mail d'essai, taux et comptes TVA, exercices, cartes) — et la 91-1b reprend les
  mêmes fichiers pour le reste.
- **Q6 — Où le manuel décrit *Paramètres*.** Recommandation : un **chapitre neuf « Paramètres »** au manuel utilisateur
  (`chapitres/utilisateur/parametres.tex`, `\input` après *Gestion de votre compte* dans `user-manual.tex`), écrit selon
  le guide de rédaction de l'Epic 77 : un onglet par section, **qui le voit, qui le modifie**, ce qu'il contient, le
  bouton Enregistrer de chaque onglet ; *Gestion de votre compte* (U5) perd son énumération de cartes et renvoie au
  chapitre neuf. Le chapitre se déclare « réécrit » dans la note de tête du manuel (règle de l'Epic 77), et la 77-4
  (U4, U5) s'y appuie. Les gardes de `textes_coherents.rs` dérivent la liste des chapitres des `\input` (77-0) : ajouter
  le chapitre ne demande pas de toucher `manuels_fr()`, mais le jeton du dernier chapitre ne change pas (le chapitre neuf
  n'est pas le dernier). Variante : réécrire U5 en « Paramètres et compte », sans fichier neuf.
- **Q7 — Le groupe du menu à l'arrivée sur un onglet.** Avec `findGroupKeyForPath` en égalité stricte (point 7), le
  groupe Administration ne s'ouvre pas sur quatre des sept onglets. Recommandation : la 91-1a touche
  `+layout.svelte` en deux points seulement — `nav-users` mène à `/settings/users`, et une adresse d'onglet de
  *Paramètres* (liste exportée par la définition des onglets) se rattache à l'entrée `nav-settings` —, le reste du menu
  restant à la 91-1b. Variante : laisser le layout à la 91-1b (repérage I-14 de la tranche 2), au prix d'un groupe qui
  ne s'ouvre pas pendant l'intervalle.

## Décisions de la fiche (sous réserve des réponses)

- **D1 — Un groupe de routes, sans changer les adresses gardées.** `routes/(app)/settings/(onglets)/` porte un
  `+layout.svelte` (titre, liste des onglets, emplacement de la page) et sept dossiers : `organization/`,
  `accounting/`, `vat/`, `invoicing/`, `dunning/`, `email-templates/`, `users/`. `invoicing/`, `dunning/` et
  `email-templates/` y **déménagent** (`git mv`, contenu repris, adresses inchangées) ; `vat/` reprend la page
  `vat-rates/` ; `users/` reprend `routes/(app)/users/`. Les pages de travail **restent hors du groupe**, à leur adresse
  et sans onglets : `fiscal-years/`, `opening-balances/`, `projects/`, `exchange-rates/`, `api-keys/`.
- **D2 — Redirections.** `/settings` → `/settings/organization` ; `/settings/vat-rates` → `/settings/vat` ; `/users` →
  `/settings/users`. Chaque ancienne adresse garde un `+page.ts` (`ssr = false`) dont le `load` lève
  `redirect(301, cible + url.search)`, sans condition de rôle (la page cible garde sa propre garde). L'ancien
  `+page.svelte` est retiré. *Motif* : favoris, liens des PDF publiés du manuel, et l'entrée de menu `/users` tant que
  la 91-1b ne l'a pas changée. *Écartée* : redirection côté serveur (Axum sert `index.html` à toute adresse inconnue).
- **D3 — Le composant `NavTabs`** (forme de Q2), dans `components/ui/nav-tabs/` (`nav-tabs.svelte`, `index.ts`), sans
  texte propre (le libellé de chaque onglet et le nom accessible de la navigation sont passés par l'appelant) :
  - propriétés : `label` (nom accessible), `tabs: { href: string; label: string; visible?: boolean }[]`,
    `orientation: 'vertical' | 'horizontal'` (défaut `vertical`), `idPrefix` pour les `data-testid`
    (`<idPrefix>-tab-<segment>`) ;
  - l'onglet courant : celui dont `href` est **le plus long préfixe** de `page.url.pathname` (`$app/state`), dérivé,
    jamais lu une seule fois au montage ; `aria-current="page"` sur lui seul ;
  - un onglet `visible: false` ne se rend pas ; aucun onglet visible : rien ne se rend ;
  - **étroit** (moins que `md`) : la liste passe au-dessus du contenu, en une ligne qui défile horizontalement, sans
    retour à la ligne (le défaut des onglets de *Rapports*) ;
  - jetons du thème seulement (contrôle `components/ui/jetons-non-definis.test.ts`).
- **D4 — Les onglets se définissent une fois.** Un module `routes/(app)/settings/(onglets)/onglets.ts` exporte la liste
  (adresse, clé i18n, rôles qui voient) ; le layout la rend, et Q7 la lit pour le menu. Aucune autre liste des onglets
  n'est écrite à la main (DRY ; G3-bis recopie les titres, angle mort déjà déclaré par son commentaire).
- **D5 — Titres.** Le layout porte le seul `<h1>` « Paramètres » ; chaque onglet ouvre par un `<h2>` à son nom, et ses
  sections descendent d'un niveau (`<h2>` → `<h3>`), `data-testid` inchangés. `<title>` : « *Onglet* — Paramètres - Kesh ».
  Le titre « Paramètres — Facturation » (`settings-invoicing-title`) disparaît de l'écran ; « Utilisateurs », écrit en
  dur dans `users/+page.svelte:297`, passe par une clé i18n (LOW corrigé dans la story).
- **D6 — Contenu de chaque onglet.**

  | Onglet | Vient de | Contenu |
  |---|---|---|
  | Organisation | `/settings` P1 (+ P4 si Q4) | les quatre blocs de la société, leurs conflits et leur garde ; (Q4) la carte Clés API, Comptable et Admin |
  | Comptabilité | `/settings` P2, P9 | langue comptable ; `CurrencySettingsSection` ; la carte Cours de change si multi-devises (lien gardé) |
  | TVA | `/settings/vat-rates` ; section « Comptes TVA » de `/settings/invoicing` | la liste et le formulaire des taux, tels quels ; les trois comptes TVA, leur propre bouton Enregistrer (AC 6) |
  | Facturation | `/settings/invoicing` sans les Comptes TVA | les six autres sections, un formulaire, un bouton |
  | Rappels | `/settings/dunning` (version 90-3) | période de grâce, compte des frais, niveaux ; un renvoi vers l'onglet E-mails pour les textes de rappel (A2, point 3) |
  | E-mails | `/settings/email-templates` ; `/settings` P12 | les modèles (facture et rappels par niveau, onglets de langue inchangés) ; `EmailTestSection` (Admin) |
  | Utilisateurs | `/users` ; `/settings` P6 | la liste et les formulaires des utilisateurs ; `SessionIdleSection` |

  **Disparaissent** : P3 (Comptes bancaires, doublon), P8 (Exercices, doublon), les cartes P5, P10, P11, P13 (devenues
  onglets). **Déménage hors de Paramètres** : P7, le verrou de période, en tête de la page *Exercices comptables*
  (`/settings/fiscal-years`, I-08), **à l'identique** (mêmes rôles, mêmes bornes, mêmes refus).
- **D7 — Une machinerie de la société, partagée.** Organisation, Comptabilité et le verrou (sur *Exercices*) lisent et
  adoptent la société par la même logique (`fetchCompanyCurrent`, `adoptCompany` par version puis séquence,
  `companyIdentity.set`) : elle sort de `settings/+page.svelte` dans un module de `features/settings/` (par exemple
  `company-state.svelte.ts`), au lieu d'être recopiée trois fois. Le verrou devient un composant
  `features/settings/BooksLockSection.svelte` (ses clés `settings-books-lock-*` restent à `settings`, conformes au lint
  d'ownership) avec sa garde de sortie propre (`booksLockDirty`).
- **D8 — Chaque onglet garde sa saisie.** Chaque onglet qui a une saisie pose `guardUnsavedChanges` sur ce qui est le
  sien (Organisation : les quatre blocs ; TVA : les comptes, et le formulaire des taux s'il en a une ; Facturation : son
  formulaire ; Rappels, E-mails, Utilisateurs : ce qu'ils gardent aujourd'hui, à recenser au développement). Quitter un
  onglet sale, par un autre onglet, le menu ou *Retour*, ouvre le dialogue existant.

## Critères d'acceptation

1. **Sept onglets, sept adresses.** `/settings/organization`, `/settings/accounting`, `/settings/vat`,
   `/settings/invoicing`, `/settings/dunning`, `/settings/email-templates` et `/settings/users` s'ouvrent chacun sur son
   onglet, sous le titre « Paramètres » et la liste des onglets ; l'onglet de la page porte `aria-current="page"` ;
   recharger la page ou suivre un lien profond mène au même onglet. (Noms et ordre : Q1.)
2. **Redirections.** `/settings`, `/settings/vat-rates` et `/users` mènent respectivement à `/settings/organization`,
   `/settings/vat` et `/settings/users`, paramètres d'adresse conservés ; *Retour* depuis l'onglet atteint ne ramène pas
   en boucle sur la redirection (comportement de l'historique constaté en E2E, et écrit au Dev Agent Record).
3. **Composant `NavTabs`** (Q2) : navigation nommée (`<nav aria-label>`), liens atteignables au clavier dans l'ordre,
   onglet courant marqué `aria-current="page"` par le plus long préfixe, onglets filtrés par rôle, rien de rendu sans
   onglet visible, présentation verticale et repli horizontal défilant à faible largeur ; aucun texte propre ; jetons du
   thème seulement. Aucune violation axe sur chaque onglet (comme `dunning.spec.ts`).
4. **Visibilité par rôle** (Q3) : Organisation et Comptabilité pour tous les rôles ; TVA, Facturation, Rappels, E-mails
   et Utilisateurs pour l'Administrateur seul ; un Comptable ou une Consultation qui tape l'adresse d'un onglet qu'il ne
   voit pas a le comportement d'aujourd'hui de cette page (accueil, ou « Accès réservé aux administrateurs »). Aucune
   carte ni aucun onglet ne mène un rôle à une page qui le renvoie à l'accueil (#1884).
5. **Contenu** conforme à D6 ; **aucun réglage perdu** : chaque champ, bouton, avis et refus de l'ancienne page et des
   sous-pages se retrouve dans un onglet (ou sur *Exercices* pour le verrou), avec le même comportement et les mêmes
   `data-testid` ; les cartes P3, P5, P8, P10, P11, P13 n'existent plus ; la carte Clés API est où Q4 la place.
6. **Les comptes TVA ne s'effacent pas.** L'onglet TVA enregistre les trois comptes TVA par `PUT
   /api/v1/company/invoice-settings` en renvoyant **toutes les autres valeurs telles que lues** et la version ;
   l'onglet Facturation renvoie les trois comptes TVA **tels que lus**, jamais `null` par omission. Un enregistrement de
   l'un ne change aucune valeur de l'autre (test qui rougit par mutation : retirer un compte TVA du corps envoyé par
   Facturation). Un `409 OPTIMISTIC_LOCK_CONFLICT` sur l'un ou l'autre relit et recharge, comme aujourd'hui.
7. **Le verrou de période** s'affiche en tête de *Exercices comptables*, avec les mêmes rôles, bornes (`maxLockDate`,
   veille du jour de Zurich), refus, motif obligatoire et garde de sortie qu'aujourd'hui ; il n'est plus dans
   *Paramètres*.
8. **Saisie non enregistrée** : dans chaque onglet qui a une saisie, changer d'onglet, suivre le menu ou *Retour* avec
   une modification non enregistrée ouvre le dialogue existant ; *Quitter sans enregistrer* mène à l'onglet demandé.
9. **Liens internes** : l'ensemble clos du point 8 est résolu — en particulier le lien d'archivage d'un compte désigné
   (`accounts/+page.svelte:1018`) mène à `/settings/vat` quand les réglages en cause ne sont que des comptes TVA, à
   `/settings/invoicing` sinon (aux deux s'ils sont mêlés).
10. **Textes** (Q5) : aucun catalogue (quatre locales), aucun repli Svelte et aucune page du manuel ne cite un lieu qui
    n'existe plus après la story (« Paramètres → Taux de TVA / Exercices comptables / Verrou de période / Session /
    E-mail d'essai / Comptes bancaires », carte Cours de change…) ; G3-bis contrôle « Paramètres → X » contre les titres
    **des onglets** ; G3 et G3-bis sont verts ; `settings-dunning-link` et toute phrase qui promet des textes d'e-mail dans
    l'écran des rappels disparaissent.
11. **Manuel** (Q6) : *Paramètres* est décrit onglet par onglet, avec **qui voit et qui modifie chaque onglet**, le
    bouton Enregistrer par onglet, l'avertissement au changement d'onglet, les trois redirections et le déplacement du
    verrou vers *Exercices comptables* (règle « toute règle visible s'écrit au manuel ») ; les sites du point 11 sont
    triés un à un (résolu ou sans objet), l'annexe « Ce qui a changé » n'est pas réécrite au corps ; aucun PDF commité.
12. **Aucune régression** : tous les tests unitaires existants des pages déménagées passent, déplacés avec elles et
    adaptés aux seuls chemins et titres ; les 26 E2E du point 10 passent sur les nouvelles adresses ; les inventaires du
    point 9 nomment les nouveaux chemins.
13. **Recette visuelle** : une capture par onglet (Administrateur, base de démonstration, thème clair, 1440 px), la
    liste des onglets vue par un Comptable et par une Consultation, une capture à faible largeur (375 px), la page
    *Exercices comptables* avec le verrou, et le dialogue de saisie non enregistrée au changement d'onglet ; dans
    `kesh-gate-logs/e91/91-1a/captures/`, jointes au Dev Agent Record et au prompt de la revue de code.

## Tâches

- [ ] **T0 — Recontrôles** (AC tous) : l'epic a repris `main` (77-0) et la 90-3 est fusionnée ; relire les lignes citées
  au § *Ce qui se lit au code* sur la tête de la branche ; reprendre les commandes des points 8, 9, 10 et 11 et noter
  l'écart avec la fiche. Réponses du Project Lead à Q1-Q7 portées à la fiche.
- [ ] **T1 — Tests rouges** (AC 1-4, 6, 9) : `NavTabs` (courant par plus long préfixe, `aria-current`, filtre, rien sans
  onglet visible) ; les trois redirections (`load` lève `redirect(301, …)`, requête gardée) ; la préservation des
  comptes TVA (mutation de l'AC 6) ; le lien d'archivage d'un compte TVA ; G3-bis contre les onglets.
- [ ] **T2 — Composant `NavTabs`** (AC 3) et sa liste d'onglets (D3, D4).
- [ ] **T3 — Machinerie de la société partagée et `BooksLockSection`** (D7) ; le verrou en tête de *Exercices* (AC 7).
- [ ] **T4 — Groupe `(onglets)`** : layout ; Organisation et Comptabilité extraites de `settings/+page.svelte` ;
  déménagement (`git mv`) de `invoicing/`, `dunning/`, `email-templates/`, `vat-rates/` → `vat/`, `users/` → `settings/(onglets)/users/` ;
  `EmailTestSection` dans E-mails, `SessionIdleSection` dans Utilisateurs ; carte Clés API (Q4) ; renvoi Rappels → E-mails ;
  titres (D5) ; gardes de sortie par onglet (D8).
- [ ] **T5 — Comptes TVA dans l'onglet TVA** (AC 6) : formulaire et bouton propres ; corps complet ; 409.
- [ ] **T6 — Redirections** (D2, AC 2) ; anciens `+page.svelte` retirés.
- [ ] **T7 — Liens internes** (AC 9) et, si Q7, les deux retouches de `+layout.svelte`.
- [ ] **T8 — i18n** (AC 10) : clés des onglets et du nom de la navigation (quatre locales) ; chemins réécrits selon Q5 ;
  G3 et G3-bis ; `sitesTotal` et familles de `i18n-keys.test.ts` recomptés depuis la source ; `lint-i18n-ownership`.
- [ ] **T9 — Tests déménagés et E2E** (AC 12) : découper `settings-page.test.ts` par onglet sans perdre un `it` (compte
  avant et après, écrit au Dev Agent Record) ; adapter les 26 E2E ; inventaires du point 9 ; `docs/ci.md:153` ; une spec
  E2E neuve `settings-tabs.spec.ts` (chaque adresse, lien profond, redirections, visibilité par rôle, garde au changement
  d'onglet, axe sur chaque onglet).
- [ ] **T10 — Manuel** (AC 11, Q6) : chapitre *Paramètres* selon le guide de l'Epic 77 ; tri des 99 lignes candidates
  du point 11 ; captures du manuel qui montrent une carte retirée (`md-carte-cours-de-change.png`) reprises ou retirées ;
  propagation par grep du symptôme sur tout le dépôt (code, fiches, catalogues, replis Svelte, manuels) avant chaque
  passe ; aucun PDF commité.
- [ ] **T11 — Recette visuelle** (AC 13).
- [ ] **T12 — Gates** : ceux de `CLAUDE.md` (§ *Test Locally First*) — frontend complet (`check`, `lint-i18n-ownership`,
  `test:unit`, `build`), backend (`kesh-i18n` et `textes_coherents` touchés), E2E complet au dernier commit de code.

## Dev Notes

- **Aucune migration, aucune route serveur, aucun droit changé** : la story est du frontend, des catalogues et du manuel,
  plus les tests Rust de `kesh-i18n` (G3, G3-bis) et, si la liste des chapitres change, rien d'autre dans `kesh-api`
  (dérivation des `\input`, 77-0).
- **Le risque de données** est l'AC 6 et lui seul : la forme du corps de `PUT /company/invoice-settings` (point 4). Le
  test doit **lire le corps envoyé** (simulation de `updateInvoiceSettings`), non le seul appel.
- **SvelteKit** : un groupe `(nom)` n'entre pas dans l'adresse ; son `+layout.svelte` enveloppe les sept pages ; les
  dossiers hors du groupe (`fiscal-years/`…) n'en héritent pas. Le `+layout.ts` de `(app)` (auth, onboarding) reste
  au-dessus. `ssr = false` partout (adaptateur statique, `fallback: 'index.html'`). Les gardes d'écran restent dans le
  `+page.ts` de chaque onglet qui en a une (pas de garde dans le layout : elle ferait taire les onglets ouverts à tous).
- **`$app/state`** (`page.url`) pour l'onglet courant : dérivé, jamais lu une fois au montage (motif de
  `reports/+page.svelte:553-566`) ; les tests simulent `$app/state` par un objet littéral (usage du dépôt).
- **Lint d'ownership** : un composant déplacé dans `lib/features/<f>/` doit n'employer que des clés de `<f>` ; les
  Comptes TVA (`invoices-settings-vat-*`) restent donc dans la page `vat/` (route, non contrôlée) plutôt que dans
  `features/vat-rates/`.
- **Pages ouvertes pendant la mise à jour** : un onglet resté ouvert sur l'ancienne page `/settings/invoicing` (avant la
  mise à jour) envoie encore les comptes TVA : rien ne s'efface. Aucun contrat d'API ne change.
- **Les cas rares s'écrivent** (`CLAUDE.md`) : deux administrateurs qui enregistrent en même temps Facturation et TVA
  se voient opposer le 409 existant ; rien de plus à coder.
- **Tests** : unitaires pour `NavTabs`, les redirections, la préservation des comptes TVA, le lien d'archivage ;
  E2E pour le parcours ; mutations à écrire au Dev Agent Record (au moins : comptes TVA omis, `aria-current` sur le
  mauvais onglet, filtre par rôle retiré).

### Modules (règle de splitting)

Code de production touché, sous les recommandations : `components/ui` (`NavTabs`), `features/settings` (machinerie
partagée, `BooksLockSection`), les routes de `(app)` (`settings`, `users`, `fiscal-years`, `accounts`, et
`+layout.svelte` si Q7), `kesh-i18n` (catalogues et gardes G3, G3-bis). `features/onboarding` n'est touché que si Q5
change le **repli** de `onboarding-finalize-remedy-link`. Soit **quatre à cinq modules** selon Q5 et Q7, dans la borne
de cinq ; **signal déclaré au Project Lead** : si Q5 et Q7 prennent la recommandation et que le repli de l'onboarding
change, la story touche cinq modules, à la borne. Les fichiers de test, la fiche et le manuel ne comptent pas.

### Recette visuelle

Base de démonstration jetable (jamais le NAS), thème clair, backend lancé **depuis le worktree** (les catalogues se
lisent relativement au répertoire courant : piège rencontré à la 90-3). Captures : sept onglets (Admin), liste des
onglets (Comptable, Consultation), 375 px, *Exercices* avec le verrou, dialogue de saisie non enregistrée.

## Notes de version

- *Paramètres* se range en sept onglets — Organisation, Comptabilité, TVA, Facturation, Rappels, E-mails, Utilisateurs —,
  chacun à sa propre adresse. Les comptes TVA quittent la page *Facturation* pour l'onglet *TVA*, avec les taux. Le
  verrou de période se règle désormais sur la page *Exercices comptables*. Les anciennes adresses `/settings`,
  `/settings/vat-rates` et `/users` mènent au bon onglet. (Noms définitifs selon Q1.)

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — **Réponses de Guy** : Q1 à Q7 approuvées ; Q1 « on réorganisera si jamais » (ordre dans un seul tableau) ; Q2 « on ne doit pas avoir l'impression de changer de page » (layout commun, navigation côté client, en-tête et barre non remontés, test E2E). À reporter aux AC à la validation.

- 2026-12-05 — Fiche rédigée (Opus 5.5, `bmad-create-story`), statut `drafted`. Constats qui changent le périmètre
  annoncé : (1) **aucun composant d'onglets n'existe** — le commentaire de #1248 qui le dit livré par la 50-5 est faux
  (branche 50-5 : fiche seule, jamais développée) ; la 91-1a le livre ; (2) la décision **A2 est déjà tenue par le
  code** (les textes de rappel par niveau sont dans *Modèles d'e-mail*) : il ne reste qu'un renvoi, et une promesse
  fausse à retirer (carte des rappels, manuel d'administration) ; (3) séparer les comptes TVA de *Facturation* peut
  **effacer** les comptes TVA désignés (champs non préservés du `PUT`) : AC 6 ; (4) **#1884** passe de la 91-1b à la
  91-1a (Q3). Sept questions au Project Lead (Q1-Q7). Validation différée jusqu'à l'entrée de l'Epic 90 dans `main`.

- 2026-12-06 — **Découpée** en 91-1a1 et 91-1a2 (décision de Guy du 2026-12-06), statut `split`. Les réponses Q1 à Q7 se répartissent entre les deux fiches.
- 2026-12-06 — La 91-1a2 est **sortie vers l'Epic 97** et devenue la **97-1** (`97-1-onglets-rappels-et-tva.md`, issue #1937 ; décision de Guy, Q10 de la 91-1a1) ; #1252 est livrée entière par la 91-1a1. Fiche en archive, non réécrite.
