# Epic 98 — Socle de l'interface : des écrans d'un seul tenant, lisibles et agréables

*Kickoff rédigé le 2026-12-08 (Opus 5.5), planification seulement : aucun code, aucune écriture sur GitHub.* Branche `epic/98-socle-interface`, partie de `origin/main` à `94e3c5b51` (v0.25.1, puis la brochure). Release visée : celle du **18 décembre 2026** (milestone v0.26.0, numéro **provisoire** jusqu'au tag). L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Aucune migration. Aucun changement de l'API. Aucune règle comptable.** Frontend et manuel seulement.

## But

Les briques communes de l'interface existent en partie, mais les écrans ne s'en servent qu'à moitié : le même état, le même montant, le même tableau changent d'allure d'une page à l'autre. L'epic pose les briques qui manquent, répare celles qui existent, et les montre sur **trois écrans pilotes**. Le reste de l'application suivra avec les epics qui touchent chaque écran et avec le nettoyage.

Deux exigences vont ensemble : l'écran se comprend mieux, **et il est plus agréable à regarder** (Guy, 2026-12-05). Chaque story se juge donc sur des captures avant et après, non sur ses seuls tests.

## Décisions de Guy

Toutes du **2026-12-05** (réponses à l'audit de l'interface, page de décision archivée au dossier de projet), sauf celles qui portent leur date.

| Décision | Contenu | Réponse |
|---|---|---|
| **C1** | Le socle : couleurs et contrastes ; formulaires qui disent quel champ corriger ; dialogues et messages ; pastilles d'état, montants et liens uniformes ; gabarit de page ; tableaux, listes déroulantes et dates au format suisse | approuvé |
| **D1** | Neuf règles : un composant par geste, avec un test qui interdit les éléments faits à la main ; deux niveaux de rouge ; un état = une pastille (brouillon gris, validée bleu, payée vert, annulée rouge atténué) ; couleurs à sens fixe ; montants à droite, chiffres de même largeur, séparateur ’ ; gabarit de page unique, bouton principal « + » à droite ; erreur sous le champ fautif, dates au format 04.12.2026 ; deux densités de tableau, texte de 12 px au moins, compteur « 1-N sur N » masqué s'il n'y a qu'une page ; une seule apparence de lien, bleue | approuvé |
| **D2** | Moins de six champs : un dialogue ; au-delà : une page. « Annuler » puis l'action, à droite. Pour les écrans neufs ou touchés, sans campagne | approuvé |
| **D3** | Icônes à bulle d'aide pour voir et modifier ; bouton texte pour tout geste rare, irréversible ou réservé à un rôle | approuvé |
| **D4** | Chaque **fiche** nomme son tiers et son état, et propose une action principale | approuvé ; **hors de cet epic**, qui ne touche aucune fiche |
| **S1** | Le socle pour la release du 18 décembre, sur deux ou trois écrans pilotes ; chaque epic d'écran passe ensuite ses écrans sur le socle | approuvé, avec : « Je me réserve le droit de changer les priorités et d'accélérer les développements le cas échéant. » |
| **I2** | Les points d'ergonomie s'ouvrent en issues chantier par chantier | approuvé, avec : « En plus de l'ergonomie, j'aimerais aussi que l'aspect graphique des pages soit agréable. » |
| **C11** | Textes en langage clair | approuvé, avec la demande de libellés courts, une bulle d'aide au besoin |
| **C12** | Mobile | « Pas de téléphone mobile pour l'instant » |
| **2026-12-08** | Avancer maintenant sur des écrans **non concernés par la TVA** ; l'Epic 91 (menus et Paramètres) attend la TVA | consigne de lancement |
| **Q1** (2026-12-08, 15 h 35) | Les trois écrans pilotes : Factures, Factures fournisseurs, Comptes analytiques | oui |
| **Q2** (2026-12-08, 15 h 35) | Les couleurs et les filets changent partout dès maintenant, allure sobre ; captures montrées à Guy avant de continuer | oui |
| **Q5** (2026-12-08, 15 h 35) | Ouvrir les neuf issues neuves ; story de solde à trois issues au plus | oui |
| **Release** (2026-12-08, 15 h 35) | L'epic part en v0.26.0 avec ce qui sera prêt | décidé |

La charte existe déjà : `ux-design-specification.md`, § *Visual Design Foundation* (palette sobre, police Inter, montants en graisse moyenne et `tabular-nums`, lignes de 48 px en mode Guidé et 36 px en mode Expert). L'epic l'applique ; il n'en invente pas une autre. Là où elle contredit D1 ou le contraste AA (succès, attention et information sous 4,5:1 en texte), la story 98-2 la corrige.

## Engagements

- **Issues ouvertes** : 810 au tag v0.25.1 (2026-12-07, reconstitué depuis `createdAt` et `closedAt`), 812 au kickoff (2026-12-08), dont **292 bugs** (`bug` ou `known-failure`).
- **Objectif de l'epic** : les trois bugs #645, #996 et #1893 corrigés, et #1866 fermée comme doublon de #645 après contrôle : **quatre bugs de moins**. #990 (dette) s'y ajoute. Un objectif, non une barrière. Les issues neuves proposées plus bas feraient monter le compte d'autant, puis se ferment avec l'epic.
- **P1** : aucun dans le périmètre.
- **Nouveauté visible** : trois écrans refaits et une apparence plus calme partout (filets gris, champs et survols).
- **Story de solde** : 98-8, dette des stories de l'epic seulement ; plafond : trois issues (Q5, décision de Guy du 2026-12-08).

## Ce qui existe, qui s'en sert, ce qui manque

Relevé au code de `94e3c5b51`, le 2026-12-08, dans `frontend/src` (268 fichiers `.svelte`). Les chiffres sont recomptés, périmètre dit ; **ils se recomptent encore à chaque fiche**, sur la base du moment.

| Geste | Ce qui existe | Qui s'en sert | Ce qui manque |
|---|---|---|---|
| **Couleurs** | `app.css`, bloc `@theme` ; garde `jetons-non-definis.test.ts` | toute l'application | douze noms de couleur employés et **jamais définis** (table `NON_DEFINIS`, hors les deux attributs SVG `width` et `anchor`) : Tailwind ne produit rien pour eux, en silence. `text-success` 3,30:1, `text-warning` 3,19:1 et `text-info` 2,77:1 sur blanc, sous le seuil de 4,5:1 |
| **Filets** | `--color-border` (gris clair) | les écrans qui écrivent `border-border` | 156 balises, dans 43 fichiers (recompté à la fiche 98-2), posent une bordure **sans couleur** : elle prend celle du texte. C'est l'origine des filets noirs des Factures fournisseurs et des Avoirs |
| **Pastille d'état** | cinq petits composants de domaine (`PaymentStatusBadge`, `DunningPausedBadge`, `ReminderNoEmailBadge`, `ReminderTerminalBadge`, `ScoreBadge`) ; aucun composant commun | le reste à la main : 35 balises de forme pastille dans 25 fichiers (motif `rounded… px-… py-0.5`) | un composant, une table des états. « Payée » et « En retard » de `PaymentStatusBadge` mesurent 2,79:1 et 2,57:1 |
| **Montant** | `formatSwissAmount` et ses enveloppes (réunies par la 94-3) | `font-mono` : 208 emplois dans 60 fichiers ; `tabular-nums` : 54 dans 11 | un composant de présentation |
| **Lien** | `LINK_CLASS`, `AccountLink`, `EntryLink`, garde `link-class.test.ts` | comptes et écritures | une seule couleur : `LINK_CLASS` est en `indigo-700`, les autres liens en `primary`. **Le « violet déjà visité » de l'audit n'existe pas** : aucun style `:visited` dans le code, c'est cet indigo |
| **Titre de page** | rien | 62 `<h1>` dans 61 fichiers, dont 55 en `font-semibold` et 7 en `font-bold` | `PageHeader` |
| **Pagination, liste vide** | rien | neuf écrans l'écrivent à la main (#1525) | `Pagination`, `EmptyState` |
| **Tableau** | `ui/table` | **3 fichiers** (Utilisateurs, Exercices, `/design-system`) ; **55 autres** écrivent leur `<table>` à la main | densité (les hauteurs de ligne Guidé et Expert d'`app.css` ne servent qu'à `/design-system`), `scope="col"` (32 en-têtes sur 345 le portent), tri au clavier |
| **Champ** | `ui/input` (44 fichiers), `ui/select` (7 fichiers) | `<select>` natif : 101 dans 43 fichiers ; `<input>` brut : 148 dans 45 | un champ avec libellé, aide et erreur reliés ; une seule apparence |
| **Date** | `formatSwissDate` pour l'affichage ; `date-filtre.ts` pour les filtres | 45 champs `type="date"` dans 28 fichiers | une saisie au format suisse ; `bits-ui` 2.16.5 et `@internationalized/date`, déjà présents, fournissent `DateField` |
| **Dialogue** | `ui/dialog` (37 fichiers) | `UnsavedChangesDialog` passe par `bits-ui` | deux dialogues faits à la main, page d'une écriture (#1848) : écartés, voir plus bas |
| **Message** | `notify.ts` (93 appels à `notifyError`) et `toast.*` directs (110 appels, `notify.ts` compris, dont 63 `toast.error`) | 4 s pour un succès, 6 s pour une erreur par `notify.ts` | une erreur qui reste lisible (#1893) |
| **Page de référence** | `/design-system` | développeurs | les briques neuves s'y ajoutent, story par story |

Trois affirmations de l'audit **ne tiennent pas** au code et ne sont pas reprises : le lien violet « visité » (ci-dessus) ; `#94a3b8` pour le bord des champs « à 3:1 au moins » (il mesure 2,56:1) ; « environ 579 `text-muted` sans effet » de #1866 (ce sont des `text-text-muted`, définis et corrects).

## Écrans pilotes (trois, Q1 acceptée par Guy le 2026-12-08)

| Écran | Pourquoi lui | Ce qu'il éprouve |
|---|---|---|
| **Factures** (`/invoices`, la liste) | l'un des écrans que l'utilisateur ouvre le plus ; aujourd'hui, rien n'y distingue à l'œil une facture validée d'une annulée | pastille, montant, gabarit, tableau, tri, pagination, icônes de ligne, filtres de date |
| **Factures fournisseurs** (`/supplier-invoices`, la liste) | ouvert souvent ; **le gain visuel y est le plus net** : filets noirs, bouton et champ faits à la main | pastille, montant, gabarit, tableau, recherche, pagination ; une ligne s'ouvre à la souris seulement |
| **Comptes analytiques** (`/settings/projects`) | petit (306 lignes), sans montant ni TVA ; un formulaire dont l'erreur ne dit pas quel champ corriger | formulaire, liste déroulante, dates, dialogue, état « archivé » |

Aucun de ces trois fichiers `+page.svelte` n'est modifié par une branche d'epic ou de story active, ni déclaré par un fichier d'epic en cours (contrôle plus bas). Les deux listes ne montrent que le total TVA comprise et ne calculent rien.

**Écrans écartés.**

| Écran | Raison |
|---|---|
| Saisie d'écriture et liste des Écritures (pilote proposé par l'audit) | `JournalEntryForm`, `VatPurchaseAssistant` : TVA du contributeur ; la liste porte le formulaire |
| Formulaire de facture (pilote proposé par l'audit) | `InvoiceForm` : TVA du contributeur, puis 94-3b et 96-3 |
| Fiche d'une facture | 94-1, 94-3, 94-8 et 95-2 ; chantier « Factures et rappels » (D4) |
| Facture fournisseur : fiche, saisie, édition, import | 94-1 et 94-3b ; la saisie porte des lignes de TVA |
| Accueil | Epic 95 |
| Carnet d'adresses | 94-3b (#1531, #1779) et 91-2 (`ContactPersonsManager`) |
| Utilisateurs | 94-3b et 91-1a1 (devient un onglet) ; #1777 à part |
| Comptes bancaires | 94-1, 96-4, 91-2 |
| Plan comptable ; Échéancier ; Journal d'audit ; Clés API | 94-1 ; 94-3 pour les trois autres |
| Articles | taux de TVA de l'article ; Epic 70 |
| Rapports | 94-2, Epic 92, rapport de TVA |
| Exercices comptables | 95-1 (contrôles de clôture), 91 (verrou de période) |
| Paramètres, Facturation, Taux de TVA, Rappels débiteurs, menu, en-tête | Epics 91 et 97, TVA |
| Revue des prestataires (PayPal, Wise, Stripe) | domaine du contributeur, TVA, 96-2 |
| Avoirs | libre et petit (76 lignes), mais n'éprouve rien de plus que les deux listes : **premier écran du déploiement** |
| Paiements fournisseurs, Rappels (liste), Groupes de comptes | libres, moins ouverts ou plus particuliers ; au déploiement |

## Stories

Huit, solde comprise. Chacune touche au plus cinq modules de production.

| Story | Contenu | Issues | Modules (production) |
|---|---|---|---|
| **98-1-pastille-et-montant** | `StatusBadge` et sa table des états, `Amount` ; sur Factures et Factures fournisseurs | neuve #1970 | `components/ui`, `app.css`, pages `invoices` et `supplier-invoices` |
| **98-2-couleurs-filets-et-contrastes** | les couleurs manquantes définies, les filets gris partout, les textes d'état lisibles, les liens d'une seule couleur ; `PaymentStatusBadge` sur `StatusBadge` ; garde des contrastes (celle des pastilles est livrée par la 98-1, la 98-2 la raccourcit) | #645, #996, #990 ; #1866 (doublon) ; neuves #1971, #1972 | `app.css`, `shared` (liens, infobulle, bandeau), `features/invoices` (un composant), `features/reports` (deux icônes) |
| **98-3-gabarit-de-page** | `PageHeader`, `Pagination`, `EmptyState` ; sur les trois pilotes | neuve #1973 (les pilotes ; #1525 garde le déploiement) | `components/ui`, trois pages, `kesh-i18n` |
| **98-4-tableau-commun** | `ui/table` : densité, `scope`, en-tête triable au clavier, ligne qui s'ouvre au clavier, icônes de ligne à bulle d'aide (D3) ; sur les deux listes ; garde des `<table>` hors composant | neuves #1974, #1975, #1976 | `components/ui`, deux pages, `kesh-i18n` |
| **98-5-formulaire-qui-dit-ou-corriger** | `FormField` (libellé, aide, erreur reliée, focus sur le premier champ fautif), liste déroulante habillée ; sur Comptes analytiques, selon Q3 | neuve #1977 | `components/ui`, page `settings/projects`, `kesh-i18n` |
| **98-6-champ-de-date-suisse** | `DateInput` (04.12.2026) ; sur Comptes analytiques et les filtres des Factures ; garde des `type="date"` restants | neuve #1978 (les pilotes ; #1897 garde le déploiement) | `components/ui`, `shared/utils`, deux pages, `kesh-i18n` |
| **98-7-erreurs-qui-restent** | un message d'erreur reste jusqu'à ce qu'on le ferme ; bouton de fermeture traduit ; « Erreur » dit au lecteur d'écran | #1893 | `shared/utils` (`notify.ts`), `routes/+layout.svelte`, `kesh-i18n` ; les 63 `toast.error` directs, si le réglage ne peut se faire en un point |
| **98-8-solde-dette-epic** | dette des stories de l'epic seulement | — | — |

Deux stories portent plusieurs issues. La 98-2 tient une seule cause (le thème) et un seul fichier central ; la 98-4 tient un seul composant. **Si la validation de l'une recycle ses défauts, elle se découpe aussitôt** : 98-2 en « couleurs manquantes et filets », puis « contrastes et liens » ; 98-4 en « tableau », puis « clavier ».

### Ordre

1. **98-1**, petite et sans effet hors de ses deux écrans : elle pose le motif (un composant, sa table, ses tests, ses captures).
2. **98-2**, seule à changer **tous** les écrans : elle passe tôt, pour que les captures des suivantes partent du bon thème. **Les captures des 98-1 et 98-2 se montrent à Guy avant la 98-3** (Q2).
3. **98-3**, puis **98-4** (mêmes pages, l'une après l'autre).
4. **98-5**, puis **98-6** (même page).
5. **98-7**, indépendante : elle peut se faire pendant une attente, après l'entrée de l'Epic 94 (même ligne de `routes/+layout.svelte`).
6. **98-8**.

**Si le 18 décembre ne tient pas**, l'epic se réduit, il ne retarde pas la release (§ *Cadence*) : sortent d'abord la 98-6 (la plus risquée : la saisie d'une date au clavier), puis la 98-7, puis la 98-4. Les 98-1, 98-2 et 98-3 forment le plus petit epic qui se voie. Estimation : environ une semaine si deux stories avancent en parallèle (98-5 et 98-7 ne partagent aucune page avec la voie des listes) ; sans cela, la réduction est probable.

### Chaque story, en plus de ses critères

- **Tests rouges d'abord**, commités rouges.
- **Recette visuelle** : captures avant et après de chaque état, à 1440 px et 1280 px, thème clair, base de démonstration jetable ; hors du dépôt, dans `kesh-gate-logs/s98-N/`. Les captures de l'audit (v0.24.0) ne valent pas « avant » : la liste des Factures a changé depuis (total TTC, v0.25.0).
- **Garde de récidive** (D1, règle 1) par **ensemble clos** des fichiers non encore passés au composant, sur le modèle de `boutons-rouges-inventory.test.ts` : la liste ne peut que raccourcir, une entrée neuve s'écrit avec son motif.
- **`/design-system`** montre la brique.
- **Tâche manuel** : toute règle visible y est écrite, et les mots du manuel suivent l'écran.

## Hors périmètre

- Le menu, l'en-tête, Paramètres, la page courante marquée, le lien « Aller au contenu », la recherche inerte (#1882) : Epic 91 et sa suite.
- Les fiches (D4), « payée ou non » dans la liste des Factures : chantier « Factures et rappels ». L'API de la liste donne déjà `amountDue` et `paidAt`, mais la colonne est une question de contenu, non de socle.
- **#1848** (dialogues faits à la main de la page d'une écriture), **#1891** et **#1892** (champs Débit et Crédit) : C1 les nommait, mais leurs écrans sont ceux de la TVA ou de la 94-3b. Ils attendent, avec leur milestone à revoir par l'orchestrateur (v0.26.0 pour #1891 et #1892).
- **#1727** (« Close ») : faite par la 94-1.
- **#648** (cinq boutons rouges) et **#1526** (dialogues de confirmation) : écrans non pilotes.
- **#968** (aide au survol) : epic à part ; la 98-4 pose seulement la bulle des icônes de ligne.
- La palette des graphiques de l'accueil : Epic 95.
- Le thème sombre et le téléphone.

## Lancement (synchro)

*Forme fixe du CLAUDE.md § Fusions et fichiers communs, objet « [Kesh synchro] Epic 98 : début » ; aucun courriel n'est envoyé par ce fichier.*

- **Périmètre et issues** : #645, #990, #996, #1866, #1893, et les neuves #1970 à #1978 (N1 à N9, ouvertes le 2026-12-08 avec l'accord de Guy).
- **Fichiers et modules touchés** : `frontend/src/app.css` ; `frontend/src/lib/components/ui/` (neufs : `status-badge`, `amount`, `page-header`, `pagination`, `empty-state`, `form-field`, `date-input` ; modifiés : `table`, `input`, `select`, gardes) ; `frontend/src/lib/shared/navigation/link-class.ts` ; `frontend/src/lib/shared/components/{AccountingTooltip,IncompleteBanner}.svelte` (98-2) ; `frontend/src/lib/shared/utils/{notify,date-filtre}.ts` ; `frontend/src/lib/features/invoices/PaymentStatusBadge.svelte` ; `frontend/src/lib/features/reports/{AccountInfo,LedgerIconLink}.svelte` ; `frontend/src/routes/+layout.svelte` (98-7) ; `frontend/src/routes/design-system/+page.svelte` ; les trois pages pilotes et leurs tests ; catalogues i18n ; manuel utilisateur (`facturation.tex`, `factures-fournisseurs-et-paiements.tex`, `comptabilite-analytique.tex`) ; `ux-design-specification.md` (palette, 98-2).
- **Migration** : aucune. **Contrat de l'API** : inchangé.
- **Release visée** : celle du 18 décembre 2026.
- **Dépendances** : aucune bloquante pour la 98-1 à la 98-6. La 98-7 vient après l'Epic 94. **Bloque** : rien ; les epics d'écrans à venir s'appuieront dessus.

### Recoupements (contrôlés le 2026-12-08)

Méthode : `git diff --name-only origin/main...<branche> -- frontend` sur les branches locales et poussées des Epics 68, 70, 72, 77, 80 et 91 à 96 et de leurs stories, puis lecture des fichiers déclarés par les fichiers d'epic et les fiches.

| Epic | Fichiers communs | Conduite |
|---|---|---|
| **94** (nettoyage) | 94-1 (close) : `ui/dialog/*`, `routes/+layout.svelte` (`Toaster`). 94-3 (revue close) : `supplier-invoice-helpers.ts`, `invoice-helpers.ts`, `shared/utils/amount-format.ts` (neuf). 94-3b : `contacts`, `users`, et l'avis commun `WarningNotice` | les pilotes **appellent** ces aides sans les modifier ; `Amount` reçoit un texte déjà formaté, donc ne dépend pas de la 94-3. La 98-7 attend l'Epic 94. La 98-3 ne touche pas `contacts` ni `users` |
| **95** (accueil) | `facturation.tex` (98-2) ; aucun fichier de code : la 98-2 donne aux textes d'état leur propre couleur sans changer `--color-success` ni `--color-text-muted` (C-4 de sa fiche) | manuel : garder les deux côtés ; les couleurs des graphiques ne changent pas |
| **96** (corrections P2) | aucun des pilotes ; 96-3 : `InvoiceForm` ; 96-6 : `company-conflict.ts` (un commentaire, 98-2) et `facturation.tex` | le second arrivé résout |
| **91** et **97** (menus, Paramètres) | aucune page pilote dans leurs fiches ; la 91-1b (#1883, droit de lecture) peut toucher `settings/projects/+page.ts`, la garde de rôle ; la 91-2 modifie `ContactPicker`, que la liste des Factures emploie ; la 91-1a1 crée un composant d'onglets dans `components/ui` | la 98-5 modifie `+page.svelte`, jamais `+page.ts` ; l'Epic 91 vient après et prend le socle |
| **92** (rapports) | `features/reports` : deux icônes de lien (98-2) | Epic non commencé ; un jeton de couleur par fichier |
| **70** et **80** | 80 ajoute un écran `leases` et une entrée de menu | `facturation.tex` (80-1a) : garder les deux côtés ; son tableau neuf passera par `ui/table` ou s'inscrira à la garde de la 98-4 : **à annoncer** |
| **72** (comptes clients, au cadrage) | prévoit de distinguer projet et compte analytique | l'écran Comptes analytiques garde son objet ; rien aujourd'hui |
| **81 à 84**, gels du **88** (TVA, contributeur) | réponse de son agent du 2026-12-08, qui liste les fichiers du frontend que ses epics touchent : **aucun des trois pilotes** (il touche le détail des factures, la création, la modification et le détail des factures fournisseurs, non leurs listes), ni `app.css`, ni `components/ui` | éviter `JournalEntryForm`, `AccountAutocomplete`, le plan comptable et la revue des prestataires jusqu'à l'entrée de ses epics (PR des Epics 81 à 83 annoncée pour le 10 ou le 11 décembre). Ses écrans changeront d'apparence (filets, champs) sans changer de code ; ses boutons et liens bleus ou rouges gardent leur contour. **À lui annoncer** : après la 98-2, une couleur non définie fait rougir la garde |
| tous | catalogues i18n, manuels, `sprint-status.yaml`, compteur `sitesTotal` | un bloc chacun ; les compteurs se recomptent |

## Risques

- **La 98-2 change tous les écrans d'un coup.** C'est son but, et son risque : champs, menus, infobulles, survols. Parade : valeurs mesurées une à une, captures d'une dizaine d'écrans (dont un de la TVA et la réconciliation), E2E complet, et les règles `dark:` (32 emplois, 8 fichiers) rendues inertes, car Kesh n'a pas de thème sombre et elles s'activeraient chez un utilisateur dont le système est en sombre.
- **Un champ dont le bord devient trop pâle** : le bord des champs doit rester à 3:1 au moins ; il ne prend pas la couleur des filets.
- **Deux apparences pendant le déploiement** : la liste aura la pastille neuve, la fiche l'ancienne. Assumé et borné : l'ensemble clos des gardes dit ce qui reste.
- **Les E2E qui lisent une classe, un rôle ou une couleur** : à relever par story avant d'écrire (`toHaveClass`, `toHaveCSS`, `getByRole('row')`), le gate E2E complet faisant foi.
- **La saisie des dates** : 45 champs remplis par les E2E en ISO ; seuls les pilotes changent.
- **Le goût** : « agréable » se juge à l'œil. Parade : Guy voit les captures des deux premières stories avant que le motif se répète.

## Issues

Recherche du 2026-12-08, `gh issue list --state all` (1444 issues, une lecture), sur les titres puis les corps. **Aucune n'a été ouverte, modifiée ni commentée.**

### Existantes, à reprendre dans l'epic

| Issue | Prio | Story | Remarque |
|---|---|---|---|
| #645 | P3, bug | 98-2 | couleurs non définies |
| #1866 | P4, bug | 98-2 | même défaut que #645 ; à fermer comme doublon, preuve à l'appui |
| #996 | P3, bug | 98-2 | avertissement à 3,19:1 ; au milestone « Plus tard », à ramener |
| #990 | P3, dette | 98-2 | la garde prend un attribut SVG pour une couleur ; même fichier |
| #1893 | P3, bug | 98-7 | erreurs qui disparaissent ; au milestone v0.26.0 |

### Existantes, voisines, non reprises

#1525 (pagination : reste le déploiement), #1897 (dates : idem), #1526, #648, #968, #1584 (choisir le statut dans la liste des fournisseurs), #1848, #1891, #1892, #1882. Et deux défauts de **comportement** du formulaire des Comptes analytiques, au milestone v0.26.0, sans story trouvée dans les epics en cours : **#1369** (conflit de version qui reboucle) et **#950** (date refusée affichée « Erreur serveur (422) », formulaire de lot compris). Ils demandent chacun leur story ; si l'orchestrateur les confie à un autre epic avant le 18, la 98-5 partage leur page.

### Neuves, ouvertes le 2026-12-08 (v0.26.0)

| N° | Titre | Étiquette, priorité | Story |
|---|---|---|---|
| N1, #1970 | Listes des factures et des factures fournisseurs : une pastille d'état et des montants de même forme | enhancement, P3 | 98-1 |
| N2, #1971 | Liens de compte et d'écriture en indigo, les autres liens en bleu | enhancement, P4 | 98-2 |
| N3, #1972 | Pastilles « Payée » et « En retard » : contraste de 2,79:1 et 2,57:1, sous le seuil de 4,5:1 | bug, P3 | 98-2 |
| N4, #1973 | Titre de page, pagination et liste vide : composants communs, sur trois écrans | enhancement, P3 | 98-3 |
| N5, #1974 | Composant de tableau : densité, en-têtes `scope`, sur les listes de factures | enhancement, P3 | 98-4 |
| N6, #1975 | Liste des factures : le tri des colonnes ne se fait pas au clavier (`<th onclick>`, trois en-têtes ; l'Échéancier en a quatre, hors epic) | bug, P3 | 98-4 |
| N7, #1976 | Factures fournisseurs : une ligne ne s'ouvre pas au clavier (`<tr onclick>` sans lien ; Avoirs et Paiements fournisseurs aussi, hors epic) | bug, P3 | 98-4 |
| N8, #1977 | Comptes analytiques : l'erreur du formulaire ne dit pas quel champ corriger | enhancement, P3 | 98-5 |
| N9, #1978 | Champ de date au format suisse : composant et premiers écrans | enhancement, P4 | 98-6 |

#1975 et #1976 se bornent aux pilotes, pour qu'aucune issue ne se résolve par morceaux ; les sites hors epic (Échéancier ; Avoirs et Paiements fournisseurs) demanderaient une issue chacun, à ouvrir avec elles ou à leur chantier.

## Questions au Project Lead

- **Q1 (tranchée le 2026-12-08 : oui). Les trois écrans d'essai** : Factures (la liste), Factures fournisseurs (la liste), Comptes analytiques. D'accord ? *Recommandation : oui. Les deux premiers se voient tous les jours, le troisième est le plus petit formulaire libre.*
- **Q2 (tranchée le 2026-12-08 : oui, maintenant et sobre). Les couleurs et les filets changent partout à la fois** (story 98-2) : le réglage est commun, donc les écrans de la TVA changeront aussi d'apparence, sans que leur code soit touché. Le faire maintenant, ou après la TVA ? Et garder une allure sobre (fond blanc, bleu actuel, filets gris fins, pastilles de couleur douce) ? *Recommandation : maintenant, et sobre. Vous verriez les captures avant et après des deux premières stories, et vous diriez si cela vous plaît avant que l'on continue.*
- **Q3. Créer un compte analytique** : le formulaire a exactement six champs, juste entre vos deux règles (« moins de six : une fenêtre », « au-delà : une page »). Fenêtre, page, ou panneau dans la page comme aujourd'hui ? *Recommandation : une fenêtre, comme pour les contacts.*
- **Q4 (tranchée le 2026-12-05 avec l'audit, confirmée le 2026-12-09 : oui). Les messages d'erreur** : doivent-ils rester à l'écran jusqu'à ce qu'on les ferme ? *Recommandation : oui pour les erreurs ; les confirmations de réussite continuent de s'effacer seules après quelques secondes.*
- **Q5 (tranchée le 2026-12-08 : oui aux deux). Les issues** : ouvrir les neuf neuves ci-dessus, et fixer à trois le plafond de la story de solde ? *Recommandation : oui aux deux ; les neuf se ferment avec l'epic.*

Q1, Q2, Q4 et Q5 sont tranchées : la 98-1 est terminée, la 98-2 est en revue.

## Choix de l'orchestration (soumis à Guy, non décidés par lui)

- La saisie d'écriture et le formulaire de facture, pilotes proposés par l'audit, sont remplacés : la TVA y travaille.
- Huit stories au lieu des six de C1 : la borne est passée à huit ou dix le 2026-12-05, et les tableaux et les dates, renvoyés par l'audit au déploiement, entrent ici **sur les pilotes seulement**.
- Les numéros de facture fournisseur gardent leur police à chasse fixe jusqu'à la 98-4, qui tranchera pour les deux listes ensemble.

## Non vérifié au kickoff

Le code de la TVA du contributeur (absent de la station ; liste de fichiers reçue le 2026-12-08) ; le rendu réel des propositions (aucun code lancé) ; le comportement de `DateField` sous les navigateurs pris en charge ; la possibilité de régler la durée des erreurs en un seul point de `svelte-sonner`.

## Change Log

- 2026-12-08 — Fichier d'epic créé au kickoff ; fiche 98-1 rédigée (`drafted`) et son prompt de validation P1 ; aucune issue ouverte, aucun code.
- 2026-12-08 — Recoupement avec la TVA précisé par la liste de fichiers de l'agent du contributeur : aucun pilote touché.
- 2026-12-08 — Décisions de Guy de 15 h 35 inscrites (Q1, Q2, Q5, release v0.26.0) ; N1 ouverte : #1970 ; 98-1 en développement.
- 2026-12-08 — Fiche 98-2 rédigée (`drafted`) et son prompt de validation P1. Corrigés ici : 43 fichiers au lieu de 42 pour les bordures sans couleur ; plus aucun fichier de l'accueil touché ; garde des pastilles déjà livrée par la 98-1. Coupe en deux non recommandée, ligne de coupe écrite dans la fiche.
- 2026-12-08 — Fiche 98-2 corrigée d'après sa validation P1 (0/0/1/4) : les boutons et liens bleus ou rouges gardent leur contour, par une règle d'`app.css` (décision de l'orchestrateur). Recoupements complétés ici (Epics 80, 95 et 96).
- 2026-12-08 — 98-1 terminée et fusionnée dans l'epic ; fusion relue (Haiku) : un MEDIUM écarté (la v0.26.0 est la release du 18 décembre, sans contradiction), une phrase périmée corrigée.
- 2026-12-08 — Fiche 98-3 rédigée (`drafted`) et son prompt de validation P1 (Opus). Les trois pilotes ne reçoivent que `PageHeader`, `Pagination` (deux listes) et `EmptyState` ; un libellé neuf (`common-pagination`). 
- 2026-12-08 — Fiche 98-3 corrigée d'après sa validation P1 (0/0/3/5) : deux libellés neufs (`common-pagination`, `common-pagination-range`) car la règle 8 de D1 masque la plage à une page sans la supprimer, d'où la question à Guy retirée ; repli de la dernière page ajouté aux Factures ; recoupements refaits (#1983 et 77-13, 96-6 à 96-8, due-dates vient de la 94-3).
- 2026-12-09 — 98-3 terminée et fusionnée (code identique à la tête testée `97012ef1f`). **Epic réduit pour la v0.26.0** : 98-1 à 98-3 ; les 98-4 à 98-8 sortent vers la v0.27.0. `epic-98: ready-for-release`.
