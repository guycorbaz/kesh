# Story 80-1b : la fiche de bail (écran et chapitre)

Status: done

*Validée le 2026-12-06 (P1 à P4) sur une base antérieure ; **réalignée le 2026-12-10 sur `epic/80-baux-loyers` (80-1a close, `main` v0.26.0 repris) : une boucle de validation neuve s'ouvre (P1)** et le développement attend sa clôture (voir le Change Log). Q-1, Q-2 et Q-3 sont tranchées par Guy le 2026-12-05 : une entrée « Factures récurrentes », la première ligne de l'historique suit la date d'entrée, le locataire est modifiable par le `PUT`.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (versant loyers ; elle reste
ouverte après l'epic). Commits : `refs #223`. Release visée : **v0.27.0** (numéro provisoire jusqu'au tag ; la v0.26.0 est
publiée). Née le 2026-12-05 de la **coupe de la 80-1a**, accordée par Guy après le second recyclage de sa validation (P3,
P4). Elle reprend l'écran (ancienne T6), le chapitre « Factures récurrentes » (ancienne T7), la mutation M15 et la
recette visuelle (ancienne T8) de la fiche 80-1a.

## Dépend de

- **80-1a** (`80-1a-fiche-de-bail.md`, **close le 2026-12-10**, gate complet vert sur la tête `fc91e5cf3`, fusionnée dans
  `epic/80-baux-loyers` par `b664c3f23`) : routes `/api/v1/leases`, codes `LEASE_*` et leurs `details`, clés d'erreur et
  d'audit des quatre catalogues, protection du compte du loyer (F18). **Les décisions F1 à F18 de la 80-1a font foi ici** ;
  cette fiche ne les répète pas, elle les cite. Livré, relevé au code le 2026-12-10 (`crates/kesh-api/src/routes/leases.rs`,
  `docs/api-external.md` § *Fiches de bail*, `crates/kesh-i18n/locales/fr-CH/messages.ftl` l. 289-311) :
  - **seize** codes `LEASE_*` (la fiche en comptait dix-sept avant que `LEASE_TENANT_IMMUTABLE` ne soit retiré) :
    `LEASE_FIELD_INVALID`, `LEASE_END_BEFORE_START`, `LEASE_FIXED_TERM_WITHOUT_END`, `LEASE_RENTS_EMPTY`,
    `LEASE_RENTS_TOO_MANY`, `LEASE_FIRST_RENT_NOT_AT_START`, `LEASE_RENT_DATE_DUPLICATE`, `LEASE_RENT_AFTER_END`,
    `LEASE_AMOUNT_INVALID`, `LEASE_DEPOSIT_INCONSISTENT`, `LEASE_TENANT_INVALID`, `LEASE_TENANT_ARCHIVED`,
    `LEASE_VAT_RATE_INVALID`, `LEASE_ACCOUNT_INVALID`, `LEASE_ARCHIVED`, `LEASE_NOT_ARCHIVED` ; une fiche absente ou d'une
    autre société rend `404 NOT_FOUND` ;
  - **22 clés** `error-lease-*` par locale (15 simples, 7 de raison pour `LEASE_ACCOUNT_INVALID`), plus deux clés de F18
    (`error-account-parent-designated-lease`, `error-account-reactivate-parent-designated-lease`) et les énumérations de
    `error-account-currency-in-use` et `error-fx-account-revenue-account` (la fiche annonçait « 23 clés » : recompté) ;
  - `GET /leases` rend **`{ items, total, limit, offset }`** : `total` existe, l'avis « 100 fiches » se fonde sur lui.
    Paramètres : `includeArchived`, `search` (au plus 100 caractères), `limit` de 1 à 100 (20 par défaut), `offset`.
    Chaque élément porte `contact { id, name }`, `objectLabel`, `startDate`, `endDate`, `state` (`upcoming`, `current`,
    `ended`, `archived`), `currentRent` (`null` avant l'entrée seulement), `rentAccountId`, `vatRate` (chaîne), `createdAt`,
    `active`, `version` ;
  - **`GET /leases/{id}` porte `contact { id, name }`** (levé : le T0 de l'ancienne fiche demandait de le relever) : le nom
    du locataire présélectionné se lit sur la fiche, **mais** le `ContactPicker` attend un `ContactResponse` entier
    (`selected: ContactResponse | null`, `ContactPicker.svelte` l. 26) : en modification, l'écran lit le contact par
    `getContact(id)` (`contacts.api.ts` l. 38), archivé compris (à vérifier à T0 : la route ne doit pas refuser un archivé) ;
  - les montants et le taux de TVA voyagent en **chaînes** ; le `PUT` remplace la fiche et tout son historique ; le
    **taux de TVA se contrôle à chaque `PUT`**, même inchangé (décision de Guy du 2026-12-06).
- **Socle de l'interface (Epic 98, publié en v0.26.0, dans la branche de l'epic)** : voir § *Le socle employé*.
- **Branche propre** : `story/80-1b-fiche-de-bail-ecran`, créée le 2026-12-10 de `origin/epic/80-baux-loyers`
  (`23f771214`). Le menu de l'Epic 91 n'est **pas** dans `main` (il vient après la TVA) : l'entrée se place dans le menu à
  trois groupes en place.

## Story

En tant que bailleur qui tient ses livres dans Kesh,
je veux voir, créer, modifier, archiver et réactiver mes fiches de bail depuis un écran, et trouver leurs règles au
manuel,
afin de saisir mes baux une fois, puis de laisser le lot du mois (80-2a) préparer les factures de loyer.

## Modules touchés (règle de splitting préventif)

**Deux** : `frontend/…/leases` (domaine neuf : liste, fiche, menu) et `kesh-i18n` (clés `leases-…` de l'écran, quatre
locales). Le manuel n'est pas un module. Ne comptent pas : les pages de `routes/(app)/leases/` et le menu
(`routes/(app)/+layout.svelte`), qui ne sont pas un domaine (même lecture que la 80-1a pour la page d'export) ; les tests
d'inventaire (`i18n-keys.test.ts` et `features/accounts/account-autocomplete-retry-inventory.test.ts`, dont la sonde positive
se met à jour : voir le tableau du socle). **Employés tels quels, sans modification** : `ContactPicker`, `AccountAutocomplete`,
`AccountInfo`, `distinctVatRates`, `getVatRates`, `product-helpers.classifyPriceInput` (couplage transverse assumé, comme
celui de `ContactPicker` avec `account-autocomplete-classes`) et les composants du socle (§ ci-dessous). **Aucun fichier de
production de `features/products`, de `features/contacts`, de `features/accounts` ni de `components/ui` n'est modifié**
(le seul fichier de `features/accounts` touché est la garde de test `account-autocomplete-retry-inventory.test.ts`, qui ne
compte pas comme module : CLAUDE.md § *La passe ciblée*) : la fiche reste à deux modules ; une modification de production
d'un de ces domaines la porterait au-delà et se déclarerait au Project Lead.

## Le socle employé (Epic 98, relevé le 2026-12-10)

Les gardes du socle rougissent un écran qui refait à la main ce que le socle fournit. La fiche **n'écrit aucune** de ces
formes à la main :

| Besoin | Composant ou règle | Garde qui s'applique |
|---|---|---|
| Titre de chaque page (liste, fiche neuve, fiche) et bouton principal | `PageHeader` (`components/ui/page-header`) : `title`, `description`, emplacement `actions` ; **aucun `<h1>` à la main** | `gabarit-inventory.test.ts` (les `<h1>` à la main égalent une table close qui ne fait que raccourcir) |
| Liste vide | `EmptyState` (`components/ui/empty-state`) | `gabarit-inventory.test.ts` (liste vide : non détectée, mais la règle D1 de l'Epic 98 l'exige) |
| Tableau de la liste **et tableau de l'historique du loyer** (section *Loyer* de `LeaseForm`) | `ui/table` (`Table.Root`, `Table.Header`, `Table.Head`, `Table.Body`, `Table.Row`, `Table.Cell`), importé **sous le nom `Table`**, jamais un `<table>` à la main ; à défaut de tableau, une liste sans `<table>` | la garde des `<table>` de la 98-4 (`tableaux-inventory.test.ts`, fusionnée dans `origin/epic/100-socle-interface-suite`, **absente d'`epic/80` à T0**) : un `<table>` à la main, dans la liste comme dans l'historique, la fait **rougir à l'intégration** avec l'Epic 100 (même release v0.27.0) |
| Lien du locataire (liste) | `<a>` portant une classe soulignée (`underline` ou `LINK_CLASS`) | `lib/shared/navigation/link-class.test.ts` (74-5) : exige une classe soulignée, échoue fermée sur une classe illisible |
| Sélecteurs de l'E2E | des `data-testid`, jamais un libellé | `e2e-selecteurs-traduits.test.ts` |
| `AccountAutocomplete` de `LeaseForm` | `loadError={accountsLoadError}` et `onRetry={() => void loadAccounts()}`, patron de l'article (`products/+page.svelte` l. 859-860, `loadAccounts()` l. 143-150) | `features/accounts/account-autocomplete-retry-inventory.test.ts` (89-8) : la sonde positive passe de **10 balises, 8 fichiers (sept avec `loadError`)** à **11 balises, 9 fichiers (huit avec `loadError`)**, à mettre à jour dans le même commit que `LeaseForm` ; une balise sans `loadError` tomberait hors de sa liste close `SANS_LOAD_ERROR` (réservée aux trois dialogues de rapprochement). `fx-account-filter-inventory.test.ts` passe déjà : `LeaseForm` porte la marque `<AccountAutocomplete` |
| État d'un bail, marque « Taux désactivé » | `StatusBadge` (`tone`, `label`), le ton venant d'une table « état → ton » du domaine (patron `invoice-status-tone.ts`) ; **aucun `<span>` arrondi à la main** | `pastilles-inventory.test.ts` |
| Loyer en vigueur (colonne) | `Amount` (`value` déjà formaté par `formatAmountOr`/`formatPrice`), cellule alignée à droite | — |
| Boutons | `Button` ; **« Archiver » est un bouton par défaut, non rouge** (le geste est réversible par « Réactiver ») ; aucun jeton rouge à la main | `boutons-rouges-inventory.test.ts` |
| Dialogue d'archivage | `Dialog` (`components/ui/dialog`), patron de verrou de la 70-1b-1 (§ AC-1, *Archiver*) ; « Réactiver » n'a pas de dialogue | — |
| Couleurs | jetons du `@theme` d'`app.css` (`text-text`, `text-text-muted`, `text-destructive`, `bg-surface…`), aucune couleur sans jeton défini | `jetons-non-definis.test.ts`, `theme-contrastes.test.ts` |
| Erreurs | refus d'un champ : sous le champ ; refus général : bandeau `role="alert"` ; erreur du dialogue d'archivage : **dans** le dialogue ; erreur d'une réactivation (sans dialogue) : bandeau ; échec de lecture : `notifyError` | voir § *Recoupements* (98-5, 98-7) |

