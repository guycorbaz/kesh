# Story 98.2 — Des couleurs définies, des filets gris et des textes d'état lisibles, partout

Status: done

Epic 98 (`planning-artifacts/epic-98-socle-interface.md`), release visée : v0.26.0 (18 décembre 2026, numéro provisoire). Issues : **#645**, **#996**, **#990**, **#1971**, **#1972** ; **#1866** se ferme comme doublon de #645. Aucune migration, aucun changement d'API, aucun libellé neuf, aucun chiffre changé.

## Story

En tant que **personne qui tient ses comptes dans Kesh**,
je veux **des écrans calmes, où les filets s'effacent, où les avertissements se lisent et où un lien se reconnaît toujours à la même couleur**,
afin de **lire mes chiffres sans fatigue et savoir ce qui se clique**.

## Vérification préalable

Faite le 2026-12-08 sur `0bce4284e` (98-1 comprise). Les cinq issues et #1866 sont ouvertes et **encore vraies au code** ; les deux seules corrections à leurs textes : le nom `danger` de #645 est déjà parti (31-1b), et les « 579 `text-muted` » de #1866 sont des `text-text-muted`, définis (`text-muted` n'apparaît que dans un commentaire, `features/settings/company-conflict.ts:173`).

**Étape 0 du développement** : relancer les commandes de § *Commandes* et recompter ; `git diff --name-only origin/main...<branche>` sur les branches actives pour § *Fichiers touchés* ; contrôler que la liste de fichiers de la TVA ne nomme ni `AccountingTooltip`, ni `IncompleteBanner`, ni `AccountInfo`, ni `LedgerIconLink`, ni `account-autocomplete-classes.test.ts` ; chercher les noms de couleur non définis sur **les branches actives des autres epics**, et sur celles du contributeur (TVA) si elles sont visibles (dernière commande de § *Commandes*) : la table de la garde étant vide, chacun ferait rougir la première fusion. L'orchestrateur l'annonce au contributeur.

Relevé du 2026-12-08, branches locales des Epics 68, 70, 72, 77, 80 et 91 à 96 : aucun nom de couleur non défini dans les lignes ajoutées ; seuls `stroke-width` et `text-anchor` (Epic 95), attributs SVG que C-11 règle. **Aucune branche de la TVA n'est visible** du dépôt.

## Ce qui se lit au code

Chemins relatifs à `frontend/src`, lignes de `0bce4284e`. Le rendu de Tailwind a été contrôlé avec son propre moteur (4.2.2, `candidatesToCss` et `compile`), sur l'`app.css` actuel et sur celui de § *Décisions* ; **aucun écran n'a été ouvert** hors des captures de la 98-1.

### 1. D'où viennent les filets noirs et les champs à bord noir

Deux causes, qui tombent sur la même règle. La remise à zéro de Tailwind 4 écrit `*, ::after, ::before, ::backdrop, ::file-selector-button { border: 0 solid; }`, **sans couleur** : une bordure prend alors celle du texte (`--color-text`, `#1e293b`).

- **a. Bordure écrite sans couleur** (`border-b` seul) : **156 balises dans 43 fichiers**, dont 53 `<tr>`, 40 champs et 36 boutons ou liens en forme de bouton ; le filet des sous-totaux des rapports, posé par `class:border-t` (`GroupedReportRows.svelte:155`), s'y ajoute. **Treize de ces 36 boutons** portent `text-primary` ou `text-destructive` : leur contour est donc aujourd'hui bleu ou rouge, non noir (liste en C-5). C'est le filet noir des Factures fournisseurs (`routes/(app)/supplier-invoices/+page.svelte:305` et `:330`), des Avoirs (`credit-notes/+page.svelte:50`, `:60`) et de son champ de recherche (`:267`).
- **b. Bordure d'une couleur non définie** : `border-input` (22 emplois) ne produit **aucune règle**. C'est le bord noir de la recherche, du contact et des dates des Factures, et de tout `ui/input` et `ui/select`.

À l'inverse, **101 champs** écrivent `border-border` (82 dans la balise, 19 par une constante de classe) : leur bord mesure **1,23:1**, trop pâle pour un champ (3:1 exigé, WCAG 1.4.11). D'où, sur la même ligne de filtres des Factures, des listes déroulantes pâles à côté de champs noirs.

### 2. Les douze noms de couleur employés et jamais définis

Relevé : 243 occurrences dans 74 fichiers, commentaires compris (trois : `company-conflict.ts:170` et `:173`, `account-autocomplete-classes.ts:7`). `app.css` est la seule source : il n'y a pas de fichier de configuration Tailwind. La table `NON_DEFINIS` de `components/ui/jetons-non-definis.test.ts` tient ces douze noms, plus `width` et `anchor`, qui sont des attributs SVG (#990). **L'inventaire est clos** : la garde échoue sur tout nom neuf.

| Nom | Occurrences (fichiers) | Effet réel aujourd'hui |
|---|---|---|
| `muted-foreground` | 74 (26) | les textes secondaires s'affichent dans la couleur du texte courant ; le texte indicatif d'un champ est à 3,05:1 |
| `input` | 33 (14) | bords de champ noirs ; aucun fond sur un champ désactivé |
| `background` | 32 (18) | fond transparent ; sans effet visible sur la page blanche |
| `muted` | 29 (19) | aucun survol sur les boutons `outline` et `ghost` ni sur les lignes de `ui/table` ; aucun fond sur les en-têtes (Contacts, Catalogue), la barre de filtres des Écritures, le pied des dialogues, les champs en lecture seule d'une facture scannée |
| `foreground` | 18 (12) | **infobulles sans fond** : leur texte se superpose à la page ; liseré des menus et dialogues à la teinte du texte |
| `warning-soft` | 15 (6) | avertissements cadrés d'orange, **sans fond** |
| `accent-foreground` | 14 (6) | voir `accent` |
| `ring` | 10 (4) | anneau de focus de 3 px à la couleur du texte, au lieu du bleu |
| `accent` | 9 (6) | l'élément survolé ou désigné d'un menu ou d'une liste `ui/select` **ne se voit pas** |
| `surface-hover` | 3 (3) | survol sans effet sur Avoirs, Paiements fournisseurs et Factures fournisseurs (captures `factures-fournisseurs-survol-*` de la 98-1) |
| `card` | 3 (2) | **fond transparent** des deux dialogues de la fiche d'une écriture et du cadre de saisie |
| `error-soft` | 3 (3) | erreurs de l'import bancaire cadrées de rouge, sans fond |

### 3. Textes d'état sous 4,5:1

Calcul WCAG 2 (`tests/e2e/helpers/contrast.ts`, mêmes formules). « Pire fond » : le fond le moins favorable où la classe s'emploie **sur la même balise**.