**Tons** (table du domaine, `lease-helpers.ts` ou `lease-status-tone.ts` selon la taille, avec un test qui la confronte
aux quatre états de l'API) : à venir `neutral`, en cours `info`, terminé `neutral`, archivé `neutral`, « Taux
désactivé » `warning`. `neutral` pour « terminé » : un bail terminé n'est pas un succès, et `success` est réservé à « terminé
(payée) » dans `status-badge/tones.ts`. La couleur n'est jamais seule, le mot est écrit.

## Critères d'acceptation

### Écran

1. *(Ancienne AC-12 de la 80-1a.)* Domaine `frontend/src/lib/features/leases/` (`leases.api.ts`, `leases.types.ts`,
   `lease-helpers.ts` et ses tests, `LeaseForm.svelte`) ; pages `frontend/src/routes/(app)/leases/+page.svelte` (liste),
   `leases/new/+page.svelte` et `leases/[id]/+page.svelte` (fiche) ; **un seul formulaire**, `LeaseForm.svelte`, que les
   pages `new` et `[id]` emploient (règle DRY ; clés `leases-`). **Chaque `+page.svelte` pose un `<svelte:head><title>`** :
   `titres-d-onglet.test.ts` parcourt `routes/(app)` et rougit une page sans titre (aucune table à compléter). Titres :
   « Factures récurrentes » pour `/leases` (clé `leases-page-title`), « Nouveau bail » (`leases-new-title`), « Fiche de
   bail » (`leases-detail-title`, avec en description « locataire — objet »). `leases-section-leases` (« Baux ») est le
   titre de la section de la liste. **Les types** reprennent les noms JSON de la 80-1a (`docs/api-external.md`), `ListResponse<T>`
   (`items`, `total`, `limit`, `offset`) **importée de `contacts.types.ts`** (domaine déjà employé par l'écran via `getContact`),
   non recopiée : l'interface existe déjà en sept copies (contacts l. 141, journal-entries l. 252, credit-notes l. 78,
   payment-batches l. 91, supplier-invoices l. 240, products l. 80, invoices l. 457), règle DRY.
   - **Entrée de menu** « Factures récurrentes » (clé `nav-recurring-invoices` aux quatre locales ; `'recurring-invoices'`
     entre à `FAMILLES_RESOLUES['nav-']` de `i18n-keys.test.ts`, l. 1648-1650, comme les précédents de menu), qui mène à
     `/leases`. **Place** (Q-1, **tranchée par Guy le 2026-12-05** : une entrée « Factures récurrentes », non « Baux ») :
     le menu en place (`routes/(app)/+layout.svelte`, **relevé le 2026-12-10**) a **trois groupes** (*Quotidien*,
     *Mensuel*, *Administration*) ; l'entrée prend place dans *Quotidien*, **juste après `nav-invoices`** (l. 108, avant
     l'Échéancier, l. 109). Le `data-testid` du lien est `nav-link-leases` (`navTestid`, l. 296-313). **Recoupement
     déclaré** : l'Epic 91 (menu, branche `epic/91-nettoyage-menu-parametres`, après la TVA) réécrit ce menu et renomme
     déjà `nav-invoices` en « Facturer » ; le second arrivé garde les deux côtés et replace l'entrée dans « Ventes », à la
     place de « Factures récurrentes — à venir » (maquette `gestion/2026-12-05-maquette-menu.html`). Le chemin de menu du
     chapitre est celui **du menu en place au tag** (§ Manuel).
   - **Page « Factures récurrentes », un seul onglet** (Q-1) : la page porte le titre « Factures récurrentes » (`PageHeader`)
     et une section **« Baux »** (la liste des baux, puis le lot du mois de la 80-2a). Les onglets « Abonnements » et
     « Cotisations » viendront plus tard, avec le composant d'onglets de la 91-1a : **tant qu'il n'y a qu'un seul onglet,
     aucun composant d'onglets n'est requis** (la 80-1b n'en écrit pas).
   - **Adresses** (variante la plus simple, choisie par l'orchestrateur) : **`/leases`** pour la liste, `/leases/new` et
     `/leases/{id}` pour les fiches. Pas de regroupement sous `/recurring` (déplacement, redirections, désalignement avec
     l'API, l'E2E et la 80-2a, pour un onglet seul) ; il se fera, s'il y a lieu, avec la 91-1a.
   - **Liste** : `PageHeader` (titre, bouton « Nouveau bail » dans `actions`, masqué pour Consultation) ; `ui/table` ;
     colonnes : locataire, objet, entrée, fin, état, loyer en vigueur. **Le locataire est un lien**
     `<a href="/leases/{id}">` (une ligne qui ne s'ouvre qu'à la souris est le défaut de #1976 : la 98-4 l'écarte aux deux
     listes pilotes, la nôtre naît conforme), atteint par Tab, ouvert par Entrée ; pas de `onclick` de ligne. **Tri** :
     locataire, puis objet (tel que la 80-1a le fournit), sans en-tête triable. Dates par `formatSwissDate`, loyer par
     `Amount` (« — » pour `null`, F12), état par `StatusBadge`. **Pas de champ de recherche.** **Pagination (Q-5, décision de Guy du 2026-12-10)** : la liste montre 20 baux par page, par le
     composant `Pagination` et le patron `offset`/`limit` de `routes/(app)/invoices/+page.svelte` ; boutons *Précédent* et *Suivant*
     (`leases-pagination-prev`, `-next`), éteints aux extrémités ; la coche de la case des archivés ramène à la première page ;
     une page devenue vide retombe sur la dernière page non vide. Le manuel dit 20 par page et la navigation. Case « Afficher les
     baux archivés » (`includeArchived`) ; état vide par `EmptyState`, qui explique ce qu'est une fiche de bail.
   - **Fiche**, en sections : *Locataire et objet* (sélecteur de contact actif : le `ContactPicker` **tel quel**, qui liste
     les contacts actifs par nom, comme pour la facture ; le locataire n'a pas à être marqué client, F1 ; libellé de l'objet
     **obligatoire** ; adresse) ; *Durée* (entrée, durée indéterminée ou fixe, fin) ; *Loyer* (tableau daté : ajouter,
     retirer une ligne, **sauf la plus ancienne, qui n'a pas de bouton *Retirer*** ; **la ligne la plus ancienne prend toujours
     la date d'entrée ; si l'on corrige la date d'entrée, cette ligne la suit** (Q-2, **tranchée par Guy le 2026-12-05**)) ;
     *Échéance* (champ texte facultatif, « information seulement », exemple en filigrane « payable d'avance le 1er du mois » ;
     aide : « Kesh date les factures du lot du 1er du mois, quoi que dise ce champ », F10) ; *Comptabilisation* (compte du
     loyer, par `AccountAutocomplete` avec **`requiredAccountType="Revenue"`**, `loadError={accountsLoadError}` et `onRetry={() => void loadAccounts()}`, patron de
     `products/+page.svelte` l. 856-862 : sans `requiredAccountType`, le composant proposerait aussi des charges ; sans
     `loadError`/`onRetry`, la garde 89-8 rougit (§ *Le socle employé*) ; TVA — propositions de F6 et F7 à la création seulement, F7 par
     la liste, archivées comprises) ; *Résiliation et adaptation* (préavis, termes, taux de référence, IPC, dernière
     adaptation, avec la mention « information seulement : Kesh ne calcule pas l'adaptation ») ; *Garantie de loyer* (case ;
     les trois champs n'apparaissent que cochée ; mention « aucune écriture ») ; *Remarque*. Aide du premier historique :
     pour un bail ancien, la date d'entrée réelle avec le loyer actuel (F3). Aucun champ d'acompte de charges : une aide
     courte dit que les acomptes de charges se facturent à part, par des factures séparées (F3). La section de l'écran et
     l'entrée du glossaire portent le même libellé, « Garantie de loyer ». **Les dates se saisissent par le champ de date
     du socle** (§ *Recoupements*, 98-6).
   - **TVA** : le sélecteur affiche les libellés existants des taux (« 0,00 % — Exonéré », clé `product-vat-exempt`) ;
     l'aide « exclue, art. 21 LTVA » est **à côté du sélecteur**, sans renommer le taux (Q-E4, confirmée par Guy le
     2026-12-05) ; **elle ne s'affiche que si le taux choisi est 0,00** (à côté de 8,1 %, elle tromperait). Les options se
     construisent par **`distinctVatRates`** (`features/vat-rates/vat-rates.distinct.ts`, réutilisé, jamais recopié) à partir
     de `getVatRates()` (taux actifs seulement) ; le libellé du taux passe par la clé dynamique du patron de l'article
     (`i18nMsg(opt.labelKey, …)`, `products/+page.svelte` l. 817), dont le site entre à l'inventaire des **sites non
     résolus** de `i18n-keys.test.ts` (`ATTENDU.sitesNonResolus`, l. 1491, en plus de `sitesTotal`, l. 1490) : le test exige
     qu'un site neuf soit « RÉSOLU ou ÉCRIT comme angle mort, jamais simplement recompté » ; à T0, lire ce test (test
     « l'inventaire des sites non résolus est borné », l. 1938 ; `MOTIFS_DYNAMIQUES`, défini l. 1531 ; test des préfixes
     dynamiques, l. 1921) et **écrire ce site comme angle mort assumé** (clés `product-vat-*`, patron de l'article). Les
     libellés d'état de la liste passent par une **table de clés littérales** : un gabarit `leases-state-${…}` ferait rougir
     le test des préfixes dynamiques.
   - **Taux et compte désactivés (H1, défaut qui fausserait les comptes)**. `GET /vat-rates` ne rend que les taux actifs et
     la désactivation d'un taux est douce. Le défaut de l'écran des articles (#1854) est **corrigé** (89-7, publiée en
     v0.26.0, issue fermée) : la fiche **reprend ce patron**, déjà au code (`products/+page.svelte` l. 346-366 pour les
     dérivés `vatRateDisabled`, `showVatNotice`, `vatChoiceMissing` et la marque de la liste ; l. 687 pour la marque, l. 822-833
     pour l'avis). **Décision de Guy du 2026-12-06 (variante (b) de la 89-7)** : en **modification**, quand le taux enregistré
     est désactivé (aucun taux actif de même valeur) **et que les taux actifs sont chargés** (`vatLoadState === 'ready'`), le
     champ TVA s'ouvre **vide**, sans option « (désactivé) » ajoutée, avec un avis « Le taux de ce bail ({ $rate } %) a été
     désactivé : choisissez-en un. » ; l'enregistrement **exige un choix** parmi les taux actifs (bouton désactivé, ou refus
     près du champ) ; pendant le chargement ou après un échec de chargement, **aucun avis** ; le champ n'est jamais rempli
     par la première option. **Le serveur refuse toujours un taux désactivé, même inchangé** (F14 précisé de la 80-1a,
     `LEASE_VAT_RATE_INVALID`) : plus d'historique des taux à charger ;
     - la **liste des baux** marque d'un **« Taux désactivé »** (`StatusBadge` `warning`, avec une bulle d'aide `components/ui/tooltip`, qui existe dans la branche : « Choisissez-en un nouveau dans la fiche. ») chaque bail **actif** dont le taux est désactivé (calculé à l'écran contre les taux
       actifs, seulement à `'ready'`) ; le filtre sur ces baux n'est pas dans cette fiche ;
     - à la **création**, si le taux 0,00 n'est pas actif, **rien ne retombe sur 8,10** : le champ reste vide et
       l'enregistrement exige un choix explicite ;
     - le **compte** suit la même règle : comptes chargés **avec les archivés** (`fetchAccounts(true)`, patron de l'article,
       `products/+page.svelte` l. 139-145), sans `markInvalid` bloquant, puisque F14 accepte un compte inchangé ;
     - **la logique est une fonction pure de `lease-helpers.ts`** (état du taux : `ok`, `desactive`, `inconnu` selon
       `vatLoadState`, et le champ à afficher), non une copie des trois dérivés de l'article : la page de l'article n'est
       **pas modifiée** (autre domaine), la duplication est d'une ligne (`some` sur les options) et se déclare ici comme
       angle mort assumé ; si un troisième écran en a besoin, issue d'extraction (à ouvrir par l'orchestrateur) ;
     - preuve : un test de `lease-helpers` (champ vide, sans remplacement), un test de liste (la marque) et trois
       **mutations** (le taux désactivé est remplacé par la première option ; la marque de la liste retirée ; l'obligation de
       choisir retirée : le test rougit chaque fois), nommés au Change Log.
   - **Modification et fiche archivée (M3)**. **Tous les paramètres du bail restent modifiables après l'ajout** (décision de
     Guy du 2026-12-05) : dates, loyers, compte, TVA, échéance, garantie, préavis, termes, remarque et le reste, par le `PUT`
     de la 80-1a (corps entier, F4, F14, F15 ; **vérifié : le `PUT` ne refuse que la fiche archivée, `LEASE_ARCHIVED`**).
     **Le locataire aussi est modifiable** (décision de Guy du 2026-12-05, Q-3 : un couple se sépare et l'un reprend le bail).
     En modification : le **locataire s'affiche dans le même sélecteur qu'à la création**, pré-rempli (§ *Dépend de* : lu par
     `getContact`) ; `contactId` est envoyé tel quel, et le serveur ne le contrôle que **s'il change** (`LEASE_TENANT_INVALID`,
     `LEASE_TENANT_ARCHIVED`) : un locataire archivé depuis, inchangé, ne se perd donc pas (cas E2E « modifier une fiche dont
     le contact a été archivé »), et le changer pour un autre est possible. Les factures déjà émises restent au nom de
     l'ancien locataire. Une **fiche archivée ne se modifie pas** (F11) : elle s'affiche en lecture seule, avec le seul bouton
     « Réactiver ». **Décocher la garantie vide les trois champs** de la garantie ; ils ne sont pas envoyés, pour ne pas
     provoquer `LEASE_DEPOSIT_INCONSISTENT` sur des champs invisibles. Les lignes de l'historique se **trient par date au
     chargement** (la plus ancienne vaut toujours l'entrée, Q-2) et s'envoient **dans l'ordre affiché** (`rentIndex` suit la
     position dans la liste envoyée, 80-1a AC-9).
   - **Archiver et réactiver.** Bouton « Archiver » (avec confirmation : « Le lot du mois ignorera ce bail. ») et
     « Réactiver » (sans confirmation). **La confirmation d'archivage est un dialogue qui se verrouille pendant l'envoi**, sur
     le patron posé par la 70-1b-1 (fiche `70-1b-1-fiche-article-prix-dates.md`, E6) et employé par
     `DeleteBankImportAction.svelte` : `Dialog.Root` garde **`bind:open`** (un seul état ; un `{open}` à sens unique laissait
     le parent à `true`, `DeleteBankImportAction.svelte` l. 129) et `Dialog.Content` porte
     **`escapeKeydownBehavior={enCours ? 'ignore' : 'close'}`**, **`interactOutsideBehavior={enCours ? 'ignore' : 'close'}`** et
     **`showCloseButton={!enCours}`** (l. 131-133) ; « Annuler » et « Archiver » sont `disabled` pendant l'envoi. **L'erreur
     d'un archivage s'affiche dans le dialogue** (`role="alert"`), non en bulle : un dialogue modal ouvert rend une bulle
     inatteignable (98-7, C-6) ; `LEASE_ARCHIVED` ferme le dialogue, **recharge la fiche d'office** et montre le bandeau
     de la table ci-dessous ; `OPTIMISTIC_LOCK_CONFLICT` ferme le dialogue et **propose de recharger** (bouton *Recharger*, la
     fiche n'est rechargée qu'au clic ; **patron du comportement seulement** (rechargement au clic, `editing` libéré : `products/+page.svelte`
     l. 502-507 et 545-549, `reloadAfterConflict` l. 565-568) ; **la forme est le bandeau `role="alert"` de la fiche avec un bouton *Recharger*,
     non le `Dialog` `conflictOpen` de l'article (l. 931-951) ni sa bulle `notifyError`**) ; **même comportement pour l'enregistrement, l'archivage et la réactivation**. **« Réactiver » n'ouvre aucun dialogue : son erreur va au bandeau
     `role="alert"` de la fiche**, comme celle de l'enregistrement ; `LEASE_NOT_ARCHIVED` y va **avec rechargement d'office** (comme
     `ILLEGAL_STATE_TRANSITION` à l'article, l. 549-553), `OPTIMISTIC_LOCK_CONFLICT` y va **avec l'invite à recharger** (rechargement
     au clic), tout autre échec (500, réseau) y va **sans rechargement** ; le bouton est `disabled` pendant
     l'envoi. Après un succès : `notifySuccess`, rechargement.
   - **Enregistrer.** Bouton d'enregistrement **verrouillé pendant l'envoi** ; **avertissement non bloquant** de doublon
     (F16), **à la création seulement** (aucune comparaison en modification : la fiche éditée n'a donc pas à s'exclure ;
     si l'avertissement s'étendait un jour à la modification, elle devrait être exclue de la comparaison). **Lecture de la liste (L7)** : le formulaire charge
     `GET /leases?includeArchived=true&limit=100` pour F7 (compte proposé, archivées comprises) et F16 ; à la création, **le
     compte proposé par F7 n'est pas proposé s'il est connu inactif** (le serveur le refuserait ; un refus survenu malgré tout
     s'affiche près du compte).
   - **Refus du serveur → place à l'écran (M4)**, table close, codée dans `lease-helpers.ts` et testée ; **les noms de champs
     sont ceux de la liste des noms JSON de la 80-1a (AC-9), relevée à T0 dans `docs/api-external.md`**, jamais ceux de cette
     table seule ; un `details` inattendu ou un `field` inconnu retombe sur le message général :

     | Refus | Ce que fournit la 80-1a | Place à l'écran |
     |---|---|---|
     | `LEASE_END_BEFORE_START`, `LEASE_FIXED_TERM_WITHOUT_END` | `details.field` : `endDate` | près de « Fin » |
     | `LEASE_DEPOSIT_INCONSISTENT` | `details.field` : `depositHeld` | près de la case de garantie |
     | `LEASE_ACCOUNT_INVALID` (six raisons, sept clés de message) | `details.field` : `rentAccountId`, et la raison | près du compte du loyer |
     | `LEASE_AMOUNT_INVALID`, `LEASE_RENT_DATE_DUPLICATE`, `LEASE_RENT_AFTER_END`, `LEASE_FIRST_RENT_NOT_AT_START` | `details.field` : `rentAmount` ou `validFrom`, et `details.rentIndex` (absent pour un doublon de date refusé par la base : `{ field: "validFrom" }` seul, alors près du tableau) | près de la ligne désignée |
     | `LEASE_RENTS_EMPTY`, `LEASE_RENTS_TOO_MANY` | `field: "rents"` | près du tableau |
     | `LEASE_FIELD_INVALID` | `details.field` : `objectLabel`, `objectAddress`, `dueTerms`, `terminationTerms`, `noticeMonths`, `referenceRate`, `cpiAtSignature`, `depositAmount`, `depositBank`, `remark` (noms JSON fixés par la 80-1a, AC-9) | près du champ dont le nom JSON égale `details.field` |
     | `LEASE_VAT_RATE_INVALID` | `details.field` : `vatRate` | près de la TVA |
     | `LEASE_TENANT_INVALID`, `LEASE_TENANT_ARCHIVED` | `details.field` : `contactId` | près du locataire |
     | `LEASE_ARCHIVED` (409 sur `PUT` et sur archivage), `LEASE_NOT_ARCHIVED` (409 sur réactivation) | aucun champ | bandeau, puis rechargement d'office de la fiche |
     | `OPTIMISTIC_LOCK_CONFLICT` (409 du verrou) | aucun champ | bandeau qui propose de recharger : rechargement au clic, jamais d'office (patron de l'article) ; pour l'enregistrement, l'archivage et la réactivation |
     | `NOT_FOUND` (404 sur la fiche) | aucun champ | page « Fiche introuvable » avec le lien vers la liste |
     | `VALIDATION_ERROR` générique (montant illisible, etc.) | rien | message général |
     | `field` inconnu | — | message général (repli) |

     Un refus de champ se place **sous** son champ, relié à lui (`aria-describedby`, `aria-invalid`) et porte le focus
     (§ *Recoupements*, 98-5).
   - **Contrôle avant l'envoi (L7)** : l'écran **ne contrôle pas** « fin avant l'entrée » avant l'envoi ; le refus est celui
     du serveur, et l'E2E vérifie ce message-là. Le verrou du bouton se teste en retardant la réponse (`page.route`).
   - **Consultation** : liste et fiche en lecture seule, sans boutons d'écriture ; ouvrant `/leases/new` par son URL, il est
     **renvoyé à la liste** (L11) par un `+page.ts` (`routes/(app)/leases/new/+page.ts`, garde de rôle côté client, patron de
     `settings/projects/+page.ts` ; le serveur reste l'autorité : `403`). *Attention : celui des comptes analytiques renvoie
     à l'accueil ; ici c'est la liste.*
   - **Accessibilité (M7)** : `<label for>` et `id` pour `ContactPicker` (propriété `id`, `ContactPicker.svelte` l. 47) et
     `AccountAutocomplete` (propriétés `id` l. 98, `describedBy` l. 114 de `journal-entries/AccountAutocomplete.svelte`) ;
     `describedBy` pour les aides (TVA « exclue », échéance « information seulement », compte vide de F7, acomptes de
     charges) ; `aria-invalid` et `aria-describedby` vers le message de refus près des champs de la fiche ;
     `AccountAutocomplete` a déjà `describedBy` : on lui passe l'id du message de refus, joint à celui de l'aide de F7 ;
     **angle mort assumé, réduit** : `AccountAutocomplete` n'offre pas `aria-invalid` sans `markInvalid` (que H1 interdit de
     rendre bloquant), et `ContactPicker` n'offre ni `describedBy` ni état invalide ; on ne les modifie pas : le message de
     refus, placé près du champ, est annoncé (`role="alert"`) ; nom accessible par ligne de l'historique (« Loyer, ligne 2 »)
     et bouton « Retirer » avec `aria-label` ; focus du dialogue d'archivage ; avertissement de doublon annoncé
     (`role="status"`). **axe** ne rend aucune violation sur la liste peuplée et sur la fiche (patron
     `products-vat-disabled.spec.ts`, qui importe `AxeBuilder`).
   - **Composants et utilitaires existants réutilisés** (aucun composant dupliqué) : `ContactPicker` et `AccountAutocomplete`
     (tels quels), la bulle d'information `lib/features/reports/AccountInfo.svelte` (déjà employée par `InvoiceForm`), le
     socle (§ ci-dessus), et, pour les montants et dates au format suisse, les **utilitaires** de `lib/shared/utils/` :
     `number-input.ts`, `amount-ambiguity.ts`, `amount-format.ts` (`formatAmountOr`), `swiss-date.ts`
     (`formatSwissDate`) (ce ne sont pas des composants). Le contrôle d'un montant ambigu (« 1.250 ») reprend
     `classifyPriceInput` (`product-helpers.ts` l. 73, 48-10), **importé tel quel**.
   - **`lease-helpers.ts` et ses tests (M6)** : (a) choix du compte proposé de F7 : `createdAt` le plus récent, à égalité
     l'`id` le plus grand, archivées comprises ; (b) détection de doublon de F16 : même contact, objet comparé sans les blancs
     de tête et de fin et sans la casse, fiches actives seulement ; (c) première ligne qui suit l'entrée (M15) ; (d) la table
     refus → place ci-dessus, **qui énumère les seize codes `LEASE_*`** (plus `NOT_FOUND`, `OPTIMISTIC_LOCK_CONFLICT` et le
     repli) : chacun a sa place, un code ou un `field` absent de la table retombe sur le message général ; **le test est
     écrit contre la liste des noms JSON de la 80-1a relevée à T0 dans `docs/api-external.md`, jamais contre la table de
     l'écran seule** (sinon ses deux côtés sortent de la même source et il est vrai par construction) ; (e) la règle d'H1
     (taux et compte désactivés) ; (f) la table « état → ton » et la marque « Taux désactivé » (actif seulement).
2. *(Ancienne AC-13, part de l'écran.)* **i18n** : toutes les chaînes de l'écran dans les quatre catalogues
   (`kesh-i18n/locales/*/messages.ftl`), un repli par clé ; les clés utilisées sous `features/leases/` portent le préfixe
   **`leases-`** (`lint-i18n-ownership.js` : les espaces `error`, `tooltip`, `common`, `mode`, `shortcut`, `demo` sont
   globaux ; `common-close` et les `error-lease-*` s'emploient donc tels quels) ; les codes d'erreur (22 clés
   `error-lease-*` par locale, dont sept pour les raisons de `LEASE_ACCOUNT_INVALID`, plus les deux clés de F18 et les
   énumérations de `error-account-currency-in-use` et `error-fx-account-revenue-account`) et l'audit ont déjà leurs clés
   (80-1a, AC-9 et AC-13) ; `sitesTotal` de `i18n-keys.test.ts` recompté (valeur posée à zéro, garde lancée, valeur lue) ;
   `npm run lint-i18n-ownership` vert.

### Recoupements avec l'Epic 100 et la 70-1b-1

L'Epic 100 (`epic/100-socle-interface-suite`, ouvert le 2026-12-09, v0.27.0) livre le socle qui manque à un formulaire de
25 champs. **Aucune de ces stories n'est dans `epic/80`** ; la fiche ne dépend d'aucune (elle fonctionne avec ce que le socle
de la v0.26.0 donne), mais **reprend leur résultat quand il est là**. Règle : **à T0, lister `components/ui/` de la branche
de développement** ; ce qui y est se **emploie**, ce qui n'y est pas ne s'écrit **pas** à la main en double, et le manque se
déclare à la story concernée.

| Story | Ce qu'elle livre (état au 2026-12-10) | Conséquence pour la 80-1b |
|---|---|---|
| **98-4** tableau commun (#1974 à #1976) | `ui/table` complété (`Table.Head` en `scope="col"`, `Table.Row` à hauteur de densité, `Table.SortHead`, `IconLink`), et la garde des `<table>` (`tableaux-inventory.test.ts`) | la liste emploie `Table.Root` ; **elle n'écrit aucun `<table>`**, aucun `onclick` de ligne, aucun en-tête triable ; le lien du locataire est le moyen d'ouvrir la fiche au clavier. Si la garde est dans la branche à T0, vérifier qu'elle est verte ; sinon (cas d'`epic/80` à T0), **annoncer** à la 98-4 qu'un écran neuf (`leases`) emploie `ui/table` **pour la liste et pour l'historique du loyer** (ligne « 80, 70 » de son tableau de recoupements) ; le recoupement se contrôle à l'intégration avec l'Epic 100 |
| **98-5** formulaire qui dit où corriger (#1977) | `FormField` (`label for`, aide, erreur reliée, `aria-invalid`, focus sur le premier champ fautif : `focusFirstInvalid`), `NativeSelect` | **si présents à T0**, `LeaseForm` les emploie pour chaque champ et pour le sélecteur de TVA ; **sinon**, `<label for>` + `Input`, `<p id role="alert">` et un `focus()` sur le premier champ fautif, écrits **dans `LeaseForm`** de façon à ce que le passage à `FormField` ne change que le balisage. La table « refus → place » est la même dans les deux cas (une fonction pure, `lease-helpers.ts`, qui rend `champ → message` : c'est ce que `FormField` consomme). La règle de la 98-5 « erreur au clic sur Enregistrer, effacée dès que la valeur du champ change » est reprise telle quelle |
| **98-6** champ de date suisse (#1978, #1897) | `DateInput` (04.12.2026) et la garde des `type="date"` restants | la fiche a **cinq dates** (entrée, fin, dernière adaptation, date de la garantie, une date par ligne de l'historique) : **`DateInput` si présent à T0** ; sinon `<Input type="date">` (valeur ISO, aucun format maison) **déclaré à la 98-6** pour qu'elle inscrive `LeaseForm.svelte` à sa table avec son motif ou le migre : un `type="date"` neuf non déclaré fait rougir sa garde |
| **98-7** erreurs qui restent (#1893) | `toast.error` persistant (durée infinie, bouton Fermer, « Erreur : » pour le lecteur d'écran) ; **une erreur survenue dialogue ouvert s'affiche dans le dialogue** (C-6) | la fiche **n'emploie `notifyError` que pour un échec de lecture** (liste, fiche, comptes, taux) ; toute erreur d'enregistrement va sous le champ ou au bandeau, toute erreur du dialogue d'archivage **dans** le dialogue (déjà prescrit) ; `notifySuccess` après un succès |
| **70-1b-1** fiche article (prix datés) | le **patron de verrou de dialogue pendant l'envoi** : `bind:open`, `escapeKeydownBehavior` et `interactOutsideBehavior` à `'ignore'`, `showCloseButton={!enCours}` (référence `DeleteBankImportAction.svelte` l. 129-133) | prescrit à l'archivage (ci-dessus). **Aucun fichier commun** : la 70-1b-1 touche `features/products`, `invoices`, `kesh-db` ; la 80-1b n'y touche pas. Les deux stories ajoutent des clés aux mêmes catalogues et recomptent `sitesTotal` : le second arrivé garde les deux côtés et **recompte** |

**Question au Project Lead (Q-4)** : l'ordre. Recommandation : **la 80-1b ne dépend d'aucune story de l'Epic 100** et part
sur ce qui est dans la branche à T0 ; si la 98-5 et la 98-6 sont dans `main` ou dans la branche de release avant le
développement, elle les emploie (moins de reprise), sinon elle les déclare comme ci-dessus. *Variante* : attendre la 98-5 et
la 98-6, au prix de retarder l'écran des loyers (échéance de Guy : janvier 2027, repli le 30 décembre).

### Manuel

3. *(Ancienne AC-14 de la 80-1a, part du chapitre neuf ; F18 aux chapitres existants est restée à la 80-1a, AC-15 : elle est
   faite, `plan-comptable.tex` l. 69, 149, 236-243 et `comptabilite-multi-devises.tex` l. 43-75.)* **Chapitre neuf « Factures
   récurrentes »** (Q-1), `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex`, inclus par `user-manual.tex` après
   la facturation, rédigé selon `docs/manual/guide-de-redaction.md` (version du 2026-12-05 : sections en trois parties, § 5)
   et le fichier de l'Epic 77 (§ *Contrôle commun*). **Sa ligne `utilisateur/factures-recurrentes` s'ajoute à
   `docs/manual/chapitres.txt` juste après `utilisateur/facturation`** (la garde G29 (i) exige l'ordre des `\input`), **et il ne
   porte qu'un seul `\section`, « Factures récurrentes »** (garde G29 (c), dont l'expression ne compte que `\section{`).
   **Plan (changé le 2026-12-10)** : le guide veut **un concept par `\subsection`, chacune en trois parties** ; une seule
   `\subsection` « Baux et loyers » qui porterait toutes les règles de la fiche (une quarantaine) ne s'y conforme pas, et
   `structure` signale tout `\subsubsection` ou `\paragraph`. Le chapitre compte donc **six `\subsection`**, chacune avec
   son `\label{sec:…}` (de la forme `sec:bail-…`, relevés à T3 contre les étiquettes existantes) :
   1. **Créer une fiche de bail** : ce qu'est une fiche, nouveau locataire = nouvelle fiche (F1), locataire non marqué
      client, étapes d'ouverture de l'écran (menu, bouton, champs), dates et refus (F2), avertissement de doublon (F16),
      adresse complète du locataire qu'exige le PDF de la facture (F17) ;
   2. **Saisir l'historique du loyer** : historique daté et trié par date, règle du montant en vigueur, première ligne à la date
      d'entrée (qui suit la date d'entrée corrigée) et sans bouton *Retirer*, une
      date par ligne, aucune ligne après la fin (F3), facture émise qui ne change pas (F4), bornes du loyer, **cas d'usage**
      (bail ancien, ligne datée un 15, loyer nul refusé) ;
   3. **Choisir le compte du loyer et la TVA** : les six refus du compte (F5), proposition du compte de la fiche la plus
      récente et aucun compte créé (F7), TVA à 0 % proposée, libellé « Exonéré » et aide « exclue » (F6), taux désactivé,
      aucun compte proposé s'il est inactif, protection du compte par le plan comptable avec renvoi
      (`\S\ref{…}` vers `plan-comptable` et `comptabilite-multi-devises`) et la marche pour libérer le compte d'un bail
      archivé (F18) ;
   4. **Noter les informations du bail** : échéance notée pour information, ni la date ni l'échéance des factures du lot (F10,
      B4) ; préavis, termes, taux de référence, IPC, dernière adaptation (F8), garantie (F9), longueurs ; et les phrases
      « hors sujet » *garantie* (art. 257e CO, compte au nom du locataire, hors des livres du bailleur ; garantie détenue par
      le bailleur sur un compte de passif), *adaptation du loyer* (IPC, art. 269b CO ; ni calcul ni formule officielle,
      art. 269d CO : une ligne datée du jour d'effet) et *résiliation* (une date de fin ne résilie pas le bail, art. 266l CO) ;
   5. **Modifier, archiver et réactiver une fiche** : tout se modifie, le locataire aussi (Q-3), les factures déjà émises restant
      au nom de l'ancien locataire, la liste qui n'affiche que les baux actifs (case « Afficher les baux archivés ») et son tri,
      la confirmation d'archivage (« Le lot du mois ignorera ce bail. ») que la réactivation n'a pas, une fiche archivée ne se
      modifie pas (F11), pourquoi on ne recrée pas une fiche archivée, états et loyer affiché d'un bail terminé (F12),
      qui peut faire quoi, clé d'API en lecture seule comprise (F13), ce qui se contrôle à la création et à la modification,
      le contact archivé, le taux toujours revérifié (F14), modification concurrente et bandeau de rechargement, la liste
      montre 20 baux par page (Précédent, Suivant), Consultation renvoyé à la liste depuis `/leases/new`, décocher la garantie vide ses
      champs ;
   6. **Ce que la fiche ne fait pas** : les acomptes de charges ne figurent pas sur la fiche, ils se facturent à part
      (décision de Guy du 2026-12-05) ; *rappels* (une phrase et un renvoi, § ci-dessous) ; *colocation* (une fiche a un seul
      locataire, celui de la QR-facture ; pour des colocataires solidaires, un contact « A et B » ; Kesh ne répartit pas le
      loyer) ; *TVA* (un loyer de logement est exclu, art. 21 al. 2 ch. 21 LTVA ; une place de parc louée seule peut être
      imposable pour un bailleur assujetti) ; *prorata* (Q-E2 : Kesh ne calcule pas un mois partiel ; le brouillon du premier
      ou du dernier mois se corrige avant validation ; Dev Notes : la phrase se retire avec la 80-2c).
   **Rappels, corrigé le 2026-12-10** : la 80-1a a changé le texte du rappel de niveau 3 (#1927) : **le modèle par défaut ne
   parle plus de mise en demeure**, et `facturation.tex` dit déjà, aux puces `% R457` et `% R458` (l. 693-694), que le modèle
   de niveau 3 ne promet ni mise en demeure ni procédure et qu'une mise en demeure (pour un loyer, art. 257d CO) s'envoie
   hors de Kesh, en recommandé (`Rappel manuel`). Le chapitre **ne répète pas** : il **renvoie** (`\S\ref{sec:relances-user}`)
   en une phrase, et écrit seulement ce qui est propre au loyer (des frais de rappel ne se réclament au locataire que si le
   bail les prévoit ; Kesh en pose par défaut aux niveaux 2 et 3, à ajuster par un administrateur sous *Paramètres* →
   *Rappels débiteurs*, libellés relus au catalogue fr-CH à T3, à vérifier contre les montants par défaut du code). Le
   terme « Mise en demeure » est **déjà au glossaire** (`annexes.tex` l. 50), réécrit par la 80-1a : on l'emploie, on ne le
   redéfinit pas. **Renvoi depuis `facturation.tex`** : la phrase que visait l'ancienne fiche (« est la mise en demeure ») n'y
   est plus ; le renvoi s'ajoute à la puce `% R458` (l. 694) : « Pour un loyer, voir le chapitre *Factures récurrentes*
   (\S\ref{sec:factures-recurrentes}). » ; la ligne se **relève à T0**.
   Exigences du langage clair, toutes à cocher :
   - chaque `\subsection` en trois parties (`\keshconcept`, `\keshmiseenoeuvre`, `\keshregles`), le chapitre encadré par
     `\keshdebuttroisparties` et `\keshfintroisparties` (guide §5, modèle `docs/manual/shared/gabarit-section.tex`) ; les refus
     en `keshrefus` (refus, pourquoi, que faire) comme `comptabilite-analytique.tex` ; étiquette
     `\label{sec:factures-recurrentes}` ; marqueurs `% R###` : **les numéros suivent le dernier de toutes les branches**
     (au 2026-12-10, R468 sur `epic/80` et **R474 sur `origin/epic/100-socle-interface-suite`**, `facturation.tex` l. 44-50 : le chapitre neuf
     part de **R475** ; dans `epic/100`, les puces R457 et R458 sont à la l. 699-700, non 693-694 ; T0 recontrôle sur chaque branche) ;
   - les trois mesures `python3 -I scripts/langage-clair.py mesure|glossaire|structure … --label sec:factures-recurrentes`,
     lancées **avant le commit** (phrases de 25 mots au plus, étapes de 20, paragraphes de 5 phrases, guide §2) ;
   - les éléments d'écran nommés par leur **libellé exact du catalogue fr-CH**, en italique (guide §8) ; le chemin de menu est
     celui du menu en place au tag (*Quotidien* → *Factures récurrentes* aujourd'hui) ;
   - **au plus une capture par tâche**, dans la partie (b), partielle de préférence (guide §7) : la liste et le formulaire,
     prises de la recette visuelle (base de démonstration, données inventées), dans `docs/manual/fr/screenshots/` ;
   - le chapitre ajouté à la liste des chapitres mesurés (D16), **si cette liste existe à T0** (la 77-1c la pose ; elle n'existe
     pas au 2026-12-10) ; sinon, le noter au Change Log ;
   - **glossaire** : « Bail », « Fiche de bail », « Loyer », « Locataire » et « Garantie de loyer » sont des notions neuves
     (aucune n'est au glossaire au 2026-12-10) : une entrée `\keshterme` chacune au glossaire (`annexes.tex`) et à
     `docs/i18n-glossaire.md`, ou une raison écrite, au Change Log, de ne pas en ajouter (guide §4) ;
   - gardes de `textes_coherents.rs` : le binaire entier se joue ; celles qui touchent le chapitre sont G2 (jamais « Réglages »),
     G4-bis et G4-ter (aucun numéro de compte absent des plans livrés ; « Produits des loyers » s'écrit sans numéro), G18 et
     G18-ter (aucune promesse « toutes les sociétés »), G19 (URL au tag), G25 (jamais « projet » : « compte analytique »), G26
     (aucun nom d'entreprise ni de logiciel tiers) et G29 (un seul `\section`, ordre des `\input`) ; la **note en tête du manuel**
     qui liste les chapitres réécrits (`bienvenue-dans-kesh.tex` l. 90, « Déjà réécrits ») se met à jour (la note de `main` va jusqu'à `e2a8c9f53`, v0.26.0 ; `9eba79416`, chapitre *Import bancaire*, et `fded611e4`
     ne sont pas encore dans `epic/80` : la liste se **reprend à l'intégration**, en gardant les deux côtés), et le chapitre est
     réécrit en langage clair d'emblée.
   Il dit **chaque règle visible** de la fiche. Liste de contrôle (au Change Log, règle → phrase) :
   - ce qu'est une fiche de bail, et qu'un nouveau locataire demande une nouvelle fiche (F1) ; que le locataire n'a pas à être
     marqué client et que la liste de choix présente les contacts actifs par nom (F1) ;
   - en une phrase, avec renvoi au plan comptable : qu'un compte désigné par un bail ne devient ni compte de regroupement, ni
     compte en devise étrangère, ni compte de gains ou de pertes de change ; qu'un compte de gains ou de pertes de change ne
     devient pas compte du loyer ; et, pour libérer le compte d'un bail archivé, la marche : réactiver la fiche, changer son
     compte, l'archiver de nouveau (F18) ;
   - les dates et leurs refus (F2) ; l'historique daté du loyer, la règle du montant en vigueur, la première ligne à la date
     d'entrée, une date par ligne, aucune ligne après la fin (F3) ; qu'une facture émise ne change pas quand on modifie
     l'historique (F4) ; **une fiche archivée ne se modifie pas** (F11) : elle s'affiche en lecture seule, avec le seul bouton « Réactiver » ; **le libellé de l'objet est obligatoire** ; **l'angle
     mort de F16** : au-delà de 100 fiches, l'avertissement de doublon peut ne pas voir un doublon (sans effet sur les comptes) ;
     la liste n'a pas de recherche ;
   - **les acomptes de charges ne figurent pas sur la fiche** : ils se facturent à part, par des factures séparées (F3 ;
     décision de Guy du 2026-12-05) ;
   - le compte du loyer : ses six refus (introuvable, archivé, pas un compte de produit, non imputable, en devise étrangère,
     compte de gains ou de pertes de change) (F5) ; la TVA à 0 % proposée, son libellé « Exonéré » et l'aide « exclue » (F6) ;
     la proposition du compte de la fiche la plus récente, et qu'aucun compte n'est créé : créer soi-même un compte « Produits
     des loyers » (F7) ;
   - l'échéance : notée pour information, elle ne change pas la date ni l'échéance des factures du lot, datées du 1er du mois
     (F10, B4) ;
   - archiver, réactiver, pourquoi on ne recrée pas une fiche archivée (F11) ; les états et le loyer affiché d'un bail terminé
     (F12) ; qui peut faire quoi, clé d'API en lecture seule comprise (F13) ; ce qui se contrôle à la création et à la
     modification, et le contact archivé (F14) ; l'avertissement de doublon (F16) ; l'adresse complète du locataire qu'exige le
     PDF de la facture (F17) ;
   - **les règles d'écran d'AC-1** : le taux de TVA désactivé n'est pas conservé : le champ s'ouvre vide avec un avis et le
     choix d'un taux actif est exigé (décision de Guy du 2026-12-06) ; la liste marque les baux à taux désactivé ; à la
     création, sans taux 0,00 actif, aucun taux n'est proposé et le choix est exigé ; le compte archivé reste affiché en
     modification ; décocher la garantie vide les trois champs ; l'avertissement de doublon vaut à la création seulement ; un utilisateur Consultation est renvoyé à la liste
     depuis `/leases/new` ; **le locataire d'une ligne de la liste est un lien** ; le bouton « Nouveau bail » est à droite du
     titre ; une liste vide l'explique ;
   - **règles d'écran de la liste et de l'archivage (AC-1)** : la liste n'affiche que les baux actifs, la case « Afficher les
     baux archivés » ajoute les autres ; elle se trie par locataire, puis par objet, sans tri au clic ; l'archivage demande une
     confirmation (« Le lot du mois ignorera ce bail. »), la réactivation n'en demande pas ; **le locataire se change en modification (Q-3), et les factures déjà émises restent au nom de l'ancien locataire** ; **la ligne la plus ancienne de
     l'historique n'a pas de bouton *Retirer* et suit la date d'entrée si on la corrige** ; l'historique s'affiche trié par
     date ; une modification concurrente propose de recharger (rechargement au clic), alors qu'une fiche archivée ou
     réactivée entre-temps se recharge d'elle-même  ;
   - **les informations de F8 et F9** et leurs bornes : préavis de 0 à 24 mois, taux de référence de 0 à 20 % à deux décimales
     au plus, garantie décochée avec un montant, une banque ou une date refusée, montant de la garantie de 0 à 1 000 000 000 ;
   - **trois règles d'écran de plus** : aucun compte n'est proposé si celui de la fiche la plus récente est inactif ; le loyer
     d'un bail à venir s'affiche « — » ; le montant de la garantie a deux décimales au plus ;
   - **les bornes** : loyer > 0, d'au plus 1 000 000 000 à deux décimales, 120 lignes d'historique au plus, longueurs (objet
     255, adresse 500, échéance 255, termes 255, IPC 64, banque 255, remarque 2000). *Pas de phrase sur une fiche « d'une autre
     société »* : c'est une règle d'API, déjà au guide de l'API (80-1a, AC-11), et la garde G18 la rejetterait (motif
     `MULTI_SOCIETE`) ;
   - **cas d'usage** : un **bail ancien** se saisit avec sa date d'entrée réelle et le loyer actuel (F3) ; une ligne datée **un
     15** ne s'applique qu'au mois suivant, le lot prenant la valeur au 1er du mois ; un **loyer nul** est refusé : pour un
     mois offert, on corrige le brouillon ;
   - **les phrases « hors sujet » de l'analyse des loyers** : garantie, adaptation du loyer, résiliation, colocation, TVA,
     prorata (sous-section 6 ci-dessus et sous-section 4), rappels (renvoi) ;
   - **Contrôle** : chaque règle de F1 à F18, des AC-7 et AC-9 de la 80-1a **et d'AC-1 (règles d'écran)** se retrouve au chapitre
     (liste de contrôle au Change Log, règle → phrase) ; grep des sites sur le `.tex` et sur le PDF aplati
     (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`). **Citations légales** (art. 257d, 257e, 266l, 266n, 269b,
     269d CO ; art. 21 LTVA) vérifiées sur fedlex à la rédaction.

### Tests rouges d'abord, et mutation

4. **Tests rouges** écrits et commités avant le code (un commit « test rouge ») : les tests de `lease-helpers.ts`, et l'E2E
   Playwright `frontend/tests/e2e/leases.spec.ts` : créer une fiche avec deux lignes d'historique, une échéance et une
   garantie, la relire, modifier le loyer par une ligne neuve, archiver, afficher les archivés, réactiver ; **ouvrir une fiche
   depuis la liste au clavier** (focus posé sur un élément voisin du tableau, puis Tab jusqu'au lien du locataire et Entrée : depuis le haut de page, Tab
   traverserait toute la barre latérale ; sélecteurs `data-testid`, jamais un libellé) ; un refus « fin avant l'entrée » (message du serveur,
   L7) affiché près du champ ; le bouton d'enregistrement verrouillé pendant l'envoi (réponse retardée par `page.route`) ; **le
   dialogue d'archivage verrouillé pendant l'envoi** (réponse retardée : Échap et clic extérieur sans effet, **croix absente** (`toHaveCount(0)`), « Annuler »
   désactivé) et **l'erreur d'un archivage affichée dans le dialogue** (réponse `500` simulée) et **l'erreur d'une réactivation refusée affichée au
   bandeau** de la fiche **en deux cas nommés** : réponse `409 LEASE_NOT_ARCHIVED` (bandeau, fiche relue d'office) et réponse `500` simulée (bandeau, fiche non relue), sans dialogue ; l'invite au clic d'`OPTIMISTIC_LOCK_CONFLICT` se prouve au test (d) de `lease-helpers`, qui rend pour chaque refus un mode de rechargement (`office` | `invite` | `aucun`) vérifié pour `LEASE_ARCHIVED`, `LEASE_NOT_ARCHIVED` et `OPTIMISTIC_LOCK_CONFLICT` ; Consultation en lecture seule ;
   **création d'une seconde fiche** qui reprend le compte de la première (F7), déclenche l'avertissement de doublon (F16) et
   propose la TVA à 0 % ; **modification d'une fiche dont le contact a été archivé** ; **modification d'une fiche dont le taux
   de TVA a été désactivé (H1, variante (b) de la 89-7)** : la liste porte « Taux désactivé » ; à l'ouverture le champ est
   **vide**, l'avis dit le taux, l'enregistrement est refusé tant qu'aucun taux actif n'est choisi, puis réussi avec un taux
   actif ; **le test crée son propre taux** (`POST /vat-rates`, rôle Administrateur), s'en sert pour le bail, puis le désactive :
   il ne touche à aucun taux semé, pour ne pas faire rougir les autres specs qui partagent la société (`seedTestState` à part,
   comme `products-vat-disabled.spec.ts`, qui sert de modèle). **La valeur du taux est unique** (**4,44**, à vérifier ; **5,55 est déjà prise** par
   `products-vat-disabled.spec.ts` l. 30 ; absente de tout taux semé, actif ou non : `validate_vat_rate`
   juge par valeur et `distinctVatRates` fusionne les doublons, le test ne prouverait sinon rien) et `validFrom` ou la valeur
   sont **propres à chaque exécution** si la spec se reprend dans la même base (avec `workers: 1` et `seedTestState`, qui tronque,
   c'est sans objet d'une exécution à l'autre ; contrainte `uq_vat_rates_company_rate_valid_from`, `20260428000001_vat_rates.sql`
   l. 26). **Piège de l'ordre (#1933)** : le cache de session des taux (`vat-rates.store.svelte.ts`) n'est rempli que par un
   composant qui appelle `getVatRates()` et n'est vidé que par la déconnexion et l'écran *Taux de TVA* : la spec ouvre l'écran
   des baux **avant** la désactivation et désactive le taux **par l'écran *Taux de TVA*** (ou recharge la page), comme
   `products-vat-disabled.spec.ts` l'a établi ; sinon l'étape voit encore le taux comme actif. Les tests de `lease-helpers.ts`
   sont ceux de l'AC-1 (a à f).
5. **Mutations**. Protocole **par type de test** : pour un test vitest ou cargo, copie, mutation, `touch`, test, restauration, `touch`.
   Pour une mutation que **seul l'E2E** fait rougir (M-verrou, M-lien, et M-liste si la marque n'est prouvée que par l'E2E), le
   backend sert la SPA **buildée** (`KESH_STATIC_DIR=frontend/build`, `docs/testing.md` l. 197 et 306 ; `playwright.config.ts` n'a
   pas de `webServer`) : mutation, **`npm run build`**, spec ciblée (`npx playwright test leases.spec.ts -g …`), restauration,
   **`npm run build` de nouveau** (sinon l'E2E du gate T5 tourne sur la SPA mutée : piège « mutation restaurée, binaire périmé »,
   version frontend), `git diff --quiet` sur le fichier. Le Change Log nomme, pour chaque mutation, le test qui rougit et la
   commande jouée. *Variante moins coûteuse, permise* : prouver verrou et lien par un test de composant vitest (`href` du lien,
   absence de croix, boutons `disabled` pendant l'envoi), sans build. **Le gate T5 se joue sur une SPA reconstruite** après la
   dernière restauration. Un test nommé au Change Log doit rougir à chacune :
   - **M15** (numéro de la 80-1a, gardé) : l'écran n'envoie plus la date d'entrée comme date de la première ligne après un
     changement d'entrée (Q-2, tranchée) ;
   - **H1** : le taux de TVA enregistré mais désactivé est remplacé par la première option (ou conservé) ; **M-liste** : la
     marque « Taux désactivé » de la liste des baux retirée ; **M-choix** : l'obligation de choisir un taux retirée ;
   - **M-verrou** : le dialogue d'archivage perd `interactOutsideBehavior`, `escapeKeydownBehavior` ou `showCloseButton={!enCours}` (une mutation chacune) pendant l'envoi : le
     test de verrou rougit ; **M-lien** : le lien du locataire retiré (ligne qui ne s'ouvre qu'à la souris) : le test clavier rougit.

### Recette visuelle

6. *(Ancienne AC-18 de la 80-1a.)* Captures sur une base de démonstration (thème clair seulement : Kesh n'a pas de thème
   sombre), jointes au Dev Agent Record et au prompt de la revue de code, rangées dans `kesh-gate-logs/e80/80-1b/` (comme la
   80-1a, `e80/80-1a/`) : liste vide (`EmptyState`) ; liste avec un bail en cours, un à venir, un terminé (les pastilles
   d'état, le loyer à droite) ; liste avec les archivés ; **liste en allemand à 1280 px** ; fiche neuve avec les propositions
   (TVA 0 % et son aide, compte vide et aide ; puis compte repris d'une fiche existante) ; échéance notée ; garantie décochée
   puis cochée ; historique à deux lignes ; refus « fin avant l'entrée », « compte de gains de change » (qu'`AccountAutocomplete`
   propose : tout compte de produit actif, imputable et en CHF, dont le compte de gains de change désigné dans les paramètres de
   change, s'il est un compte de produit), « contact archivé », « compte non imputable », « taux de TVA refusé » ; le 409 du
   verrou avec son invite à recharger (rechargement au clic seulement) ; l'avertissement de doublon (F16) ; **le dialogue d'archivage ouvert, puis pendant
   l'envoi (boutons désactivés, croix absente), puis avec son erreur** ; fiche archivée avec « Réactiver » ; fiche vue par
   Consultation ; liste vue par Consultation ; **liste avec la marque « Taux désactivé » et fiche dont le taux a été désactivé
   (champ vide et avis, H1)**. **Les états « contact archivé », « compte non imputable » et « taux de TVA refusé » ne se
   produisent pas depuis l'écran seul** (`AccountAutocomplete` ne propose que des comptes actifs, imputables, de produit et en
   CHF, et les sélecteurs ne listent que des actifs ; le compte de gains de change, lui, se choisit directement) : on les
   obtient par un **second onglet** qui archive le contact, ou désactive le compte ou le taux, entre le chargement et
   l'enregistrement. Conditions : « taux de TVA refusé » peut se produire à la création et à toute modification (le serveur
   refuse toujours un taux désactivé, F14 précisé le 2026-12-06) ; « compte non imputable » par un second onglet n'est possible
   que sur un compte qu'aucun bail ne désigne (F18 refuse d'en faire un compte de regroupement). Rien sur la base du NAS.

## Tâches

- [x] **T0** : reprise : branche propre `story/80-1b-fiche-de-bail-ecran`, partie de la tête d'`epic/80-baux-loyers` ; `ls
  frontend/src/lib/components/ui/` (ce que la 98-4 à la 98-6 ont livré, § *Recoupements*) ; numéros de ligne relevés
  (`+layout.svelte`, `i18n-keys.test.ts`, `facturation.tex` puces R457-R458, derniers `% R###` de toutes les branches) ;
  l'écran se branche sur les codes, `details` et **noms JSON** réellement livrés par la 80-1a (`docs/api-external.md`) ;
  contrôler que `GET /contacts/{id}` rend un contact archivé ; rejouer la place au menu contre le menu en place (l'Epic 91 ou
  la TVA ont-elles bougé `+layout.svelte` ?) ; lire `i18n-keys.test.ts` (sites non résolus, préfixes dynamiques).
- [x] **T1** : tests rouges de l'écran (AC-4), commit. - [x] **T2** : écran, menu, i18n de l'écran (AC-1, AC-2), commit.
- [x] **T3** : chapitre « Factures récurrentes » (six sous-sections) et renvoi de `facturation.tex` (AC-3), liste de contrôle au
  Change Log ; **citations légales vérifiées sur fedlex à la rédaction** ; mesures du langage clair ; glossaire ; `make fr`
  dans `docs/manual/` pour vérifier la compilation, PDF non commités ; commit.
- [x] **T4** : mutations M15, H1, M-liste, M-choix, M-verrou, M-lien (AC-5, avec les `npm run build` du protocole), recette visuelle (AC-6).
- [ ] **T5** : gates complets (CLAUDE.md § Test Locally First : Rust, frontend, E2E complet sous `LANG=fr_CH.UTF-8`, sur une SPA **reconstruite** après la dernière restauration), base
  remise à zéro avant ; Dev Agent Record ; push.

## Dev Notes

- **Aucun code serveur** : un manque de l'API découvert ici se traite par une issue, jamais en passant (la 80-1a est close).
- **Rien sur la base du NAS ; `~/kesh/` en lecture seule.** Bases de test : `kesh_<clé>` (docs/testing.md).
- **Défaut voisin de H1 : réglé.** L'écran des articles ne remplace plus un taux désactivé (89-7, #1854 fermée) ; la fiche
  reprend son patron et ne le modifie pas (autre domaine). La duplication d'une ligne (`some` sur les options actives) est
  assumée, sa limite écrite à AC-1.
- **Taille estimée : une journée et demie à deux jours de travail d'agent**, sans découpage (deux modules, pas de recyclage
  prévu) : trois pages et un formulaire de huit sections, 60 à 90 clés × 4 locales, l'E2E, six mutations, une trentaine de
  captures, un chapitre de six sous-sections de F1 à F18 mesuré au langage clair. Couper le chapitre irait contre la règle
  « toute règle visible s'écrit au manuel ». **Signal de splitting** : si la validation recycle ses défauts, ou si les stories
  de l'Epic 100 imposent de toucher `components/ui`, la fiche se coupe en « liste » puis « fiche », et le Project Lead en est
  informé.
- **Phrases qui décrivent le lot de la 80-2a (L9)** : la confirmation d'archivage (« Le lot du mois ignorera ce bail. »),
  l'aide de l'échéance (« Kesh date les factures du lot du 1er du mois »), la ligne datée un 15 et l'échéance du 1er décrivent
  un lot que la **80-2a** livrera. Si la 80-2a sort de l'epic, ces phrases deviennent des promesses fausses : elles se retirent
  alors dans la même fiche de sortie.
- **Menu** : le menu de l'Epic 91 n'est pas dans `main` ; l'entrée se pose dans le menu en place, et l'Epic 91 la déplace.
- **Mesure de liste** : au kickoff, `leases` n'a pas d'équivalent dans la garde `tableaux-inventory` (Epic 100, absente d'`epic/80`) ;
  un écran neuf y entre conforme (aucune entrée à ajouter à ses tables closes) **si ses deux tableaux (liste, historique) emploient
  `ui/table`**.

## Questions à Guy

- **Q-1 — Place de l'entrée de menu. Tranchée par Guy le 2026-12-05** : une entrée **« Factures récurrentes »**, non
  « Baux », dans le groupe de facturation (*Quotidien* aujourd'hui, « Ventes » dans le menu cible, à la place de « Factures
  récurrentes — à venir »). La page s'ouvre sur un seul onglet « Baux » ; « Abonnements » et « Cotisations » viendront avec la
  91-1a. Adresses : `/leases` gardée (AC-1).
- **Q-2 — Date de la première ligne de l'historique. Tranchée par Guy le 2026-12-05** : variante simple. La ligne la plus
  ancienne prend toujours la date d'entrée et n'a pas de bouton *Retirer* ; si l'on corrige la date d'entrée, cette ligne suit.
  M15 se garde. Tous les autres paramètres du bail restent modifiables (AC-1).
- **Q-3 — Le locataire d'un bail est-il modifiable ? Tranchée par Guy le 2026-12-05 : oui.** Un couple loue, se sépare, et
  l'un reprend le bail : la même fiche. Le `PUT` de la 80-1a accepte `contactId` (F1, F14 de la 80-1a), `LEASE_TENANT_IMMUTABLE`
  est retiré, et les factures déjà émises restent au nom de l'ancien locataire.
- **Q-4 — Ordre avec l'Epic 100 (ouverte, au Project Lead, ne bloque rien).** La 80-1b emploie `FormField`, `NativeSelect` et
  `DateInput` s'ils sont dans la branche à T0 ; sinon elle les déclare à leurs stories (§ *Recoupements*). *Recommandation* :
  ne pas attendre. *Variante* : attendre la 98-5 et la 98-6.
- **Q-5 — Pagination de la liste. Tranchée par Guy le 2026-12-10 : la liste porte la pagination**, boutons « page précédente /
  page suivante », pour généraliser (un autre utilisateur peut avoir beaucoup de baux). Reprise de `Pagination` et du patron
  `offset`/`limit` de `routes/(app)/invoices/+page.svelte` ; 20 baux par page ; l'API prend `offset` (`docs/api-external.md`),
  aucun changement serveur. F7 et F16 gardent leur lecture de 100 fiches (angle mort écrit au manuel).
- **Q-4 — tranchée par Guy le 2026-12-10** : on n'attend pas l'Epic 100 ; `FormField`, `NativeSelect` et `DateInput` manquent,
  déclarés à la 98-5 et à la 98-6 (en-tête de `LeaseForm.svelte`).

## Notes de version

- **Nouveau : la fiche de bail à l'écran.** Le menu « Factures récurrentes » (section « Baux ») tient, pour chaque locataire et chaque objet loué, le
  loyer avec son historique daté, le compte, la TVA, la durée, l'échéance, le préavis, la garantie (pour information)
  et une remarque. Les acomptes de charges se facturent à part.

## Change Log

- 2026-12-10 — Développement (Sonnet 5.5, `bmad-dev-story`). **Q-5 tranchée par Guy le 2026-12-10 : pagination de la liste**, 20 par page, `Pagination` + patron `offset`/`limit` de `invoices/+page.svelte` (AC d'écran, test unitaire `lease-helpers.test.ts`, E2E de passage de page et des bornes, mutation, captures des deux états, règle au manuel). Q-4 : l'Epic 100 n'est pas attendue. Mutations jouées (protocole : `npm run build` après mutation et après restauration, fichier touché), journal `kesh-gate-logs/e80/80-1b/mutations.log` : M15 (`lease-helpers.test.ts`, 1 rouge), H1 (1 rouge), M-liste (1 rouge), M-choix (2 rouges), M-pagination (1 rouge), M-verrou x3 (`interactOutsideBehavior`, `escapeKeydownBehavior`, `showCloseButton` : le test E2E du dialogue d'archivage rougit à chaque fois), M-lien (test E2E « clavier » rouge). Commande E2E : `playwright test leases.spec.ts -g <test>` sur un backend servant `frontend/build`.

- 2026-12-05 — fiche créée (Opus 5.5) à la coupe de la 80-1a accordée par Guy, avec les décisions de Guy du même
  jour (acomptes de charges hors de la fiche, échéance notée, prorata en 80-2c, Q-E3 et Q-E4 confirmées) ; statut
  `backlog` ; validation à lancer (première passe complète, jamais ciblée).
- 2026-12-05 — Validation P1 (Opus) 0/1/8/13, remédiée ; M1 et L10 à Guy (Q-1 et Q-2, § *Questions à Guy*). H1,
  M2 à M8, L1 à L9 et L11 à L13 appliqués ; défaut voisin de H1 sur l'écran des articles : #1854.

- 2026-12-05 — **Validation P2 (Sonnet) 0/0/3/9, remédiée ; recyclage, variante simple : `clientsFirst` retiré**
  (Opus 5.5), en un seul lot ; rapport : `kesh-gate-logs/e80/80-1b/validation-P2.md`. Motif : « clients d'abord » était
  un choix de l'orchestrateur, que Guy n'a pas décidé, retiré au premier recyclage ; le `ContactPicker` s'emploie tel
  quel (tri par nom) ; F1 de la 80-1a corrigé de même (son Change Log le note).
  - **M1** `clientsFirst` retiré de la fiche (modules, AC-1, AC-3, T1) et du fichier d'epic. **M2** deux lignes
    `LEASE_FIELD_INVALID` et `LEASE_VAT_RATE_INVALID` à la table, test (d) sur les dix-sept codes. **M3** règles
    d'écran ajoutées à la liste d'AC-3 et au contrôle.
  - **L1** doublon à la création seulement ; **L2** « compte de gains de change » se choisit directement (AC-6) ;
    **L3** angle mort assumé, `ContactPicker` et `AccountAutocomplete` non modifiés (AC-1) ; **L4** l'E2E crée son
    propre taux (AC-4) ; **L5** D16 sous condition (AC-3) ; **L6** prorata au présent (AC-3) ; **L7** lecture de la
    liste écrite (AC-1) ; **L8** « — » et tri de l'historique par date (AC-1) ; **L9** renvoi de `facturation.tex`
    nommé, à relever à T0 (AC-3).

- 2026-12-05 — Validation P3 (Opus) 0/0/2/15, remédiée ; M1 corrigé à la source (noms JSON fixés dans la 80-1a).
  M2 : phrase sur la garantie réécrite (art. 257e CO, à vérifier sur fedlex à T3) ; L1 à L15 appliqués (L15 dans la
  80-1a).

- 2026-12-05 — **Validation P4 (Sonnet) 0/0/0/7 ; LOW de texte corrigés (Opus 5.5)** ; rapport :
  `kesh-gate-logs/e80/80-1b/validation-P4.md`. **L1** G4-bis et G4-ter distinguées (AC-3) ; **L2** section et glossaire
  portent « Garantie de loyer » (AC-1, AC-3) ; **L3** `'leases'` à `FAMILLES_RESOLUES['nav-']` (AC-1) ; **L4** emplacement
  des deux tests corrigé (AC-1) ; **L5** avis de liste fondé sur `total`, à défaut `items.length == 100`, relevé à T0 ;
  **L6** test d'API des noms JSON ajouté à la liste des tests de la 80-1a (son Change Log le note ; elle reste
  `ready-for-dev`) ; **L7** la place au menu se rejoue à T0 contre le menu en place, la boucle se clôt. Détail : le
  libellé d'un taux désactivé vient de `GET /vat-rates?history=true`, à défaut de la valeur seule (T2).
- 2026-12-05 — **Validation terminée** : P1 Opus 0/1/8/13, P2 Sonnet 0/0/3/9 (recyclage, `clientsFirst` retiré), P3 Opus
  0/0/2/15 (M1 corrigé à la source dans la 80-1a), P4 Sonnet 0/0/0/7 ; LOW de texte de la P4 corrigés et vérifiés par
  grep, sans passe de plus : validation terminée. Statut `ready-for-dev`.
- 2026-12-05 — **Décisions de Guy du 2026-12-05 (Q-1, Q-2) reportées ; passe ciblée à suivre** (Opus 5.5). Q-1 : entrée
  « Factures récurrentes », page à un seul onglet « Baux », adresses `/leases` gardées (variante simple, AC-1) ; clés
  `nav-recurring-invoices`, `leases-page-title`, `leases-section-leases` et `FAMILLES_RESOLUES['nav-']` ; chapitre
  « Factures récurrentes » (une `\section`, une `\subsection` « Baux et loyers », `chapitres.txt`, étiquettes et
  mesures, AC-3). Q-2 : variante simple ; tous les autres paramètres modifiables (vérifié au `PUT` de la 80-1a) ;
  Q-3 (locataire immuable) ouverte à Guy. Statut `ready-for-dev`.
- 2026-12-06 — **Q-3 propagée (locataire modifiable, `LEASE_TENANT_IMMUTABLE` retiré)** (Opus 5.5, texte seul, venu de
  la revue de code P1 de la 80-1a, LOW-5) : l. 5, AC modification, table des refus, liste des cas, Q-3. Le sélecteur du locataire est
  actif en modification. **Une passe de revalidation est à faire** (cas E2E et tests de l'écran à reprendre) ; statut
  `ready-for-dev` maintenu jusque-là (refs #223).
- 2026-12-06 — **Terme aligné sur la 89-7 et #882** : l'état d'un taux de TVA désactivé s'écrit « (désactivé) » (option,
  avis, manuel), non « inactif » ; texte de la fiche seul, aucune règle changée (refs #223).
- 2026-12-06 — **Décision de Guy (2026-12-06), variante (b) de la 89-7 (#1854)** : le taux de TVA désactivé d'un bail
  n'est plus conservé à l'écran ; le champ s'ouvre **vide** avec un avis, le choix d'un taux actif est exigé, la liste
  des baux porte la marque « Taux désactivé » (bulle d'aide), le filtre en est exclu. Le serveur de la 80-1a refuse
  toujours un taux désactivé, même inchangé (F14 de la 80-1a précisé, son Change Log). Plus d'historique des taux à
  charger (T2). Texte de la fiche seul ; les tests et mutations nommés (champ vide, marque, obligation) sont à écrire
  au développement (refs #223).
- 2026-12-10 — **Réalignement sur `epic/80-baux-loyers` après la 80-1a et `main` v0.26.0** (Opus 5.5, texte seul, aucune
  règle de produit changée ; les décisions du Project Lead ne sont pas rouvertes : Q-3 locataire modifiable, variante (b) de
  la 89-7 pour un taux désactivé, une facture de loyer par bail, acomptes hors de la fiche). **Une boucle de validation neuve
  s'ouvre (P1, première passe complète, jamais ciblée)** ; le développement attend sa clôture. Ce qui a changé, relevé au code
  de la tête `23f771214` :
  - **80-1a livrée** : seize codes `LEASE_*` (non dix-sept) et 22 clés `error-lease-*` (non 23) ; `GET /leases` rend `total`
    (l'avis « 100 fiches » s'y fonde, l'hypothèse « sinon `items.length == 100` » tombe) ; `GET /leases/{id}` porte
    `contact { id, name }` (le T0 « relever si… » est levé) mais `ContactPicker` exige un `ContactResponse` entier : lecture par
    `getContact` ; `LEASE_TENANT_INVALID` et `LEASE_TENANT_ARCHIVED` portent `details.field = contactId` (la table disait
    « aucun `details` ») ; `404 NOT_FOUND` ajouté à la table ; un doublon de date refusé par la base ne porte pas `rentIndex` ;
    la 80-1a est close, `epic/80` la porte (`b664c3f23`), la fiche n'est plus « dans le même worktree ».
  - **Défaut voisin de H1 réglé** : #1854 est fermée (89-7, v0.26.0) ; la fiche **reprend le patron de l'article au code**
    (`products/+page.svelte` l. 346-366, 687, 822-833, `products-vat-disabled.spec.ts`) au lieu de le déconseiller ; numéros de
    ligne recalés (`requiredAccountType` l. 862, `fetchAccounts(true)` l. 139-145, menu l. 107-108, `i18n-keys.test.ts` l. 1490,
    1491, 1531, 1648, 1921, 1938). La logique H1 est une fonction pure de `lease-helpers.ts` (la page de l'article n'est pas
    touchée : deux modules).
  - **Socle de l'interface employé** (Epic 98, v0.26.0) : `PageHeader`, `EmptyState`, `ui/table`, `StatusBadge` (table
    « état → ton », marque « Taux désactivé »), `Amount`, `Button` non rouge, jetons de couleur ; les gardes qui s'appliquent
    (`gabarit-inventory`, `pastilles-inventory`, `boutons-rouges-inventory`, `jetons-non-definis`, garde des `<table>` de la
    98-4) sont nommées ; ajouts : le **locataire de la liste est un lien** (ouverture au clavier, #1976), `<svelte:head>` par
    page (`titres-d-onglet.test.ts` parcourt `routes/(app)`), `+page.ts` de renvoi de Consultation, axe sur liste et fiche.
  - **Recoupements** (§ *Recoupements*) avec la 98-4 (tableau), la 98-5 (`FormField`, erreur sous le champ, focus), la 98-6
    (`DateInput`, cinq dates), la 98-7 (erreurs persistantes, **erreur dans le dialogue**) et la **70-1b-1** (patron de verrou de
    dialogue pendant l'envoi : `bind:open`, `escapeKeydownBehavior`/`interactOutsideBehavior` à `'ignore'`,
    `showCloseButton={!enCours}`, `DeleteBankImportAction.svelte` l. 129-133) : **appliqué au dialogue d'archivage**, E2E et mutation
    **M-verrou** ajoutés. Règle de T0 : employer ce qui est dans la branche, ne rien refaire à la main en double, déclarer le
    manque. Questions **Q-4** (ordre avec l'Epic 100) et **Q-5** (pagination), au Project Lead, sans blocage.
  - **Menu** : l'Epic 91 n'est pas dans `main` ; l'entrée se pose dans le menu à trois groupes en place, après `nav-invoices`
    (l. 108) ; le recoupement avec l'Epic 91 est déclaré dans les deux sens.
  - **Manuel** : le guide impose un concept par `\subsection` en trois parties : le chapitre passe d'**une** `\subsection`
    « Baux et loyers » à **six** (§ AC-3), `\label{sec:baux-et-loyers}` retiré ; le rappel de niveau 3 a changé avec la 80-1a
    (#1927) : le chapitre **renvoie** à `facturation.tex` (`% R457`, `% R458`, l. 693-694) au lieu de citer l'ancien modèle ;
    « Mise en demeure » est déjà au glossaire (l. 50) ; le renvoi de `facturation.tex` s'ajoute à `% R458` (la phrase « est la
    mise en demeure » a disparu) ; F18 est faite aux chapitres existants ; la note de tête est dans `bienvenue-dans-kesh.tex`
    l. 90 ; la liste D16 n'existe pas encore ; au plus une capture par tâche ; numéros `% R###` à relever sur toutes les
    branches (R468 au 2026-12-10).
  - **Modules** : recompté, **deux** (`frontend/…/leases`, `kesh-i18n`) ; règle des cinq modules tenue, aucune modification
    de `features/products`, `contacts`, `accounts` ni `components/ui`. Release visée corrigée en **v0.27.0**.
- 2026-12-10 — **validation P1 (Opus) 0/0/4/9, remédiée** (Sonnet 5.5, texte seul) ; rapport :
  `kesh-gate-logs/e80/80-1b/validation-r1-p1.md`. Chaque prémisse relue au code : toutes confirmées, aucun finding réfuté.
  - **M-1** réactivation sans dialogue : son erreur va au bandeau (`LEASE_NOT_ARCHIVED` et verrou avec rechargement, autre échec
    sans) ; phrase du dialogue limitée à l'archivage ; cas E2E ajouté (AC-1, table du socle, AC-4). **M-2** garde 89-8
    (`account-autocomplete-retry-inventory.test.ts`, l. 55-56) nommée au socle : `loadError`/`onRetry` prescrits sur
    l'`AccountAutocomplete`, sonde 10/8 à 11/9 (huit avec `loadError`), fichier de test déclaré, « aucun fichier touché »
    réécrit (test hors module) ; fichier d'epic aligné. **M-3** protocole des mutations par type de test : `npm run build` après
    la mutation et après la restauration pour l'E2E, variante vitest, gate T5 sur SPA reconstruite (AC-5, T4, T5). **M-4**
    historique du loyer en `ui/table` (importé sous `Table`) ou en liste ; garde `tableaux-inventory` absente d'`epic/80`,
    rougira à l'intégration ; annonce à la 98-4 étendue à l'historique.
  - **L-1** gardes `link-class` et `e2e-selecteurs-traduits` au socle ; **L-2** guide « version du 2026-12-05 » ; **L-3** R474
    sur `epic/100` (départ R475), puces R457-R458 l. 699-700 ; **L-4** valeur 4,44 (5,55 prise, `products-vat-disabled.spec.ts`
    l. 30), phrase sur `validFrom` nuancée ; **L-5** `ListResponse` importée de `contacts.types.ts` (sept copies recomptées) ;
    **L-6** règle d'exclusion en modification retirée ; **L-7** bulle = `ui/tooltip` ; **L-8** `neutral` gardé, motif écrit,
    « à juger » retiré ; **L-9** note « Déjà réécrits » reprise à l'intégration, focus voisin avant Tab (AC-4).
  - **Écarts** : le fichier d'epic portait encore `baux-et-loyers.tex` (corrigé en `factures-recurrentes.tex`) ; l. 289-311 des
    clés `error-lease-*` (rapport : l. 290-311) laissée, sans effet. Aucune règle de produit changée ; une passe de validation
    suivante est à lancer (modèle différent d'Opus).
- 2026-12-10 — validation P2 (Sonnet) 0/0/1/4, remédiée ; rapport : `kesh-gate-logs/e80/80-1b/validation-r1-p2.md`. Prémisses relues
  au fichier. **M-1** : AC-3 reçoit, en liste de contrôle et aux sous-sections 2 et 5, les règles d'AC-1 omises (factures émises
  au nom de l'ancien locataire ; plus ancienne ligne sans *Retirer* ; confirmation d'archivage ; baux actifs seuls, case des
  archivés, tri ; historique trié par date) ; AC-1 et AC-2 relus en entier, ajoutés en plus : lecture seule de la fiche
  archivée avec « Réactiver », et le rechargement. **L-1** : « Factures récurrentes » au fichier d'epic (l. 65-66 et 84) et à la
  ligne 80-1b de `sprint-status.yaml` (YAML valide). **L-2** : un seul comportement, celui de `products/+page.svelte`
  (l. 502-507, 545-549, 565-568) : `OPTIMISTIC_LOCK_CONFLICT` propose de recharger (au clic), `LEASE_ARCHIVED` et
  `LEASE_NOT_ARCHIVED` rechargent d'office (comme `ILLEGAL_STATE_TRANSITION`), pour enregistrer, archiver et réactiver.
  **L-3** : quatre lignes d'AC-4 réindentées. **L-4** : M-verrou couvre `showCloseButton`. Remédiation par Sonnet 5.5.
- 2026-12-10 — Validation close (boucle du réalignement) : P1 Opus 0/0/4/9, P2 Sonnet 0/0/1/4, P3 Opus 0/0/0/5 ; remédiations Sonnet ; LOW de la P3 corrigés (texte seul) et vérifiés par grep, sans passe de plus. Questions Q-4 (attendre 98-5/98-6) et Q-5 (pagination) posées au Project Lead, recommandation : ne pas attendre, pas de pagination.

- 2026-12-10 — revue de code P1 (Opus) 0/0/4/11 ; remédiée (Sonnet 5.5, Opus 5.5 en signature des commits) ; rapport :
  `kesh-gate-logs/e80/80-1b/revue-P1.md`. Chaque prémisse relue au code avant correction ; tests rouges d'abord (vitest) ou
  mutation (E2E, `mutations.log`, section « Remédiation revue P1 »).
  - **M-1** : les trois renvois visent `sec:ajout-compte` (compte de produit), `sec:creer-groupes` (compte de regroupement) et
    `sec:carnet-d-adresses`, étiquette **posée** sur la section du carnet (aucune n'existait) ; `make fr` : 0 « undefined »
    aux journaux, 0 « ?? » au PDF aplati (PDF non commités, restaurés). **M-2** : `noticeMonths` non vide qui n'est pas un entier
    (`integerOf` rend `null`) est refusé sous le champ (`invalid-notice`, clé `leases-err-notice-months`, quatre locales) ; le
    serveur refuse déjà un entier hors de 0 à 24 (`field("noticeMonths")`, `kesh-core/src/leases/mod.rs` l. 260) ; manuel R556.
    **M-3** : l'échec de lecture des taux se dit par `notifyError` (fiche et liste, `leases-vat-load-error`) et le refus qui suit
    n'est plus « Choisissez un taux » mais `vat-unavailable` (`leases-err-vat-unavailable`). **M-4** : captures 15 (liste, marque
    « Taux désactivé »), 16 (fiche, champ vide et avis), 17a/17b/17c (dialogue ouvert, pendant l'envoi, avec son erreur) et 10
    reprise (conflit réel du serveur, « Conflit de version — la ressource a été modifiée », page propre), prises sur la base
    de l'E2E (`with-company`, noms inventés), thème clair. **Refus de compte et de contact archivé, non capturés** : ils passent
    par le même `fieldError` que « fin avant l'entrée » (capture 09), seul le texte du serveur change ; l'E2E les couvre.
  - **LOW** : **L-1** le manuel cite l'aide réelle ; **L-2** art. 257d CO : « par écrit », l'envoi recommandé n'étant qu'une
    preuve (aussi `facturation.tex` R458) ; **L-3** la date de fin ne vaut pas congé, le congé se donne par écrit (art. 266l CO),
    un bail de durée fixe prend fin à son terme sans congé (art. 266 CO) — les articles 266 et 266l ne sont lus que par leur
    résumé (réserve de la revue) ; **L-4** `disabled:cursor-not-allowed disabled:opacity-50` sur le sélecteur de TVA ;
    **L-5** le refus de la première ligne va à l'entrée (`startDate`) ; **L-6** liste en échec : un message, jamais « Aucun
    bail » ; **L-9** `/leases/abc` : « Fiche introuvable » sans appel ; **L-10** `onSubmitStart` efface le bandeau périmé
    (fiche et création) ; **L-11** garantie négative : « La garantie ne peut pas être négative » (zéro admis).
    **L-7** et **L-8** : angles morts assumés — la construction des options de TVA recopie celle de `products/+page.svelte`
    (une extraction dans `features/vat-rates` toucherait un troisième module : issue à ouvrir par l'orchestrateur) ; la branche
    « page devenue vide » et le retour à la première page à la coche des archivés ne sont prouvés que par `lastPageOffset`
    (fonction pure), sans E2E.
  - Compteur `i18n-keys` : sitesTotal **4417 → 4423** (+6, relevé par la garde). Gates ciblés : `npm run check` (0 erreur),
    `lint-i18n-ownership`, `test:unit` complet, `build`, `leases.spec.ts` (14 verts), `textes_coherents` (49), `langage-clair.py`
    (une phrase au-dessus du seuil, comme avant). Gate complet et E2E complet : à l'orchestrateur, au dernier commit. Une
    passe ciblée suit (la remédiation touche du code de production : `features/leases` et `kesh-i18n`).
- 2026-12-10 — revue de code P2 (Sonnet) 0/0/0/3 ; LOW corrigés en un lot, passe ciblée à suivre. **L-1** `validateLeaseForm`
  borne le préavis de 0 à 24 (même clé `invalid-notice`, aucun texte neuf) ; test `préavis (M-2)` étendu (25, -1, 100, trop
  grand), rouge quand la borne est retirée. **L-2** `shouldNotifyVatError` : pas d'avis des taux en lecture seule, ni quand la
  liste a échoué aussi (un seul avis sur `/leases`) ; test unitaire et E2E `leases.spec.ts` passé de 2 à 1 avis (E2E non rejoué ici).
  **L-3** non traité : voir le Dev Agent Record.


## Dev Agent Record

### Agent Model Used

Claude Sonnet 5.5 (relève d'Opus 5.5 en cours de story).

### Debug Log References

`kesh-gate-logs/e80/80-1b/` : `mutations.log`, `e2e-last.log`, `captures/` (15 captures, thème clair).

### Completion Notes List

Ce qui a tourné : `npm run check` (0 erreur), `lint-i18n-ownership` (vert), `vitest run` complet vert après recomptage des compteurs de garde (`i18n-keys` 4417/32, `i18n-libelle-en-dur` 194, `i18n-replis-objets` 49, retry-inventory 11/9/8), `npm run build`, `cargo nextest -p kesh-i18n` (43 verts), `cargo nextest -p kesh-api --test textes_coherents` (49 verts), `leases.spec.ts` complet (12 tests verts, sous `LANG=fr_CH.UTF-8`), `make fr` (compilation ; PDF non commités), `langage-clair.py` (deux phrases trop longues corrigées ; glossaire 0 terme à éviter ; 6 sous-sections, 0 erreur de structure, 68 marqueurs R518 à R585).
Ce qui n'a PAS tourné : le gate complet et l'E2E complet (à l'orchestrateur, sur idefix) ; clippy et fmt (aucun Rust touché, seulement des `.ftl`) ; les citations légales du chapitre (art. 257d, 257e, 266l, 269b, 269d CO ; art. 21 LTVA) n'ont pas été relues sur fedlex faute d'accès : à vérifier en revue.
Écarts : `FormField`, `NativeSelect`, `DateInput` absents de la branche (déclarés à la 98-5 et 98-6) ; garde de table de la 98-4 absente ; deux fichiers d'aide édités par scripts Python de remplacement (relus par les tests). Captures reprises à la revue P1 (15, 16, 17a-c, 10) : voir le Change Log ; absents : les refus de compte et de contact archivé (même `fieldError` que la capture 09). Les noms de contact des captures portent un prénom « Pia » issu du fixture.
Citations légales, P2 L-3 (2026-12-10) : art. 266 et 266l CO **non relus**. fedlex.admin.ch est servi par JavaScript : la lecture web ne rend que la page d'accueil (URL `eli/cc/27/317_321_377/fr` et son `filestore` HTML), sans le texte des articles. Aucune phrase du manuel n'a été changée ; la relecture sur fedlex (navigateur ou PDF officiel) reste à faire avant la release.
Marqueurs R : R518 à R585 (dernier relevé toutes branches : 517 sur `epic/99`).

### File List

`frontend/src/lib/features/leases/` (types, api, status-tone, helpers et son test, `LeaseForm`, `LeaseBanner`, `LeaseArchiveDialog`) ; `frontend/src/routes/(app)/leases/` (liste, `new`, `[id]`) ; `frontend/src/routes/(app)/+layout.svelte` ; `frontend/tests/e2e/leases.spec.ts` ; `crates/kesh-i18n/locales/*/messages.ftl` ; compteurs : `i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts`, `i18n-replis-objets.test.ts`, `account-autocomplete-retry-inventory.test.ts` ; manuel : `factures-recurrentes.tex`, `facturation.tex`, `annexes.tex`, `bienvenue-dans-kesh.tex`, `user-manual.tex`, `chapitres.txt`, `screenshots/baux-liste.png` ; la fiche.
| 2026-12-10 | L-3 de la revue P2 : la relecture des art. 266 et 266l CO à la source n'a pas pu se faire (fedlex exige JavaScript). L'orchestrateur a comparé la phrase du manuel (`factures-recurrentes.tex:149`, R561) au texte qu'il connaît : art. 266 al. 1 (bail de durée déterminée : fin sans congé à l'expiration), art. 266l al. 1 (congé d'un bail d'habitation ou de locaux commerciaux par écrit). Concordance, sans valeur de relecture à la source ; consigné comme tel. |
| 2026-12-10 | Revue de code P3, passe ciblée (Haiku, commit `c179a618c` seul) : 0/0/0/3 (L-A cas de test non discriminant, L-B ordre d'un import, L-C câblage prouvé par l'E2E seul) ; non corrigés, notés (code de test et cosmétique ; L-C couvert par l'E2E complet). **Boucle de revue close** : P1 Opus 0/0/4/11, P2 Sonnet 0/0/0/3, P3 ciblée Haiku 0/0/0/3. Gate complet et E2E complet lancés sur idefix à la tête `7e4723fff`. |
| 2026-12-10 | E2E complet sur idefix : cinq échecs neufs dans `sidebar-navigation.spec.ts` (`:407` AC6, `:714` et `:722` AC-B5 et AC-B5 bis, deux variantes chacun). Cause vérifiée au code et au journal : l'entrée « Factures récurrentes » (`href: '/leases'`, donc `data-testid` `nav-link-leases`, le slug se calcule depuis le href par `navTestid`) porte le groupe Quotidien de 11 à 12 entrées ; `QUOTIDIEN` ne la connaissait pas (AC6 : la dernière entrée attendue, `nav-link-bank-import`, n'était plus la douzième au Tab ; AC-B5 : `attendu: 11` contre 12 reçues). Produit sans défaut (ordre de tabulation et atteignabilité intacts). Correctif de la spec seule : `nav-link-leases` inséré après `nav-link-invoices` (ordre réel du menu) et `attendu: 12`. Rien n'est affaibli (même parcours, même décompte recompté). Rejeu local de `sidebar-navigation.spec.ts` et `leases.spec.ts` : 41 passed, 0 échec (sidebar-navigation + leases, `kesh-gate-logs/e80/80-1b/e2e-sidebar.log`). |
| 2026-12-11 | Gate complet sur le serveur d'exécution (run `20261211-060014`, tête `533ea54a2`, correctif des specs du menu compris) : gate-ci 7653 passés, 0 échoué ; frontend vert ; E2E 703 passés, 7 échoués (exactement les sept de la KF-029), 23 ignorés. **Story close.** |