| Texte | Emplois (fichiers) | Avant, sur blanc | Avant, pire fond | Après, sur blanc | Après, pire fond |
|---|---|---|---|---|---|
| `text-warning` | 18 (11) | 3,19 | 2,86 (avertissement à 10 %, `InvoiceForm.svelte:1015`) | **7,09** | 6,38 |
| `text-success` | 9 (6) | 3,30 | 3,30 | **7,13** | 7,13 |
| `text-info` | 1 (1) | 2,77 | 2,77 | **7,56** | 7,56 |
| `text-error` | 43 (24) | 4,83 | 4,47 (erreur à 5 %, `login/+page.svelte:146`) ; 4,13 dès que `error-soft` existe | **6,47** | 5,54 |
| `text-text-muted` | 114 fichiers | 4,76 | 4,34 dès que `muted` existe (survol) ; 3,86 sur le gris des filets | **5,94** | 4,82 |

`text-text-muted` passe aujourd'hui presque partout : c'est **la définition des fonds gris qui le ferait tomber** sous le seuil (`ProductPicker.svelte:113`, marques des Paiements fournisseurs). Il se corrige donc ici.

Couleurs de la palette de Tailwind écrites en clair : seul `text-gray-400` (2,60:1) est sous 4,5:1 sur blanc, trois emplois sans texte à lire (`OpenItemsTable.svelte:110`, un tiret masqué aux lecteurs d'écran ; `ReportSelector.svelte:224` et `:234`, boutons désactivés, hors du critère).

**`PaymentStatusBadge`** (#1972), employé par la fiche d'une facture (`invoices/[id]/+page.svelte:1543`) et l'Échéancier (`invoices/due-dates/+page.svelte:613`) :

| État | Avant | Après (ton) |
|---|---|---|
| Payée | 2,79 | 6,49 (`success`) |
| En retard | 2,57 ; 2,35 sur la ligne teintée de l'Échéancier | 5,69 (`warning`, fond de C-6) |
| Impayée | 11,38 | 6,15 (`neutral`) |
| Partiellement payée | 10,76 | 7,15 (`info`) |

### 4. Les liens

147 liens relevés (`<a>`, `AccountLink`, `EntryLink`, `LedgerIconLink`), à la balise :

| Couleur | Nombre | Sites |
|---|---|---|
| **Indigo** par défaut | 38 | 22 `AccountLink`, 5 `EntryLink`, 11 `LedgerIconLink` (Rapports, Postes ouverts, réconciliation, plan comptable, devises, facturation, écritures, avoirs, factures) ; plus la ligne du plan comptable (`accounts/+page.svelte:660`) |
| **Bleu** (`text-primary`) | 70 | dont 2 logos et 1 lien en forme de bouton |
| **Couleur du texte**, souligné | 25, dans 16 fichiers | `InvoiceForm:1017` ; `BackupScheduleBanner:66` ; `BankImportUpload:452`, `:568` ; `BankProfileList:84` ; `FeeAccountMissingNotice:34` ; `ExchangeRateNoticesBanner:102` ; `FiscalYearChecks:271`, `:301`, `:350` ; `RevaluationPanel:413`, `:450`, `:515` ; `BankAccountsCard:59` ; `InvoiceSettlements:83` ; `ManualMatchModal:260` ; `TransactionSplitModal:536` ; `accounts:1018` ; `due-dates:600` ; `journal-entries/[id]:653`, `:667`, `:676`, `:692` ; `supplier-invoices/[id]:933`, `:1259` |
| Autre bleu (`text-blue-700`) | 1 | `shared/components/IncompleteBanner.svelte:19` |
| Ni lien de texte ni couleur propre | 12 | menu (3), boutons pleins (3), chevron d'une écriture (1), et les composants eux-mêmes (`button`, `AccountLink`, `EntryLink`, les deux appels internes de `LedgerIconLink`) |

Total : 38 + 1 + 70 + 25 + 1 + 12 = 147.

**Quatre sites seulement écrivent l'indigo d'un lien** : `shared/navigation/link-class.ts:16`, `features/reports/LedgerIconLink.svelte:41`, `features/reports/AccountInfo.svelte:55` (le « i » voisin, un bouton de même allure) et le test `features/reports/AccountLink.test.ts:46`, qui recopie la classe.

### 5. Le thème sombre

32 règles `dark:` dans 8 fichiers. Sans réglage, Tailwind les active **quand le système de l'utilisateur est en sombre**, alors que Kesh n'a pas de thème sombre. Une partie agit déjà (fonds `green-900`, `red-950` sur page blanche) ; définir `input` réveillerait les autres.

## Décisions

### De Guy

- **D1** (2026-12-05) : un composant par geste ; couleurs à sens fixe ; **une seule apparence de lien, bleue**. Cette règle remplace la couleur indigo de la décision D17 de l'Epic 55 ; son soulignement léger reste.
- **I2** (2026-12-05) : l'aspect doit être agréable.
- **Q2** (2026-12-08) : les couleurs et les filets changent **partout dès maintenant**, allure sobre (fond blanc, bleu actuel, filets gris fins, couleurs douces) ; captures montrées à Guy avant la 98-3.

### Choix de l'orchestration (à juger comme tels)

- **C-1. Tout se règle dans `app.css`.** Aucune des 156 bordures, des 101 champs pâles ni des 25 liens noirs ne se retouche à sa balise. Les écrans de la TVA changent d'allure sans qu'un de leurs fichiers soit modifié.
- **C-2. Les onze couleurs manquantes**, dans `@theme`, en hexadécimal :

| Jeton | Valeur | Pourquoi |
|---|---|---|
| `--color-foreground` | `#1e293b` | le texte courant |
| `--color-background`, `--color-card` | `#ffffff` | la page |
| `--color-muted`, `--color-surface-hover` | `#f1f5f9` | un gris de survol qui se voit ; texte courant 13,35:1 |
| `--color-muted-foreground` | `#566579` | un seul gris de texte secondaire (C-4) |
| `--color-accent` / `--color-accent-foreground` | `#dbeafe` / `#1e40af` | élément désigné d'un menu : bleu pâle, texte bleu, 7,15:1 |
| `--color-ring` | `#3b82f6` | le bleu de focus de la charte, 3,68:1 |
| `--color-warning-soft`, `--color-error-soft` | `#fbf1e6`, `#fce9e9` | la teinte qu'ont déjà les avertissements à 10 % (`bg-warning/10`) et les erreurs : un seul aspect d'avis |

- **C-3. Le douzième, `input`, a deux valeurs** : `--border-color-input: #7f8ea3` pour le bord (3,33:1 sur blanc, 3,19 sur `surface-alt`, 3,04 sur `muted`) et `--background-color-input: #f1f5f9` pour le fond d'un champ désactivé. Tailwind 4 lit ces espaces de noms avant `--color-*`. Une seule valeur donnerait un champ désactivé gris foncé.
- **C-4. Le texte d'état prend sa propre couleur**, par le même moyen : `--text-color-warning: #92400e`, `--text-color-success: #166534`, `--text-color-info: #075985`, `--text-color-error: #b91c1c`, `--text-color-text-muted: #566579`. Les jetons `--color-*` **ne bougent pas** : bordures d'avis, fonds teintés et graphiques gardent leurs couleurs, le manuel reste exact (« bordé d'orange »), et **aucun fichier de l'accueil (Epic 95) n'est touché** : le kickoff prévoyait une assertion à changer dans `homepage-charts.test.ts`, ce n'est plus nécessaire. La documentation de Tailwind cite peu ces espaces de noms : un test demande donc au moteur lui-même quelle variable chaque classe lit (T2), et une montée de version qui les retirerait rougit.
- **C-5. Filets, champs, liens et contours colorés**, quatre règles de base et une règle d'utilité :
  ```css
  @layer base {
    *, ::before, ::after, ::backdrop, ::file-selector-button { border-color: var(--color-border); }
    input, select, textarea { border-color: var(--border-color-input); }
    a:where(.underline) { color: var(--color-primary); }
    :where(button, a):is(.text-primary, .text-destructive) { border-color: currentColor; }
  }
  @layer utilities {
    :is(input, select, textarea).border-border { border-color: var(--border-color-input); }
  }
  ```
  Les règles de base cèdent à toute classe de couleur (`border-error`, `text-destructive`, `class:border-primary`). La dernière ne vise que la classe `border-border` d'un champ : un champ en erreur porte une autre classe, et les variantes (`aria-invalid:`, `focus:`) l'emportent par leur spécificité.

  **Les boutons et liens bleus ou rouges gardent leur contour** : un bouton « Annuler le lot » au contour gris perdrait son signal. La quatrième règle de base bat celle du gris par sa spécificité (une classe contre zéro) et cède à toute classe `border-<couleur>`, rangée dans la couche des utilités. Inventaire clos des **94** `<button>` et `<a>` du source qui portent l'une des deux classes :

  | Balises | Nombre | Effet de la règle |
  |---|---|---|
  | bordure sans couleur | **13** (7 bleues, 6 rouges) | contour inchangé |
  | aucune bordure | 81 | aucun |
  | bordure d'une couleur écrite | 0 | — |

  Les treize : `payment-batches/[id]/+page.svelte:353` (bleu), `:398`, `:439`, `:448` (rouges) ; `supplier-invoices/[id]/+page.svelte:954`, `:1088`, `:1098`, `:1133` (bleus), `:1106`, `:1272`, `:1321` (rouges) ; `journal-entries/[id]/+page.svelte:705` (bleu) ; `supplier-invoices/import/+page.svelte:594` (bleu).

  Hors de ces balises : aucun composant ne reçoit ces classes par `class` ; `linkClass="text-primary underline"` (quatre `AccountLink`) n'a pas de bordure ; les six variantes de `ui/button` écrivent toutes `border-transparent` ou `border-border`, dont `link`, seule à porter `text-primary` : la règle ne les change pas.

  **Éprouvé** le 2026-12-08, hors du dépôt, lors de la rédaction (la règle n'est pas encore dans `app.css` ; T2 refait l'épreuve par un test) : feuille produite par Tailwind 4.2.2, couleurs calculées par Chromium sur des balises portant les classes du source. Les treize ont la même bordure qu'aujourd'hui (`rgb(30, 64, 175)` ou `rgb(185, 28, 28)`) ; sans la règle, elles passent à `rgb(226, 232, 240)`. Un bouton sans ces classes ou en `hover:text-primary` devient gris ; `border-border` et `border-warning` l'emportent.
- **C-6. Le fond de la pastille `warning` passe de `#fef3c7` à `#fde68a`.** Aucun écran ne l'emploie encore. Sur la ligne teintée de l'Échéancier, l'ancien fond serait celui de la ligne : la pastille n'aurait plus de forme. Le nouveau la dessine à peine (1,12:1 de fond à fond ; 1,25 sur blanc) : **c'est le texte qui porte la lisibilité** (« En retard », 5,69:1 sur son fond), la forme n'est qu'une aide.
- **C-7. Le `dark:` devient inerte** : `@custom-variant dark (&:where(.dark, .dark *));`. Rien ne pose la classe `dark`. Les 32 règles restent écrites.
- **C-8. `PaymentStatusBadge` garde son nom et sa propriété `status`**, et rend un `StatusBadge`. Table `payment-status-tone.ts` : `paid` → `success`, `unpaid` → `neutral`, `overdue` → `warning`, `partial` → `info`, en `Record<PaymentStatus, StatusTone>` avec le type d'`invoice-helpers.ts` (le composant le redéclarait). L'`aria-label`, copie du texte visible, part.
- **C-9. Les liens** : `LINK_CLASS` = `text-primary underline decoration-primary/40 underline-offset-2 hover:decoration-current` ; les deux icônes de rapport prennent `text-primary hover:bg-primary/10 focus-visible:ring-primary` ; `IncompleteBanner` prend `text-primary`, sans variante de survol de couleur. Les 25 liens à la couleur du texte suivent par C-5.
- **C-10. L'infobulle comptable** : `AccountingTooltip.svelte:50` écrit sa seconde ligne en `text-muted-foreground`, soit 2,46:1 sur le fond foncé qui apparaît. Elle passe à `text-background/80` (9,87:1).
- **C-11. #990** : dans la garde, un mot **suivi de `=` et non précédé de `class:`** est un nom d'attribut, jamais une classe. Les entrées `width` et `anchor` partent ; la table devient **vide**, et l'assertion de montage « au moins un non résolu » se prouve désormais par une sonde synthétique.

## Effets sur tous les écrans

174 des 258 fichiers `.svelte` (hors tests) portent au moins un de ces sites : couleur non définie, bordure sans couleur, champ `border-border`, texte d'état ou texte secondaire. **Partout** : filets gris fins au lieu de noirs, champs à bord gris moyen, texte secondaire un peu plus soutenu, focus bleu, survol visible sur les boutons secondaires, menus à élément désigné visible, pied de dialogue gris pâle, infobulles à fond foncé.

| Écran | Ce qui change en plus | Fichier modifié ? |
|---|---|---|
| Factures, Factures fournisseurs (listes) | tous les champs de filtre de même allure ; filets gris ; ligne survolée en gris | non |
| Avoirs, Paiements fournisseurs | filets gris ; ligne survolée | non |
| Échéancier | pastilles de paiement ; « en retard » du résumé lisible ; numéro de facture bleu | `PaymentStatusBadge` |
| Fiche d'un lot de paiement | filets du tableau gris, champ de date ; **boutons bleu et rouges à contour inchangé** | non |
| Import de factures fournisseurs | 2 boutons à filet gris ; le bouton bleu garde son contour | non |
| Contacts, Catalogue | en-tête du tableau gris ; textes secondaires gris | non |
| Rapports | liens bleus ; filets gris, **lignes de total comprises** | deux icônes |
| Postes ouverts, réconciliation | liens bleus ; filets et champs | non |
| Import bancaire | avis à fond pâle | non |
| Comptes bancaires, Exercices, Devises, Paramètres | textes d'état lisibles ; champs | non |
| Accueil | liens des cartes bleus ; **graphiques inchangés** | non |
| Connexion, installation, mot de passe oublié | erreurs et avis lisibles ; champs | non |

**Écrans de la TVA du contributeur : aucun de leurs fichiers n'est modifié.** Emplois comptés au source (« sans couleur » = bordures de cause 1a).

| Écran | Fichiers | Ce qui change |
|---|---|---|
| Écritures : liste et saisie | `journal-entries/+page`, `JournalEntryForm`, `VatPurchaseAssistant`, `AccountAutocomplete`, `ConversionAssistant` | 24 emplois de couleurs jusque-là non définies : fond du cadre de saisie, barre de filtres et assistant en gris pâle, textes secondaires gris ; 4 boutons à filet gris |
| Fiche d'une écriture | `journal-entries/[id]/+page` | **les deux dialogues de contre-passation prennent un fond blanc** ; 4 liens noirs deviennent bleus ; le bouton bleu garde son contour |
| Saisie d'une facture | `InvoiceForm`, `ProductPicker` | champs ; avertissement de configuration lisible (2,86 → 6,38), son lien bleu ; survol des articles |
| Fiche d'une facture | `invoices/[id]/+page` | pastille de paiement ; filets du tableau des totaux ; infobulle d'envoi |
| Facture fournisseur : saisie, modification | `SupplierInvoiceForm`, `SupplierCreatePanel`, `SupplierInvoiceTotal`, `SupplierInvoiceNotice`, pages `new` et `edit` | 30 bordures sans couleur, surtout des champs, passent du noir au gris ; avis à fond pâle ; champs du QR en lecture seule sur fond gris |
| Facture fournisseur : fiche | `supplier-invoices/[id]/+page` | des 12 bordures sans couleur, 5 deviennent grises (2 filets, 3 champs) ; **7 boutons gardent leur contour** (4 bleus, 3 rouges) ; 2 liens bleus |
| Plan comptable | `accounts/+page` | liens bleus ; pastille « ambre » inchangée en thème clair |
| Taux de TVA ; Facturation | `settings/vat-rates/+page`, `settings/invoicing/+page` | champs et listes ; textes secondaires |
| Décompte de TVA | `VatReportView` | 4 filets gris ; liens de compte bleus |
| Revue des prestataires | `ProviderReviewPage` | champs (2) et texte secondaire |

## Critères d'acceptation

1. **AC1 — Toute couleur employée existe.** La garde `jetons-non-definis.test.ts` passe avec une table **vide** ; une classe de couleur sans définition, ajoutée n'importe où, la fait rougir.
2. **AC2 — Filets gris.** Un filet sans couleur écrite s'affiche en `rgb(226, 232, 240)`, sur toutes les listes. Une couleur écrite l'emporte (`border-warning`, onglet actif, champ en erreur) ; un bouton ou un lien bleu ou rouge garde un contour de la couleur de son texte (AC9).
3. **AC3 — Champs.** `ui/input`, un champ nu et un champ `border-border` ont le même bord, `rgb(127, 142, 163)`, à 3:1 au moins sur blanc, `surface-alt` et `muted`. Un champ en erreur garde son bord rouge, un champ au focus son bord et son contour bleus.
4. **AC4 — Survols et désignations visibles.** Une ligne de Factures fournisseurs, Avoirs et Paiements fournisseurs survolée prend `rgb(241, 245, 249)` ; l'élément désigné d'un menu prend `rgb(219, 234, 254)` ; une infobulle et les dialogues de la fiche d'une écriture ont un fond opaque.
5. **AC5 — Textes d'état lisibles.** `text-success`, `text-warning`, `text-info`, `text-error`, `text-text-muted` et `text-muted-foreground` mesurent 4,5:1 au moins sur blanc, `surface-alt`, `muted`, `warning-soft` et `error-soft`, calculés depuis `app.css`.
6. **AC6 — Pastilles de paiement.** Les quatre états passent par `StatusBadge`, à 4,5:1 au moins, libellés inchangés dans les quatre langues, sur la fiche et l'Échéancier.
7. **AC7 — Une seule couleur de lien.** Tout lien de texte est `rgb(30, 64, 175)`, souligné au repos. Aucune classe indigo sur un lien ou son icône. Le menu, les boutons et le chevron d'une écriture gardent leur allure.
8. **AC8 — Pas de thème sombre par accident.** Sur un système en sombre, les écrans sont les mêmes qu'en clair.
9. **AC9 — Rien d'autre ne change.** Bordures d'avis, fonds teintés, graphiques de l'accueil, boutons rouges pleins, libellés, `data-testid`. Les treize boutons et liens de C-5 gardent leur contour bleu `rgb(30, 64, 175)` ou rouge `rgb(185, 28, 28)`. **Aucun fichier d'écran de la TVA n'est dans le diff.**
10. **AC10 — Attributs SVG.** `stroke-linejoin="round"` ou `fill-rule="evenodd"` ne font pas rougir la garde ; `class:bg-inexistant={x}` la fait rougir.
11. **AC11 — Manuel et charte.** Les états de paiement et leurs couleurs sont au manuel ; la palette de la charte dit les valeurs du code.
12. **AC12 — Captures.** Les captures avant et après de T7, aux mêmes vues, existent, sont jointes et sont montrées à Guy avant la 98-3.

## Tâches

- [x] **T0 — Étape 0** : § *Vérification préalable*. Relever aussi les tests qui lisent ces classes ou couleurs (liste de départ en T6).
- [x] **T1 — Captures « avant »** (vues de T7), avant tout changement.
- [x] **T2 — Tests rouges d'abord**, commités rouges, chacun pour la bonne raison :
  - `components/ui/theme-contrastes.test.ts` (neuf) : AC5 et le 3:1 d'AC3, paires écrites en toutes lettres, valeurs lues dans `app.css`, **et `candidatesToCss` confirme que `text-warning` lit `--text-color-warning`, `border-warning` `--color-warning`, `border-input` et `bg-input` leurs deux valeurs** ; sonde : `#d97706` sur blanc est refusé ; inventaire clos des `text-<palette>` sous 4,5:1 sur blanc (les trois `text-gray-400`, avec leur motif). `jetonDans` (`tests/e2e/helpers/theme.ts`) ne lit que `--color-*` : cette garde lit **à part** `--text-color-*`, `--border-color-*` et `--background-color-*`, dans le même bloc (`blocTheme`), sans changer l'aide commune ;
  - `jetons-non-definis.test.ts` : table vidée, sondes d'AC10, sonde de montage ; vérifier par Tailwind que `dark:` se compile sans `prefers-color-scheme` (AC8) ;
  - `features/invoices/payment-status-tone.test.ts` et `PaymentStatusBadge.test.ts` (neufs) : table écrite en toutes lettres, ton et libellé de chaque état, aucun `aria-label` ;
  - `status-badge.test.ts` : fond de `warning` ; `pastilles-inventory.test.ts` : la ligne `PaymentStatusBadge` part, reste **28 pastilles dans 18 fichiers** ;
  - `link-class.test.ts` : aucun lien ni icône de lien en `indigo`, aucune autre couleur de texte qu'une liste close ; `AccountLink.test.ts:46` : classe neuve ;
  - `AccountingTooltip.test.ts` : la seconde ligne n'emploie plus `muted-foreground` ;
  - `tests/e2e/theme-couleurs.spec.ts` (neuf), couleurs **calculées par le navigateur** : AC2, AC3, AC4, AC7 sur Factures, Factures fournisseurs et une écriture ; **AC9 sur un lot de paiement créé** : « Télécharger le fichier » à contour bleu, « Annuler le lot » à contour rouge ; verts avant le changement, ils rougissent si l'on retire la règle de C-5 (mutation à jouer) ; AC8 par `page.emulateMedia({ colorScheme: 'dark' })` sur Contacts. jsdom ne charge pas `app.css` : ces AC ne se prouvent qu'ici.
- [x] **T3 — `app.css`** : C-2 à C-7, chaque valeur avec son contraste en commentaire.
- [x] **T4 — Les composants** : C-8 à C-10 ; `/design-system` montre les textes d'état, un champ dans ses trois écritures, les quatre états de paiement.
- [x] **T5 — Commentaires devenus faux** : `ui/button/button.svelte:17-18` (« jeton `ring` absent »), `company-conflict.ts:170-174` (« `bg-input` n'est pas un jeton » ; 4,55:1 devient 5,68:1), en-têtes de `jetons-non-definis.test.ts` et de `link-class.ts`, `DunningPausedBadge`, `ReminderNoEmailBadge` et `invoices.spec.ts:215` (« patron `PaymentStatusBadge` »), et `account-autocomplete-classes.test.ts:86`, dont le titre dit `accent` et `muted` « absents du thème : rendu nul » : le titre seul change (« ni accent ni muted : la désignation reste `primary` »), les assertions restent ; si la TVA modifie ce fichier, le titre attend son entrée. Greper le symptôme : `indigo`, `#645`, `non défini`. `account-autocomplete-classes.ts` (zone de la TVA) reste tel quel : voir *Angles morts*.
- [x] **T6 — Tests existants** qui lisent une couleur, à garder verts sans les changer : `destructive-buttons.spec.ts` (bordure et contour de focus), `exchange-rates.spec.ts:237` (la mention reste rouge), `reconciliation-group.spec.ts:145`, `reports-entry-documents.spec.ts:158`, `email-templates.spec.ts:207`, `homepage-charts.test.ts`, `ContactPicker.test.ts:490-530`, `account-autocomplete-classes.test.ts`, `company-conflict.test.ts`. `account-links-k9.spec.ts:82` bornait son contrôle axe à cause de `text-success` : corriger le commentaire, ne pas élargir.
- [x] **T7 — Recette visuelle** : avant et après, **mêmes vues, mêmes données**, 1440 px et 1280 px, thème clair, base de démonstration jetable, hors du dépôt (`kesh-gate-logs/s98-2/{avant,apres}/`) :
  - Factures (filtres compris) ; Factures fournisseurs, une ligne survolée ; Avoirs ; Échéancier avec les quatre états, dont « En retard » sur ligne teintée ;
  - Contacts et son dialogue de création ; un champ en erreur, un champ désactivé, un champ au focus ;
  - Rapports : bilan et balance (lignes de total), grand livre d'un compte ; Postes ouverts ;
  - **un lot de paiement créé, déjà téléchargé, ouvert par un administrateur** (« Libérer » ne paraît qu'alors) : boutons « Télécharger le fichier », « Libérer » et « Annuler le lot », contours bleu et rouges identiques avant et après ; import de factures fournisseurs, une facture à traiter ;
  - import bancaire avec un avis et une erreur ; Préparer la clôture ; connexion avec un avis ;
  - un menu ouvert, une liste `ui/select` ouverte, une infobulle comptable ; `/design-system` ; l'accueil ;
  - **contrôle de la TVA** : saisie d'une écriture avec l'assistant d'achat ouvert, fiche d'une écriture et son dialogue, saisie et fiche d'une facture, saisie (QR en lecture seule) et fiche d'une facture fournisseur, plan comptable, Taux de TVA, Facturation, décompte de TVA, revue d'un prestataire ;
  - Contacts sur un système en sombre, avant et après.

  À l'œil : les totaux des rapports se détachent-ils encore ? la pastille « En retard » se voit-elle sur sa ligne ? un champ désactivé se distingue-t-il ? **À montrer à Guy** : « Partiellement payée » a le bleu de « Validée » (*Angles morts*).
- [x] **T8 — Manuel et charte** :
  - `facturation.tex`, § `sec:echeancier`, règles : l'état de paiement se lit à une pastille (*Payée* verte, *En retard* jaune, *Partiellement payée* bleue, *Impayée* grise), le mot toujours écrit ; même pastille sur la fiche d'une facture validée. Numéro `% Rnnn` : le premier libre relu sur toutes les branches (R460 est pris) ;
  - `rapports-comptables.tex:359` (« Un lien se reconnaît à son soulignement léger, sans compter sur la couleur ») : reste vrai, inchangé ; `factures-fournisseurs-et-paiements.tex:914` (« bordé d'orange ») et `comptabilite-multi-devises.tex` (« en rouge ») aussi ;
  - `ux-design-specification.md`, § *Système de Couleurs* : les textes d'état, le bord des champs (« Bordures » cite les contours de champs, qui ont désormais leur couleur), le survol ; les ratios recalculés (14,63 et 5,94, au lieu de 13.5 et 4.6).
- [x] **T9 — Trier la table des pastilles** : dans `RESTE`, dire en commentaire pour chacun des 18 fichiers si ses pastilles disent un état (à déployer) ou une étiquette. Aucun autre écran converti.
- [ ] **T10 — Gates** : gate ciblé entre les passes ; gate complet et **E2E complet** au dernier commit de code : c'est la story qui touche tous les écrans. `sitesTotal` : aucun changement attendu.

## Commandes

Depuis `frontend/src` ; `grep` de base, tests exclus.

```sh
# Noms non définis : remplacer NOM
grep -rnP "(?<![A-Za-z0-9_-])(bg|text|border|ring|outline|fill)-NOM(?![A-Za-z0-9-])" --include=*.svelte --include=*.ts --exclude=*.test.* .
# Textes d'état
grep -rnP "(?<![\w-])text-(success|warning|info|error)(?![\w-])" --include=*.svelte --include=*.ts --exclude=*.test.* .
# Indigo
grep -rn indigo --include=*.svelte --include=*.ts --include=*.css .
# Règles dark:
grep -rnoP "dark:[^\s\"'\`]+" --include=*.svelte --include=*.ts --exclude=*.test.* .
# Étape 0 : classes de couleur ajoutées par une branche ; tout nom absent d'`app.css` est à régler
git diff origin/main...BRANCHE -- . | grep '^+' | grep -oP "(?<![\w-])(bg|text|border|ring|outline|fill|stroke|decoration|divide|placeholder)-[a-z][a-z-]*(?![\w-])" | sort -u
```

Les bordures sans couleur, les champs et les liens ont été comptés par l'arbre de `svelte/compiler` (une balise peut contenir un `>`), sur les `.svelte` hors `.test.` : attribut `class` portant `border`, `border-<côté>`, `border-<n>` (sauf `border-0`) ou `divide-…`, et aucune couleur `border-…`. Le kickoff disait 156 balises dans 42 fichiers : le relevé donne 156 dans **43**.

## Coupe éventuelle

**Non recommandée.** Presque tout tient dans `app.css`, et une coupe ferait prendre deux fois les mêmes captures et changer deux fois l'allure de tous les écrans. **Si la validation ou la revue recycle ses défauts**, la ligne de coupe est prête : **98-2a** (couleurs manquantes, filets, champs, `dark:` ; C-1 à C-3, C-5 sans les liens, C-7, C-10, C-11, **et `text-text-muted`**, que les fonds gris feraient tomber ; #645, #990, #1866), puis **98-2b** (textes d'état, pastilles de paiement, liens ; C-4, C-6, C-8, C-9 ; #996, #1971, #1972).

## Recoupements

| Epic | Fichiers communs | Conduite |
|---|---|---|
| **94** | `facturation.tex` ; sans être modifiés ici : `ui/dialog/dialog-footer.svelte` (94-1) et `invoice-helpers.ts` (94-3), dont la 98-2 importe le type `PaymentStatus` | le pied de dialogue retrouve son fond ; contrôler que le type garde son nom et ses quatre valeurs ; manuel : garder les deux côtés |
| **95** | aucun, par C-4 ; `facturation.tex` | `homepage-charts.*`, que l'Epic 95 modifie, reste hors du diff |
| **96** | `company-conflict.ts` (96-6), un commentaire ; `facturation.tex` (96-6) | le second arrivé résout ; manuel : garder les deux côtés |
| **80** | `facturation.tex` (80-1a) | garder les deux côtés |
| **89** et **90** | `facturation.tex` (les deux), `tests/e2e/invoices.spec.ts` (90) : **déjà dans `main`** (v0.25.0), donc dans la base de cette branche | rien ; leurs branches paraissent encore au `git diff` à trois points parce que `main` les a reçues par squash |
| **91** et **97** | aucun ; Paramètres et le menu changent d'allure | l'Epic 91 part du thème neuf |
| **92** | `AccountInfo`, `LedgerIconLink`, une classe chacun | Epic non commencé |
| **81 à 84**, gels du **88** (TVA) | aucun fichier de production ; un titre de test de leur zone (T5) ; l'allure de ses écrans (tableau ci-dessus) | l'annoncer dans le message de synchronisation : ses captures changeront ; une couleur non définie dans son code fera rougir la garde, dont la table est désormais vide |

## Angles morts assumés

- **Indigo hors des liens** : onglet actif des Rapports (`reports/+page.svelte:1762`), rupture d'exercice du grand livre (`GeneralLedgerView:393`), cadre et étiquette des Postes ouverts (`LetteringGroupPanel:55`, `ProposalsPanel:76`), focus d'un bouton de repli (`GroupedReportRows:164`). Ce ne sont pas des liens ; ils suivront leur écran.
- **Trois champs en `border-gray-300`** (`ReportSelector.svelte:121`, `:156`, `:168` ; 1,47:1) et **dix-sept champs sans épaisseur de bord** (`BankProfileForm`, 14 ; `BankProfileSelector`, `BankImportUpload` et `ManualStatementForm`, un chacun : leur classe dit `rounded border-border` sans `border`, ou ne dit rien ; recomptés au développement, la fiche disait sept ; les trois de `ReportSelector` n'ont pas d'épaisseur non plus) : couleur ou absence écrite à la balise ; avec le champ commun (98-5 et son déploiement).
- **Boutons secondaires** : leur contour reste à 1,23:1 ; leur texte suffit à les reconnaître, et le survol se voit désormais.
- **L'élément désigné d'une liste `ui/select`** se distingue par le fond (1,22:1) et la couleur du texte, sous 3:1 ; aujourd'hui, par rien.
- **Boutons à allure de lien** : onze, dont deux sans couleur et un rouge ; ce sont des actions, non des liens.
- **Contraste d'un texte sur le fond d'un ancêtre** : la garde tient des paires écrites, non chaque emboîtement ; les contrôles axe des E2E couvrent leurs écrans.
- Un commentaire d'`account-autocomplete-classes.ts` dira encore que `accent` n'est pas défini : fichier de la zone TVA, à corriger après l'entrée de ses epics.
- **« Partiellement payée » a le même bleu que « Validée »** (ton `info`) : les deux pastilles ne se côtoient sur aucun écran des factures clients (la liste dit l'état de la facture, la fiche et l'Échéancier l'état de paiement), et le mot est toujours écrit. Guy en juge sur les captures ; un autre ton ne changerait qu'une ligne de `payment-status-tone.ts`, et sa phrase au manuel.
- **Texte indicatif des champs** : les trois emplois de `placeholder:` (`ui/input`, deux ; `ui/select`, un) sont en `muted-foreground` et passent à 5,94:1. Une variante `placeholder:text-text-muted` ou `placeholder:text-warning` lirait aussi les couleurs de texte de C-4 (moteur interrogé).
- **`jetonDans`** garde les anciennes valeurs de `--color-*` : un test qui mesurerait par elle `text-warning` ou `text-text-muted` mesurerait une couleur qui n'est plus celle du texte. Aucun ne le fait aujourd'hui (quatre fichiers l'emploient).
- **Deux liens dont le contenu impose sa couleur** : le Plan comptable (`accounts/+page.svelte:659`, numéro gris et nom noir, soulignés de bleu) et la date des Dernières écritures de l'accueil (`RecentEntriesCard.svelte:36`, grise). AC7 n'y est donc pas tenu au sens strict. Solution la plus simple : retirer ces trois classes de couleur ; le premier est un écran de la TVA (C-1), les deux attendent.
- **Un champ et deux boutons de la réconciliation gardent un bord noir**, écrit à la balise (`border-text` : `reconciliation/+page.svelte:68`, `ReconciliationProposals.svelte:704`, `:990`).
- **Filet des totaux de la TVA** : `VatReportView.svelte` (`border-t` aux lignes 85, 95 et 131) garde le gris du bord par défaut ; écran de la TVA, domaine d'un contributeur. `border-text-muted` s'y ajoutera après l'entrée de ses epics.
- Les autres pastilles (28) gardent leur allure jusqu'au déploiement.

## Notes de version

- Une apparence plus calme sur tous les écrans : filets gris fins, champs tous de même allure, ligne survolée et élément de menu désigné visibles, infobulles et dialogues à fond plein.
- Les avertissements, erreurs et confirmations se lisent mieux ; tous les liens sont bleus.
- Échéancier et fiche d'une facture : l'état de paiement prend la même pastille que les listes (payée verte, en retard jaune, partiellement payée bleue, impayée grise).

## Fichiers touchés

Dans `frontend/src` : `app.css` ; `lib/features/invoices/PaymentStatusBadge.svelte` et `payment-status-tone.ts` (neuf) ; `lib/shared/navigation/link-class.ts` ; `lib/shared/components/{AccountingTooltip,IncompleteBanner}.svelte` ; `lib/features/reports/{AccountInfo,LedgerIconLink}.svelte` ; `routes/design-system/+page.svelte` ; commentaires seuls : `lib/components/ui/button/button.svelte`, `lib/features/settings/company-conflict.ts`, `DunningPausedBadge`, `ReminderNoEmailBadge` ; les tests de T2 ; un titre dans `lib/features/journal-entries/account-autocomplete-classes.test.ts`. Puis `frontend/tests/e2e/theme-couleurs.spec.ts` (neuf), `docs/manual/fr/chapitres/utilisateur/facturation.tex`, `ux-design-specification.md`.

Modules de production : **quatre** — le thème (`app.css`, avec sa page `/design-system`), `features/invoices`, `shared`, `features/reports`. Pas de découpage.

## Questions au Project Lead

Aucune. Q2 est tranchée ; l'allure se juge sur les captures, avant la 98-3.

## Dev Agent Record

**Modèle** : Opus 5.5. Journaux et captures dans `kesh-gate-logs/s98-2/`, hors du dépôt.

**Rouge puis vert**. Rouge commité (`6a579aa12`) : 55 tests unitaires rouges sur les fichiers ciblés (`rouge.log`), tous sur la couleur, la classe ou le ton attendu ; 6 des 7 tests de `theme-couleurs.spec.ts` rouges contre l'ancien build (`rouge-e2e.log`), AC9 vert comme prévu. Après le code (`74096315e`) : 211 verts sur les mêmes fichiers, 7 verts en E2E. Deux tests de la spec avaient un sélecteur faux après leur première assertion, corrigé au vert.

**Mutations** (`mutations.py`, `mutations.log`), sur `0c5b2d730`, restaurées par `git checkout`, fichier touché, arbre contrôlé propre : 16 jouées, **16 tuées**. Douze en unitaire : texte `warning` trop clair, `text-text-muted` non redéfini, bord des champs trop pâle, `ring` retiré, `dark:` rendu au système, fond de la pastille `warning`, ton de `partial`, `aria-label` revenu, lien indigo, icône indigo, infobulle en `muted-foreground`, couleur inexistante. Quatre en E2E, **dans un même build**, chacune faisant rougir son test : contours colorés (AC9), liens soulignés (AC7), champs `border-border` (AC3), `dark:` (AC8). La première règle de base (filets) est éprouvée par le rouge d'avant le code, non par une mutation.

**Contrôles**, sur `0c5b2d730` : `npm run check` 0 erreur, 30 avertissements ; `lint-i18n-ownership` réussi ; `test:unit` complet 7139 verts, 401 fichiers ; `build` réussi. `sitesTotal` inchangé.

**E2E ciblé** : 76 verts, 0 rouge (`theme-couleurs`, `destructive-buttons`, `exchange-rates`, `reconciliation-group`, `reports-entry-documents`, `email-templates`, `account-links-k9`, `invoices`), joués sur l'arbre devenu `74096315e` ; `theme-couleurs` rejoué seul sur `0c5b2d730`, 7 verts.

**Non lancés** : gate complet (`test-fast.sh`, `gate-ci.sh`, dont `textes_coherents`) et E2E complet, à l'orchestrateur : T10 reste ouverte. PDF du manuel non compilés.

**Captures** (base jetable, données inventées, thème clair) : 44 vues à 1440 et 1280 px, soit 88 fichiers dans `avant/` et 88 dans `apres/`, même jeu de données rendu avant chaque série ; page `avant-apres.html` pour Guy. Les vues à 1440 px ont toutes été ouvertes, en planches réduites ; à 1280 px, quatre seulement (Factures, Échéancier, lot de paiement, saisie d'une écriture).
- *Les totaux des rapports se détachent-ils ?* Oui, par le gras ; moins qu'avant, leur filet noir étant devenu gris pâle. À juger par Guy.
- *« En retard » se voit-il sur sa ligne ?* Oui, nettement.
- *Un champ désactivé se distingue-t-il ?* Oui : fond gris pâle et texte estompé.
- *À montrer à Guy* : « Partiellement payée » a le bleu de « Validée ».

**Écarts à la fiche et constats** :
1. La pastille « En retard » (`#fde68a`) se voit **jaune**, non orange. Aucune valeur changée : le manuel, les notes de version et les commentaires disent « jaune ».
2. Une ligne en retard de l'Échéancier a le fond `#fbf1e6` (`warning` à 10 %), non `#fef3c7` ; l'ancien fond de pastille s'y confondait tout de même (1,002:1), le nouveau s'en détache à 1,12:1.
3. Le manuel dit en plus qu'une facture réglée en partie garde « Partiellement payée » après l'échéance, le fond de sa ligne disant le retard (règle visible, absente de la fiche).
4. AC7 et AC3 : deux liens et dix-sept champs échappent au thème parce que leur balise en décide ; voir *Angles morts*.
5. `button-destructive.test.ts` et `i18n-keys.test.ts` : un commentaire devenu faux chacun, hors de la liste de T5.

**Fichiers** : ceux de § *Fichiers touchés*, plus les deux tests ci-dessus et les commentaires d'`invoices.spec.ts` et d'`account-links-k9.spec.ts`.

## Change Log

- 2026-12-08 — Fiche créée (`drafted`), Opus 5.5, sur `0bce4284e`. Aucun code, aucun test lancé ; inventaires par `grep` et par l'arbre de `svelte/compiler`, règles contrôlées par le moteur de Tailwind 4.2.2, contrastes calculés par la formule WCAG, non mesurés à l'écran.
- 2026-12-08 — **Validation P1** (Sonnet, passe complète, sur `17321b3a1`) : CRITICAL 0, HIGH 0, MEDIUM 1, LOW 4. Remédiation (Opus 5.5), fiche seule, tête de la 98-1 (`c80db3927`) reprise :
  - **V1-1 (MEDIUM)** : la règle du gris aurait décoloré le contour de treize boutons et liens bleus ou rouges. **Décision de l'orchestrateur : ils gardent leur contour**, par une règle de base à poser dans `app.css` (C-5), sans toucher leurs fichiers (C-5, AC2, AC9, tableaux d'effets, T2, T7). Règle éprouvée par Tailwind 4.2.2 et Chromium ; inventaire clos des 94 balises.
  - **V1-2 (LOW)** : recoupements complétés, **en partie écartés** : aucune branche de l'Epic 95 ne modifie `invoice-helpers.ts` ; les Epics 89 et 90 sont déjà dans `main` (`git diff origin/main epic/90-corrections-audit-interface -- frontend/tests/e2e/invoices.spec.ts` est vide). Ajouté : `facturation.tex` pour les Epics 80 et 96.
  - **V1-3 à V1-5 (LOW)** : bleu partagé de « Partiellement payée » consigné et à montrer à Guy ; raison de C-6 récrite ; `placeholder:`, `jetonDans` et le titre de test traités.
  - Étape 0 : recherche des couleurs non définies sur les branches des autres epics et du contributeur.
  - Passe suivante : **P2 ciblée, Haiku** (`98-2-validation-prompt-p2-ciblee.md`) : le patch est local, une règle d'`app.css` et du texte.
- 2026-12-08 — **Validation P2 ciblée** (Haiku, sur `74280c6d6`) : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 2, corrigés (deux formulations : épreuve faite hors du dépôt, règle à poser et non posée). Axes non exercés repris par l'orchestrateur : les trois `placeholder:` et `jetonDans` relus au code, recoupements des Epics 94, 95 et 96 rejoués, PDF versionnés des deux manuels cherchés (aucune mention du contour ou de la couleur d'un bouton). Validation terminée, `ready-for-dev`.
- 2026-12-08 — **Étape 0 du développement** (Opus 5.5, sur `0b4605460`) : les commandes rejouées rendent les décomptes de la fiche (douze noms, 243 occurrences dans 74 fichiers ; textes d'état 18, 9, 1 et 43 ; 114 fichiers en `text-text-muted` ; 32 règles `dark:` dans 8 fichiers). Branches actives des Epics 68, 70, 72, 77, 80 et 91 à 96, locales et distantes : aucun nom de couleur non défini ajouté, seuls `width` et `anchor` (Epic 95). Fichiers communs : `facturation.tex` (80, 94, 95, 96) et `company-conflict.ts` (96-6), comme prévu. Aucune branche de la TVA visible. `class:border-border` et une classe d'erreur ne se posent jamais ensemble sur un champ : la règle d'utilité de C-5 tient. Premier numéro de règle libre au manuel : R461. Statut `in-progress`.
- 2026-12-08 — **Développement terminé** (Opus 5.5) : tests rouges commités, `app.css`, pastille de paiement, liens, infobulle, `/design-system`, manuel, charte, tri des pastilles, captures ; 16 mutations tuées sur 16. Contrôles, écarts et constats au Dev Agent Record. Gate complet et E2E complet restent à lancer (T10). Statut `review`, prompt de revue `98-2-review-prompt-p1.md` (Sonnet, passe complète).
- 2026-12-08 — **Revue P1** (Sonnet, sur `5d0b797db`) : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 2 (#1971, #1972). Décision de Guy du 2026-12-08 après les captures : l'ensemble lui convient, « Partiellement payée » reste bleue, le trait des totaux se fonce. Remédiation (Opus 5.5) : **L1** `border-text-muted` aux filets de totaux de `BalanceSheetView` (3), `IncomeStatementView` (2, trouvés au grep du symptôme), `TrialBalanceView`, `AgedReceivablesView`, `GeneralLedgerView` et `class:border-text-muted` de `GroupedReportRows` ; `VatReportView` en angle mort ; **L2** `flex-col` sur `Tooltip.Content` d'`AccountingTooltip`. Tests `filets-totaux.test.ts` et `AccountingTooltip.test.ts` vus rouges (7 échecs) avant, verts après. Passe suivante : P2 ciblée, Haiku (`98-2-review-prompt-p2-ciblee.md`).
- 2026-12-08 — **Revue P2 ciblée** (Haiku, sur `d93d233a6` et la fusion `eb70a2364`) : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 1, corrigé : le filet de « Total des mouvements » (`GeneralLedgerView.svelte:626`) prend `border-text-muted` ; le test ne cherche plus `font-semibold`, qui lui cachait cette ligne (vu rouge sur elle, puis vert ; 510 tests de `features/reports`). Axes non exercés par la passe : capture du bilan, lue par l'orchestrateur (filets visibles) ; `VatReportView` reste l'angle mort déclaré.
- 2026-12-09 — **Revue P3 ciblée** (Sonnet, sur `5f7f2af90`) : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 0, boucle terminée. **Gate complet et E2E complet** sur idefix, même tête : 7479 tests Rust verts, 7146 tests Vitest verts, E2E 657 passés, 22 ignorés, 7 échecs, ceux de la KF-029 seuls. Statut `done`.
