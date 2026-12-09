# Story 98.4 — Un même tableau pour les deux listes de factures, utilisable au clavier

Status: done

Epic 98 (`planning-artifacts/epic-98-socle-interface.md`), release visée : v0.27.0 (18 décembre 2026, numéro provisoire ; milestone des trois issues). Issues : **#1974** (N5), **#1975** (N6), **#1976** (N7). Aucune migration, aucun changement d'API, aucune règle comptable. **Deux libellés neufs** (l'en-tête *Actions* et le nom du lien *Voir* des Factures fournisseurs), dans les quatre langues.

## Story

En tant que **personne qui tient ses comptes dans Kesh**,
je veux **que la liste des factures et celle des factures fournisseurs aient le même tableau, que je peux trier et ouvrir sans souris**,
afin de **passer de l'une à l'autre sans réapprendre l'écran, et de travailler au clavier**.

## Vérification préalable

Faite le 2026-12-09 sur `fdc505370` (branche de release du 2026-12-11, 98-1 à 98-3 comprises). Les trois issues sont ouvertes et vraies au code ; aucune autre ne couvre le sujet (`gh issue list --state all --search`, sur « tableau clavier tri », « densité, scope, aria-sort », « Avoirs ligne clavier », « Échéancier tri clavier »). L'Échéancier, les Avoirs et les Paiements fournisseurs portent les mêmes défauts **sans issue** : voir *À tracer*.

**Étape 0 du développement** : rejouer l'inventaire ci-dessous ; contrôler les recoupements ; vérifier que la branche de l'epic porte la 98-3 (au 2026-12-09, `epic/98-socle-interface` à `7f63cc9c8` ne la porte pas, la branche de release oui).

## Ce que le Project Lead a décidé pour N5 à N7

**Q5 a autorisé l'ouverture des trois issues ; elle n'en tranche pas le contenu** (lignes 31 et 219 du fichier d'epic à `fdc505370`). Le contenu vient des règles D1 et D3, approuvées le 2026-12-05 ; le reste est un choix de l'orchestration, écrit comme tel.

| Règle | Ce qui la porte | Reste ouvert |
|---|---|---|
| **N5** (#1974), composant de tableau, `scope`, densité | **D1**, ligne 20 : un composant par geste, gardé par un test ; deux densités. `scope` : exigence d'accessibilité, sans choix de produit | ce qui choisit la densité : **Q-A** |
| **N6** (#1975), tri au clavier | défaut d'accessibilité (WCAG 2.1.1) ; aucune colonne ni règle de tri nouvelle. La flèche qui dit le sens généralise celle des Factures fournisseurs (C-4) | rien |
| **N7** (#1976), ligne ouverte au clavier | défaut d'accessibilité ; la forme vient de **D3**, ligne 22 : « icônes à bulle d'aide pour voir et modifier ; bouton texte pour tout geste rare, irréversible ou réservé à un rôle » | rien ; le clic sur la ligne des Factures est une question à part (**Q-B**) |

Aussi : **Q1** (ligne 29, les pilotes) ; **C12** (ligne 27, pas de téléphone). La police des numéros de facture fournisseur est renvoyée à cette story (ligne 227) : voir C-7.

## Ce qui se lit au code

Chemins relatifs à `frontend/src`.

### 1. Les tableaux de l'application

Relevé par `svelte/compiler` sur les `.svelte`, fichiers `.test.` exclus : **68 `<table>` dans 56 fichiers**, dont celui de `ui/table/table.svelte`. Hors composant et hors les deux listes pilotes : **65 `<table>` dans 53 fichiers**. `<th>` : **341**, dont **32** avec `scope` (l'epic en comptait 345 à `94e3c5b51`).

`ui/table` sert à **trois fichiers** : `settings/fiscal-years`, `users`, `/design-system`. Il n'a ni `scope`, ni hauteur de ligne ; `/design-system` écrit la hauteur à la main (`style="height: var(--kesh-table-row-height);"`, quatre fois).

Cellules et lignes à `onclick` : `<th>`, **sept** (Factures, trois : `:425`, `:426`, `:431` ; `invoices/due-dates`, quatre) ; `<tr>`, **trois** (`supplier-invoices:331`, `credit-notes:60`, `payment-batches:343`).

### 2. Les deux listes pilotes

| | Factures, `routes/(app)/invoices/+page.svelte:422-483` | Factures fournisseurs, `…/supplier-invoices/+page.svelte:304-362` |
|---|---|---|
| Colonnes | Date, Contact, N°, Statut, Total TTC, Actions (6) | N° interne, N° fournisseur, Fournisseur, Date, Échéance, Statut, TTC (7) |
| En-têtes | texte courant, gras du navigateur ; sans `scope` | `text-text-muted`, gras du navigateur ; sans `scope` |
| Tri | Date, Contact, Total TTC : `<th onclick>`, **inatteignable au clavier, sans `aria-sort`, sans signe du sens**. Trié par date décroissante à l'ouverture | N° interne : `<button>` dans le `<th>`, `aria-sort`, « ▲ » ou « ▼ ». Déjà juste : le modèle |
| Alignement | Total TTC et Actions à droite, le reste à gauche | TTC à droite, le reste à gauche |
| Cellules | `py-2 pr-2` ; la cellule des actions est elle-même en `flex` | `py-2`, sans marge horizontale ; numéros en `font-mono` |
| Ouvrir | œil (`Button` + `goto`), nom « Voir la facture … », sans bulle d'aide | clic sur toute la ligne (`<tr onclick>`), **rien au clavier** |
| Autres actions | crayon (brouillon), corbeille (brouillon et administrateur), sans bulle | aucune |
| Survol | aucun | `hover:bg-surface-hover` |
| Petite largeur | aucun défilement propre : la page entière déborde | idem |

**Deux pièges.**

- **La liste des Factures démonte son tableau à chaque lecture** (`{#if loading}`, `:417`, et `loading = true` dans `load`, `:180`). Un en-tête devenu bouton disparaîtrait au moment où l'on appuie sur Entrée, et **le focus reviendrait en haut de la page** : #1975 ne serait corrigée qu'à moitié. Les Factures fournisseurs ne remettent jamais `loading` à vrai : leur tableau reste.
- **Un lien dans une ligne qui s'ouvre au clic** : l'événement remonte. Ctrl+clic sur le lien ouvrirait un onglet **et** changerait la page courante.

### 3. Comptes analytiques

`settings/projects/+page.svelte:258-308` est une **liste à deux niveaux** (`<ul>`), sans colonnes, sans tri ni montant. **Il n'y a pas de tableau : rien n'y change** (la 98-5 reprend cet écran).

### 4. La densité

`app.css` définit `--kesh-table-row-height` : 48 px en mode Guidé, 36 px en mode Expert (charte, `ux-design-specification.md:708`). Le mode vaut pour toute l'installation et seul l'administrateur le change. Avec `p-2` (16 px) et un bouton de 28 px, une ligne fait au moins 44 px : **le mode Expert n'atteindrait pas 36 px sans réduire le remplissage vertical**.

## Décisions

### De Guy

D1, D3, Q1, Q5 et C12, ci-dessus.

### Choix de l'orchestration (à juger comme tels)

- **C-1. Compléter `ui/table`, pas de grille de données.** Pas de description de colonnes, pas de tri interne, pas de sélection : chaque page écrit ses lignes et garde son tri, demandé au serveur. Deux briques neuves seulement : `Table.SortHead` et `IconLink`.
- **C-2. `Table.Head`** pose `scope="col"` par défaut (un `scope` reçu l'emporte) et perd `h-10` : la hauteur vient de la ligne.
- **C-3. `Table.Row`** pose `h-(--kesh-table-row-height)`, qui vaut hauteur **minimale** pour une ligne de tableau, et le survol `hover:bg-surface-hover` au lieu de `hover:bg-muted/50` : c'est celui des Factures fournisseurs, tenu par `theme-couleurs.spec.ts:107`. `Table.Header` annule le survol de sa ligne par `[&_tr]:hover:bg-transparent`, dont le sélecteur, plus précis, l'emporte sur celui de la ligne. `Table.Cell` passe de `p-2` à `px-2 py-1` (28 + 8 = 36). **Dépend de Q-A** : la seule hauteur.
- **C-4. `Table.SortHead`** : `direction` (`'asc'`, `'desc'` ou `null`), `onsort`, `align` (`'left'` par défaut, `'right'`), `children` et les attributs `data-*`, **posés sur le bouton** (le test des Factures fournisseurs part du bouton et remonte au `<th>`). Il rend `<th scope="col" aria-sort>` (`ascending`, `descending`, `none`) et un `<button type="button">` : Entrée et Espace sont natifs. Icônes lucide `aria-hidden` : flèche haute, flèche basse, double flèche discrète si la colonne n'est pas triée ; même largeur dans les trois états, pour que rien ne bouge. À droite, l'icône passe **avant** le libellé, qui reste au-dessus des chiffres. Le composant ne connaît pas la règle du tri (quel sens d'abord) : elle reste à la page.
- **C-5. `IconLink`** (`components/ui/icon-link/`) : `href`, `label`, `children` (l'icône), `data-*`. Il rend `<Button href variant="ghost" size="icon-sm" aria-label={label}>` dans une infobulle (`ui/tooltip`) qui montre **le même texte**, au survol et au focus du clavier. Un vrai lien : clic du milieu et « ouvrir dans un onglet » marchent. Des attributs que l'infobulle donne à son déclencheur, deux sont retirés : `aria-describedby`, sinon le lecteur d'écran dirait deux fois la même phrase, et `type`, car une ancre ne porte pas `type="button"`. Pas d'`onclick` : les deux gestes des pilotes sont des navigations. *Pas l'attribut `title` : il ne s'affiche pas au focus.*
- **C-6. Les actions de ligne.** Factures : *Voir* et *Modifier* deviennent des `IconLink` ; **la corbeille devient un bouton texte « Supprimer »** (D3 : irréversible et réservé à l'administrateur), `variant="ghost" size="sm"`, sans rouge (le rouge plein reste au dialogue ; `boutons-rouges-inventory.test.ts` ne change pas), avec son `aria-label` d'aujourd'hui, qui commence par le mot affiché en français et le contient dans chaque langue (sans égard à la casse). Clé existante `invoice-delete-button`. Factures fournisseurs : une colonne *Actions* avec l'œil, comme aux Factures. *Écarté : un lien sur le numéro. Un brouillon peut n'avoir ni numéro interne ni numéro du fournisseur, et un lien sur le nom du fournisseur ferait croire à sa fiche.*
- **C-7. Les numéros de facture fournisseur** quittent la police à chasse fixe (`font-mono`) pour la police courante en `tabular-nums`, comme les montants ; *N°* des Factures prend aussi `tabular-nums`.
- **C-8. Le clic sur la ligne entière** des Factures fournisseurs est gardé à la souris. Le gestionnaire ne fait rien si le clic vient d'un `a` ou d'un `button` de la ligne. La ligne ne prend ni `tabindex` ni `role` : le lien suffit, et `role="button"` détruirait la sémantique du tableau. Les Factures ne gagnent pas ce clic (question **Q-B**, qui ne bloque rien).
- **C-9. Le tableau des Factures reste affiché pendant une relecture** : « Chargement… » ne s'affiche que si la liste est vide (`loading && items.length === 0`). Le focus reste donc sur l'en-tête trié, et sur *Suivant* tant qu'il est actif. Après une suppression, la ligne supprimée est retirée de `items` et `total` diminue d'un, **avant** la relecture, pour ne jamais être montrée ni recliquée ; s'il n'en reste aucune, « Chargement… » s'affiche comme aujourd'hui.
- **C-10. Petites largeurs** : le conteneur d'`ui/table` défile horizontalement, la page ne déborde plus. Les cellules sont en `whitespace-nowrap`, **sauf** le contact, le fournisseur et le numéro du fournisseur (`whitespace-normal`) : un nom long passe à la ligne au lieu de pousser le montant hors de vue. Aucune colonne masquée, aucune vue en cartes (C12).
- **C-11. Utilisateurs et Exercices changent d'allure sans changer de code** (hauteur, survol, `scope`), puisqu'ils emploient déjà le composant. Assumé, montré en captures. *Écarté : une option pour les laisser tels quels, une seconde forme à retirer ensuite.*

## Ce qui ne change pas

Données, colonnes existantes et leur ordre, libellés existants, critères et sens du tri (premier clic : décroissant pour la date, croissant ailleurs ; Factures fournisseurs : croissant puis décroissant), retour à la première page au tri, filtres, recherche, adresse, taille de page, pagination, listes vides, erreurs de chargement, pastilles, montants, dialogue de suppression, droits (*Modifier* sur un brouillon, *Supprimer* pour l'administrateur). Comptes analytiques. Le clic sur la ligne des Avoirs et des Paiements fournisseurs, le tri de l'Échéancier. Aucun `<table>` d'un autre écran. Aucun fichier de la TVA.

`data-testid` gardés : `supplier-invoices-table`, `supplier-invoice-row`, `supplier-invoice-row-{internal-number,supplier-number,date,due,total}`, `supplier-invoices-sort-internal-number`, `supplier-invoice-status-badge`, `invoice-row-date`, `invoice-row-total`, `invoice-status-badge`, `invoice-paused-badge`. Neuf : `supplier-invoice-open` (le lien de la ligne).

## Critères d'acceptation

1. **AC1 — Le composant commun.** Les deux listes emploient `Table.Root` ; leur page n'écrit plus ni `<table>`, ni `<tr>`, ni `<th>`, ni `<td>`. Chaque en-tête porte `scope="col"`.
2. **AC2 — Tri des Factures au clavier.** Date, Contact et Total TTC contiennent chacun un bouton nommé par le libellé seul ; Tab l'atteint, Entrée et Espace trient. `aria-sort` vaut `descending` sur Date à l'ouverture et `none` sur les deux autres ; il suit chaque tri. Avec `?sortBy=CreatedAt`, les trois valent `none`. N°, Statut et Actions n'ont ni bouton ni `aria-sort`. Les requêtes (`sortBy`, `sortDirection`, `offset` 0) sont celles d'aujourd'hui.
3. **AC3 — Le focus reste.** Après Entrée sur un en-tête des Factures, pendant la lecture et après elle, le même bouton porte le focus et le tableau est resté affiché ; une seconde pression inverse le sens. Au premier chargement, « Chargement… » s'affiche comme aujourd'hui. Une lecture en échec vide la liste comme aujourd'hui.
4. **AC4 — Après une suppression**, la facture supprimée n'est plus affichée, même si la relecture tarde ; la suppression de la seule facture de la dernière page revient à la page d'avant sans montrer « Aucune facture. » (98-3).
5. **AC5 — Tri des Factures fournisseurs** : même composant, comportement et adresse inchangés, `aria-sort` compris.
6. **AC6 — Ouvrir une facture fournisseur au clavier.** Chaque ligne porte un lien `<a href="/supplier-invoices/{id}">` nommé « Voir la facture { numéro interne, à défaut numéro du fournisseur, à défaut nom du fournisseur } », atteint par Tab, ouvert par Entrée, pour tous les rôles. Il existe aussi sur un brouillon sans aucun numéro.
7. **AC7 — Clic sur la ligne.** Un clic sur une cellule ouvre la facture, une seule navigation. Un clic, ou un Ctrl+clic, sur le lien n'appelle pas le gestionnaire de la ligne : la page courante ne bouge pas quand un onglet s'ouvre.
8. **AC8 — Actions des Factures.** *Voir* et *Modifier* sont des liens à icône (`/invoices/{id}`, `/invoices/{id}/edit`), avec une bulle d'aide au survol **et** au focus, dont le texte est leur nom. *Supprimer* est un bouton texte. Conditions d'affichage inchangées.
9. **AC9 — Densité.** (Q-A, tranchée par le Project Lead le 2026-12-09 : le mode.) Une ligne dont le contenu tient sur une ligne mesure entre 48 et 50 px en mode Guidé, entre 36 et 38 px en mode Expert, dans les deux listes, mesuré dans le navigateur.
10. **AC10 — Largeur.** À 1280 px, aucune des deux listes ne défile horizontalement avec des noms ordinaires, en français et en allemand ; un nom de 120 caractères avec espaces passe à la ligne et le montant reste visible. À 1024 px, la page défile sur les 1280 px du cadre de Kesh (`min-w-[1280px]`, largeur minimale du PRD), comme partout ; la liste ne l'élargit pas.
11. **AC11 — Accessibilité mesurée.** axe ne rend aucune violation sur la liste peuplée des Factures (test existant) **ni sur la page entière** des Factures fournisseurs : `supplier-invoice-draft-cycle.spec.ts:575-588` se bornait aux pastilles en renvoyant le reste « aux Stories 98-2 à 98-4 ». La mesure des pastilles reste.
12. **AC12 — Garde.** § *Garde*.
13. **AC13 — Quatre langues.** `supplier-invoices-col-actions` et `supplier-invoices-view-aria` existent dans les quatre catalogues ; aucun autre libellé ajouté, changé ni retiré.
14. **AC14 — Page de référence.** `/design-system` montre un en-tête triable dans ses trois états, à gauche et à droite, un `IconLink` et une ligne avec bouton texte ; ses `style="height: …"` sur les lignes disparaissent.
15. **AC15 — Manuel** et **AC16 — Captures** : sections de même nom.

## Tâches

- [x] **T0 — Étape 0** : § *Vérification préalable* ; réponse à Q-A lue avant T4.
- [x] **T1 — Captures « avant »**.
- [x] **T2 — Tests rouges d'abord**, commités rouges, chacun pour la bonne raison :
  - `ui/table/table.test.ts` (neuf) : `scope` par défaut et remplacé, classe de hauteur de ligne, `SortHead` (trois `aria-sort`, nom accessible sans l'icône, `onsort` appelé une fois, `data-testid` sur le bouton, place de l'icône à droite) ;
  - `ui/icon-link/icon-link.test.ts` (neuf) : `<a href>`, nom, icône, bulle au focus ; ni `aria-describedby`, bulle ouverte, ni `type` ;
  - `invoices-list-page.test.ts` : AC2, AC3 (lecture retenue par une promesse ; `document.activeElement` est **le même nœud** avant, pendant et après), AC4 (relecture retenue), AC8 ;
  - `supplier-invoices-list-page.test.ts` : AC6 (les trois replis du nom), AC7 (compter les appels à `goto`) ;
  - un test qui lit les quatre `messages.ftl` et exige que `invoice-list-delete-aria` contienne `invoice-delete-button`, sans égard à la casse (C-6, WCAG 2.5.3) ;
  - `ui/tableaux-inventory.test.ts` (neuf) : AC12.
- [x] **T3 — Tests existants à adapter** : § *Risques pour les tests*.
- [x] **T4 — `ui/table`** (C-2 à C-4) et **`ui/icon-link`** (C-5), en-têtes `@component` comme `Pagination`.
- [x] **T5 — Factures** (C-6, C-7, C-9, C-10).
- [x] **T6 — Factures fournisseurs** (C-6 à C-8, C-10).
- [x] **T7 — Catalogues** : fr « Actions », « Voir la facture { $ref } » ; de « Aktionen », « Rechnung { $ref } anzeigen » ; en « Actions », « View invoice { $ref } » ; it « Azioni », « Mostra la fattura { $ref } » (les textes des clés `invoice-*` jumelles), dans le bloc `supplier-invoices-col-*`. Recompter `sitesTotal` (`lib/shared/i18n-keys.test.ts`, 4314 à `fdc505370`) depuis la source.
- [x] **T8 — `/design-system`** (AC14).
- [x] **T9 — E2E** : § *Tests E2E*.
- [x] **T10 — Manuel**.
- [x] **T11 — Captures « après »**, mutations.
- [ ] *(reste le gate complet et l'E2E complet)* **T12 — Gates** : ciblé entre les passes ; complet et **E2E complet** au dernier commit de code, base remise à zéro avant.

## Garde

`components/ui/tableaux-inventory.test.ts`, sur le modèle et avec le lecteur de `gabarit-inventory.test.ts` (`svelte/compiler` ; `gabarit.test-helper.ts` gagne un compteur d'éléments par nom et un relevé des `onclick`) :

- **(a)** les `<table>` par fichier **égalent** une table close : 53 fichiers, 65 balises, à recompter ; `ui/table/table.svelte` exempté ;
- **(b)** les `<th>`, `<tr>`, `<td>` et `Table.Head`, `Table.Row`, `Table.Cell` à `onclick` égalent une seconde table close : `invoices/due-dates` (4 `<th>`), `credit-notes` et `payment-batches` (1 `<tr>` chacun), et `supplier-invoices` (1 `Table.Row`, motif écrit : le lien de la ligne double le clic) ;
- **(c)** les deux pilotes emploient `Table.Root` une fois.

Les tables closes ne font que raccourcir. **Angles morts** : un `onclick` passé par décomposition (`{...props}`) ou posé par `addEventListener` ; un tableau fait de `<div>` ; un `<svelte:element this="table">` (aucun au 2026-12-09) ; `scope` absent dans un `<table>` encore à la main (la liste (a) les borne).

## Risques pour les tests

**Unitaires, à adapter :**

- `invoices-list-page.test.ts:337` et `invoices-list-page-i18n.test.ts:246` cherchent **dans tout le document** le premier bouton « Supprimer » pour confirmer : ils trouveraient désormais le bouton de la ligne. Les borner au dialogue. *Un test qui rouvrirait le dialogue au lieu de confirmer rougirait sur l'absence de suppression ; ne pas relâcher son assertion.*
- `invoices-list-page.test.ts:183-193` clique sur le texte « Total TTC » : reste vrai si le libellé est dans le bouton ; le passer à `getByRole('button', …)`.
- `invoices-list-page-i18n.test.ts:174-177` lit les trois `aria-label` : reste vrai.
- `supplier-invoices-list-page.test.ts:370-385` (`closest('th')`, `aria-sort`) : reste vert **sans changement**, preuve d'AC5.
- `link-class.test.ts` : l'angle mort écrit en tête dit que les `<Button href>` sont pleins ou `outline` ; ajouter `ghost` (icône sans texte).

**E2E, à garder verts sans les toucher :**

- `theme-couleurs.spec.ts:96-108` : filet de `thead tr`, filet et survol de la première ligne (`rgb(241, 245, 249)`, d'où C-3). `ui/table` retire le filet de la dernière ligne : la **couleur** calculée reste lisible même s'il n'y a qu'une ligne.
- `backup-restore-new-install.spec.ts:228` : `getByRole('cell', { name: numéro, exact: true })` ; la cellule *N°* ne contient que le numéro.
- `supplier-internal-number.spec.ts` : `toHaveText([numéro])` sur la cellule du numéro interne, et le tri ; `allTextContents()` compare des textes **sans rognage** (`'—'`) : aucun blanc ajouté dans cette cellule.
- `supplier-invoice-draft-cycle.spec.ts:562-574` : lignes filtrées par `hasText`.
- `invoices.spec.ts` : `tbody tr` filtré par contact (`:147`), `tbody` qui contient le nom (`:533`, `:611`), changement de filtre (`:201-220`). Avec C-9, l'ancienne liste reste affichée le temps de la lecture : toute assertion immédiate, sans attente, sur le contenu après un filtre serait fragile. Relevé : elles passent toutes par `expect` à reprises ; à refaire à l'étape 0.
- `date-filtre-frappe.spec.ts:77-78` et `invoice-create-unknown-outcome.spec.ts:133` : `invoice-row-date`.
- `supplier-invoices.spec.ts:175-197` : 50 lignes, compteur et boutons.
- `users.spec.ts` (axe) et `fiscal-years.spec.ts` : écrans qui changent d'allure par le composant.

Aucune spec ne cherche « Voir », « Modifier » ou « Supprimer la facture » dans la liste.

## Tests E2E

Dans les specs existantes :

- `invoices.spec.ts` : tri au clavier (focus sur *Total TTC*, Entrée, adresse `sortBy=TotalTtc`, bouton toujours au focus, Espace inverse) ; bulle d'aide de *Voir* au focus ; hauteur de ligne dans les deux modes (`data-mode` posé sur `<html>` par `evaluate`, sans toucher au réglage de l'installation).
- `supplier-invoices.spec.ts` : ouvrir un brouillon **sans numéro** au clavier (Tab jusqu'au lien, Entrée) ; Ctrl+clic sur le lien : un onglet de plus, la page courante reste ; clic sur une cellule ; hauteur de ligne.
- `supplier-invoice-draft-cycle.spec.ts` : axe sur la page entière (AC11).

## Mutations à jouer

Chacune se joue, se voit rouge, se restaure (puis `touch` du fichier).

1. `scope="col"` retiré de `Table.Head` → AC1 ; de `SortHead` → AC1, AC2.
2. `ascending` et `descending` échangés → AC2, AC5. `none` remplacé par l'absence d'attribut → AC2, AC5.
3. Le bouton de `SortHead` remplacé par un `<span onclick>` → AC2.
4. `{#if loading && items.length === 0}` remis à `{#if loading}` → AC3.
5. Le retrait de la ligne supprimée avant la relecture enlevé → AC4.
6. La garde `closest('a, button')` enlevée du clic de ligne → AC7.
7. Le repli du nom arrêté au numéro interne → AC6.
8. L'infobulle d'`IconLink` retirée → AC8 ; `aria-describedby` rendu → son test.
9. `py-1` remis à `p-2` → AC9 en mode Expert (E2E) ; la classe de hauteur retirée → AC9 en mode Guidé.
10. Un `<table>` remis dans une page pilote, un `onclick` posé sur un `Table.Head` → AC12.

## Recette visuelle

Captures **avant et après**, mêmes données inventées, 1440 px et 1280 px, thème clair, base de démonstration jetable, hors du dépôt, `kesh-gate-logs/s98-4/{avant,apres}/` :

- **Factures**, modes Guidé et Expert : les trois états, une suspendue, un contact au nom très long ; triée par date, par contact, par total ; en-tête au focus ; bulle de *Voir* ; administrateur (avec *Supprimer*) et comptable (sans).
- **Factures fournisseurs**, modes Guidé et Expert : les quatre états, un brouillon sans numéro ; triée par N° interne ; ligne survolée ; en-têtes, qui passent du gris (`text-text-muted`) à la couleur du texte (`text-foreground`) ; lien au focus avec sa bulle.
- Les deux listes en allemand à 1280 px, et à 1024 px (défilement du tableau).
- **Utilisateurs** et **Exercices** (C-11), modes Guidé et Expert.
- `/design-system`.

À l'œil : les deux listes se lisent-elles comme un même écran ? la double flèche des colonnes non triées est-elle discrète ? 50 lignes de 48 px sont-elles trop aérées (Q-A) ? « Supprimer » répété sur chaque brouillon pèse-t-il trop ?

## Manuel

Manuel utilisateur, `docs/manual/fr/chapitres/utilisateur/`. Aucune capture de ces listes n'y figure. Numéros `% Rnnn` de `facturation.tex` : le premier libre, relu sur toutes les branches (R468 est le dernier à `fdc505370`).

| Règle visible | Où |
|---|---|
| Factures : on trie par date, contact ou total TTC en cliquant l'en-tête ; un second clic inverse le sens ; une flèche dit la colonne triée et le sens ; le tri ramène à la première page | `facturation.tex:44` (R448) ne parle que de *Total TTC* : compléter |
| Au clavier : *Tab* atteint l'en-tête, *Entrée* ou *Espace* trie | `facturation.tex`, même liste |
| À l'ouverture, la facture la plus récente est en tête | idem |
| *Voir* pour toutes les factures, *Modifier* pour un brouillon : des icônes dont la bulle dit le nom, au survol ou au clavier. *Supprimer*, en toutes lettres, pour un brouillon et pour l'administrateur seulement | idem |
| Factures fournisseurs : cliquer une ligne, ou son icône *Voir*, ouvre la facture ; au clavier, *Tab* puis *Entrée* sur l'icône | `factures-fournisseurs-et-paiements.tex`, paragraphe « Une liste paginée et filtrée » (`:616`) |
| *N° interne* : premier clic croissant, second décroissant ; seule colonne triable | même fichier, `:167` dit seulement « se trie » |
| Les lignes suivent le mode, 48 px en Guidé et 36 px en Expert, dans les deux listes, chez les utilisateurs et dans les exercices (Q-A tranchée) | `onboarding.tex:29` (« une interface plus dense ») : préciser en une phrase |

Le PDF se relit aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, motifs « trie », « en-tête », « plus dense », « Supprimer », « N° interne ») ; il ne se commite pas. Manuel d'administration, brochure, fiche technique, site et README : à contrôler par `grep`, rien d'attendu.

## Recoupements

Contrôle du 2026-12-09 : `git diff --name-only` des branches d'epic actives contre `origin/main` (fichiers du frontend, catalogues, manuel), et PR ouvertes (#1932 seule, sans fichier commun).

| Epic | Fichiers communs | Conduite |
|---|---|---|
| **81 à 88** (TVA, contributeur) | **aucun** : sa liste du 2026-12-08 ne cite ni les deux listes, ni `components/ui`. Ses écrans ont des `<table>` à la main, inscrits à la garde | **à lui annoncer** : un `<table>` neuf fait rougir la garde (a) ; l'écrire avec `ui/table`, ou l'inscrire avec son motif. **Pas de découpage à faire de ce côté** |
| **80**, **70** (baux, récurrentes) | catalogues ; tableaux neufs | même annonce |
| **91** | Utilisateurs devient un onglet ; il emploie déjà `ui/table` | le second arrivé garde les deux côtés |
| **96** | catalogues, les deux chapitres du manuel, `onboarding.tex`, `sitesTotal` ; déjà dans la branche de release pour l'essentiel | garder les deux côtés, recompter |
| **77** (manuels) | les deux chapitres et `onboarding.tex`, réécrits un à un | relire la phrase visée au moment de T10 |
| **98-5**, **98-6** | la 98-6 touche les filtres de date des Factures, non le tableau | après la 98-4 |

## Découpage

Modules de production : **quatre** (`components/ui`, page `invoices`, page `supplier-invoices`, `kesh-i18n`), plus la page de référence. Sous la borne de cinq, sans écran de TVA : **pas de découpage**. Si la validation recycle ses défauts, la ligne de coupe est prête :

- **98-4a** : `ui/table`, `SortHead`, la densité, les Factures, la garde (#1975), dont le point (c) n'exige alors que les Factures ;
- **98-4b** : `IconLink`, les Factures fournisseurs, les actions de ligne (#1976, puis #1974, qui porte les deux listes).

## Hors périmètre : le déploiement

Les 53 fichiers à `<table>` restants passent au composant avec l'epic qui touche chaque écran, et raccourcissent la garde. Ordre proposé : **Avoirs** et **Paiements fournisseurs** (même défaut que #1976), **Échéancier** (même défaut que #1975), puis les listes simples. Les tableaux de saisie (`InvoiceForm`, `JournalEntryForm`), de rapports et de réconciliation ont d'autres besoins (champs, sous-totaux, densité serrée) et se jugeront à leur chantier ; ceux de la TVA attendent le contributeur. Hors périmètre aussi : tri sur d'autres colonnes, en-tête qui reste visible au défilement, choix des colonnes, sélection multiple, lignes alternées.

## Angles morts assumés

- **Pendant une relecture des Factures**, l'ancienne liste reste affichée un instant sous des filtres neufs, comme aux Factures fournisseurs (C-9).
- **Deux brouillons sans numéro du même fournisseur** ont le même nom de lien ; les Factures ont déjà cette limite.
- **Icônes de 28 px** en mode Guidé, sous la cible de 44 px de la charte, au-dessus des 24 px exigés par WCAG 2.5.8 ; les agrandir toucherait tous les boutons.
- **Le focus se perd** quand *Suivant* s'éteint à la dernière page : sans issue, à tracer.
- **Les largeurs en allemand** (AC10) n'ont pas d'E2E : la langue est celle de l'instance, fixée au démarrage du serveur. La recette visuelle les tient (captures `-de-`, aucun défilement mesuré à 1280 ni à 1024 px).

## À tracer par l'orchestrateur

Aucune issue trouvée pour : la perte du focus quand *Suivant* ou *Précédent* s'éteint ; le tri au clavier de l'**Échéancier** (quatre `<th onclick>`) ; l'ouverture au clavier d'une ligne des **Avoirs** ; la même aux **Paiements fournisseurs**. Une issue par problème, si le Project Lead en est d'accord. Le fichier d'epic nomme encore v0.26.0 pour les stories restantes.

## Questions au Project Lead

- **Réponses du Project Lead, le 2026-12-09.** **Q-A : la hauteur des lignes suit le mode, 48 px en Guidé et 36 px en Expert** (la recommandation). **Q-B : pas de clic sur toute la ligne des Factures dans cette story.**
- **Q-A. Qu'est-ce qui resserre les lignes d'un tableau ?** Deux règles existent. La règle D1, telle que vous l'avez approuvée le 2026-12-05 dans la page de décision, dit « serrée pour écritures et rapports, normale ailleurs » : c'est l'écran qui décide. La charte et l'issue #1974 disent 48 px en mode Guidé, 36 px en mode Expert : c'est le mode de l'installation. *Recommandation : le mode, pour les listes de factures ; le manuel promet déjà une interface « plus dense » en mode Expert. Les écritures et les rapports seront toujours serrés, le jour où on les reprendra : les deux règles tiennent ensemble.* *Variante simple : une seule hauteur pour les listes, 40 px, dans les deux modes.* Cette variante contredit les variables `--kesh-table-row-height` d'`app.css` (48 et 36 px) et la charte : il faudrait les changer aussi. **En dépendent** : la hauteur de C-3, `py-1`, AC9, la mutation 9, une phrase du manuel, une ligne des notes de version. **En dépendent aussi** : les E2E de hauteur (T9), la hauteur de C-11, le test de hauteur de T2, les captures par mode et le retrait des `style="height: …"` de `/design-system` (AC14). Tout le reste avance sans la réponse ; **d'ici là, la hauteur des lignes reste celle d'aujourd'hui**, et elle fera un dernier commit à part.
- **Q-B. Cliquer n'importe où sur une ligne de la liste des Factures doit-il ouvrir la facture**, comme aux Factures fournisseurs ? *Recommandation : non pour cette story ; l'icône* Voir *suffit, et l'on peut sélectionner un numéro pour le copier sans quitter la liste.* *Variante simple, si vous voulez la même chose partout : ajouter ce clic aux Factures, une ligne de code et un test.* **N'en dépend** : rien ; sans réponse, chaque liste garde son comportement.

## Estimation

Développement : 5 à 7 heures (composants et tests 2 h, pages 1 h 30, E2E et mutations 1 h 30, captures et manuel 1 h à 2 h). Validation et revue : deux passes chacune, 3 à 4 heures. Gates complets : une nuit au plus.

## Notes de version

- Listes des factures et des factures fournisseurs : un même tableau. Une flèche montre la colonne triée et son sens, et le tri se fait aussi au clavier.
- Factures fournisseurs : une icône *Voir* sur chaque ligne ouvre la facture, à la souris ou au clavier. Cliquer la ligne marche toujours. Les en-têtes de colonne y sont plus foncés, comme dans la liste des factures.
- Factures : une bulle d'aide nomme les icônes *Voir* et *Modifier* ; *Supprimer* s'écrit en toutes lettres.
- Les lignes des deux listes de factures, des utilisateurs et des exercices suivent le mode : 48 pixels de haut en mode Guidé, 36 en mode Expert.

## Fichiers touchés

Dans `frontend/src` : `lib/components/ui/table/` (`table-head`, `table-row`, `table-header`, `table-cell`, `index.ts` ; neufs : `table-sort-head.svelte`, `table.test.ts`) ; `lib/components/ui/icon-link/` (neuf) ; `lib/components/ui/tableaux-inventory.test.ts` (neuf) ; `lib/components/ui/gabarit.test-helper.ts` ; `routes/(app)/{invoices,supplier-invoices}/+page.svelte` et leurs tests ; `routes/design-system/+page.svelte` ; `lib/shared/i18n-keys.test.ts` ; `lib/shared/navigation/link-class.test.ts` (commentaire). `frontend/tests/e2e/{invoices,supplier-invoices,supplier-invoice-draft-cycle}.spec.ts`. `crates/kesh-i18n/locales/{fr-CH,de-CH,en-CH,it-CH}/messages.ftl`. Manuel : `facturation.tex`, `factures-fournisseurs-et-paiements.tex`, `onboarding.tex`. Aucun PDF commité, pas de CHANGELOG.

## Dev Agent Record

Développement : Opus 5.5, 2026-12-09, sur `494fdc12a` ; dernier commit de code `41ee44659`.

**Ce qui a tourné, à `41ee44659`** : `npm run check` (0 erreur), `lint-i18n-ownership`, `test:unit` complet (427 fichiers, 7475 tests, verts), `build` ; E2E **ciblé**, 99 tests verts (`invoices`, les specs `supplier-invoice*`, `supplier-internal-number`, `theme-couleurs`, `date-filtre-frappe`, `invoice-create-unknown-outcome`, `users`, `fiscal-years`, `supplier-documents`, `backup-restore-new-install`). Binaire du serveur repris de la branche de release : aucun fichier Rust ne change ; catalogues lus dans la branche. **N'ont pas tourné** : `cargo` et l'E2E complet, à jouer au gate de la story.

**Rouge d'abord** : `64091713e`, 27 échecs sur 261 tests ciblés.

**Mutations** : 13 vues rouges puis restaurées (1, 2 en deux formes, 3, 4, 5 en deux formes, 6, 7, 8 en deux formes, 10 en deux formes), jouées à `50f1483a1`. Une quatorzième, rendre `type` à `IconLink`, est restée verte : `Button` écarte déjà `type` sur une ancre. La ligne était du code mort, retirée (`41ee44659`) ; le test reste. La mutation 9 attend Q-A.

**Hauteur des lignes, mesurée avant et après** (px, 1440 de large, ligne la plus basse) : Factures 45 et 44,5 ; Factures fournisseurs 38 et 37,5 ; Utilisateurs et Exercices inchangés. Le demi-pixel est le filet que `ui/table` retire de la dernière ligne. Aucun défilement horizontal de la zone principale ni du tableau à 1440, 1280 et 1024 px, en français et en allemand. La page elle-même défile à 1024 px : le cadre de Kesh ne descend pas sous 1280 px.

**Écarts à la fiche** :

- *(Jusqu'à `93dd1b3f9`, avant la réponse à Q-A : en-tête à 40 px par le `h-10` de `ui/table`, icône des Factures fournisseurs dans un conteneur `-my-1`. Les deux sont retirés par `3206f4a68`.)*
- À 1280 px, la colonne *Actions* prend de la place : un nom de fournisseur très long passe de deux à trois lignes (quatre en allemand).
- `IconLink` tient sa bulle à 8 px du bord de la fenêtre (`collisionPadding`), que les captures montraient collée.
- Le repère `invoice-open` est ajouté au lien *Voir* des Factures, pour l'E2E.
- `i18n-un-repli-par-cle.test.ts` compte aussi les clés : 531 → 533. `sitesTotal` : 4314 → 4317.

**Q-A et Q-B, réponses du Project Lead du 2026-12-09** : la hauteur suit le mode, 48 px en Guidé et 36 px en Expert ; pas de clic sur toute la ligne des Factures dans cette story. Dernier commit de code `3206f4a68` : `Table.Row` prend `h-(--kesh-table-row-height)`, la cellule `px-2 py-1`, l'en-tête perd `h-10` et prend la hauteur de sa ligne ; `-my-1` retiré aux Factures fournisseurs ; les quatre `style="height: …"` de `/design-system` retirés ; une phrase à `onboarding.tex`. AC9 : test unitaire et `verifierHauteurParMode` dans les deux specs, vus rouges sur le build d'avant (lignes de 40 px). Mutation 9, deux formes vues rouges puis restaurées : cellule remise à `p-2` (lignes de 44,5 et 45 px en Expert) ; hauteur retirée de la ligne (en-tête de 21,7 px en Guidé).

**Gate à `3206f4a68`** : `check`, `lint-i18n-ownership`, `test:unit` complet (7480 tests), `build` verts ; E2E ciblé, 107 verts (`invoices`, les specs `supplier-invoice*`, `supplier-internal-number`, `theme-couleurs`, `date-filtre-frappe`, `invoice-create-unknown-outcome`, `users`, `fiscal-years`, `supplier-documents`, `backup-restore-new-install`, `destructive-buttons`). Ni `cargo` ni E2E complet, au gate de la story.

**Hauteurs mesurées, 1440 px** (en-tête ; ligne la plus basse ; la plus haute) : Guidé, les quatre écrans 48 ; 48 ; 48 à 56 (deux pastilles, nom sur deux lignes). Expert : 36 ; 36 à 36,5 ; 36 à 56. Avant la story, en Expert : Factures 36,5 ; 45, Factures fournisseurs 36,5 ; 38, Utilisateurs et Exercices 40 ; 40,5. Captures dans les deux modes : `kesh-gate-logs/s98-4/avant-apres.html`.

**Manuel** : R448 complété, R469 à R474 neufs dans `facturation.tex` ; deux passages de `factures-fournisseurs-et-paiements.tex`. PDF construit hors du dépôt et relu aplati ; aucun PDF commité.

**Captures** : `kesh-gate-logs/s98-4/avant-apres.html`, hors du dépôt.

**Après la revue P1, à `0c25d7036`** : `check` (0 erreur), `lint-i18n-ownership`, `test:unit` complet (427 fichiers, 7479 tests) et `build` verts ; E2E **ciblé**, mêmes specs, 101 verts ; captures « après » toutes reprises. `cargo` et l'E2E complet restent au gate de la story. Les mutations n'ont pas été rejouées sur la remédiation ; ses deux E2E ont été vus rouges avant les correctifs.

## Change Log

- 2026-12-09 — Fiche rédigée (Opus 5.5) d'après le code de `fdc505370`, `drafted`. Inventaire par `svelte/compiler` ; aucun test, aucun code lancé. N5 à N7 relevées comme tranchées (Q5, D1, D3), sauf le choix de la densité (Q-A).
- 2026-12-09 — **Validation P1** (Sonnet, passe complète, tête `99d78df74`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 8 LOW ; validation terminée. Les huit LOW corrigés en un lot de texte : dépendances de Q-A complétées ; Q5 ouvre les issues sans en trancher le contenu, porté par D1 et D3 (aucune question nouvelle) ; perte du focus « sans issue » ; `total` diminué avec la ligne supprimée ; `type` retiré aussi par `IconLink` ; test des quatre catalogues pour *Supprimer* ; `<svelte:element>` aux angles morts ; couleur des en-têtes des Factures fournisseurs dite, classe de survol nommée. Coupe : la 98-4a n'exige que les Factures dans la garde (c). Statut `ready-for-dev`, puis `in-progress` : développement sans la hauteur des lignes, qui attend Q-A.
- 2026-12-09 — **Développement** (Opus 5.5), sauf ce qui dépend de Q-A. Statut `review` : la revue porte sur ce qui est livré ; la hauteur des lignes viendra en un commit à part, relu à son tour. C-5 demandait de retirer `type` dans `IconLink` : `Button` le fait déjà (Dev Agent Record).
- 2026-12-09 — **Revue de code P1** (tête `072ece04f`, passe complète) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW. **Jouée par Opus, comme le développement, par erreur d'attribution de l'orchestrateur** : la règle du modèle différent n'a pas été tenue. La P2 est donc complète, par Sonnet (`98-4-review-prompt-p2.md`). Remédiation en un lot, chaque prémisse vérifiée :
  - **M1, confirmé au navigateur** : la bulle d'une ligne prenait le clic de l'œil du dessus (E2E rouge). `delayDuration={500}` et `disableHoverableContent` règlent le cas de la souris, non celui d'une bulle ouverte au clavier : l'enveloppe de `bits-ui` porte `pointer-events: auto` en style direct. Une règle `!important`, bornée à cette bulle, l'écarte. Contrepartie, écrite au composant : la bulle ne se survole pas et son texte ne se sélectionne pas ; elle ne répète que le nom du lien.
  - **L1** : toute la cellule d'un en-tête triable trie, comme avant la story, par la zone du bouton et sans `onclick` sur le `<th>` (E2E vu rouge ; la colonne voisine ne trie pas).
  - **L2** : l'E2E de M1 vérifie la bulle au survol ; l'en-tête d'`icon-link.test.ts` dit ce qu'il prouve.
  - **L3, prémisse fausse à 1024 px** : toute page de Kesh y défile, son cadre a une largeur minimale de 1280 px. AC10 corrigé. Assertions posées : à 1280 px, ni la page, ni la zone principale, ni le tableau ne défilent ; à 1024 px, la liste n'élargit pas le cadre (`tests/e2e/helpers/largeur.ts`, deux specs).
  - **L4** : la garde relève tout geste de souris sur tout élément de tableau, et exige `import * as Table` ; les angles morts restants sont écrits en tête.
  - **L5** : sens de départ de chaque colonne (lu dans `toggleSort`), et retour à la première page aux Factures fournisseurs (lu dans `toggleNumberSort`).
  - Symptômes cherchés sur le dépôt : « second clic » (aucun autre site sur le tri) ; `ui/tooltip` (quatre autres emplois : fiche d'une facture, essai de courriel, `AccountingTooltip`, page de référence ; aucun n'est l'action d'une ligne de tableau, laissés tels quels).
- 2026-12-09 — **Revue de code P2** (Sonnet, passe complète) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW ; remédiation de la P1 confirmée. Remédiation en deux commits, `f45e1cdc9` et `ee27817ba`, qui ne touchent que des tests :
  - **M1** : AC10 n'avait aucun test qui rougirait. Dans les deux specs des listes, un nom de 120 caractères avec espaces passe à la ligne à 1280 px, le montant et les actions restant visibles ; le même sans espace fait défiler le tableau, non la page. Mutations vues rouges dans les deux listes, puis restaurées : `whitespace-normal` retiré de la cellule du nom, `overflow-x-auto` retiré de `table.svelte`. L'allemand est un angle mort écrit.
  - **L1** : `html.scrollWidth <= 1280` à 1024 px, vrai par construction, retiré de `helpers/largeur.ts` ; `main` et le conteneur du tableau restent mesurés.
  - **Trouvé au gate, hors des findings** : « changer le filtre remet la pagination à zéro » (`invoices.spec.ts`) a rougi une fois. Course du test, née de C-9 : la pagination reste affichée pendant la relecture, et le test finissait avec une requête interceptée en vol. Il attend désormais la réponse et vérifie son `offset` (`ee27817ba`) ; rejoué dix fois, vert.
  - Gate ciblé, à `ee27817ba` : `npm run check` (0 erreur) et E2E des deux specs, 34 verts, sur le build de `0c25d7036`, dernier code de production. Gate et E2E complets au gate de la story.
- **Tendance de la revue de code** (C/H/M/L) : P1 0/0/1/5 (Opus, erreur d'attribution), P2 0/0/1/1 (Sonnet). P3 **ciblée** sur `f45e1cdc9` et `ee27817ba`, par Haiku (`98-4-review-prompt-p3.md`) : aucun code de production n'a changé depuis la P2.
- 2026-12-09 — **Revue P3 ciblée** (Haiku, commits de tests `f45e1cdc9` et `ee27817ba`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 1 LOW. Le LOW est écarté : `verifierLargeurDeListe` rougirait à tort avec une barre de défilement visible, donc seulement si la suite se lance en mode fenêtré, ce que ni la CI ni le gate ne font. Boucle terminée pour ce qui est développé (P1 Opus 0/0/1/5, P2 Sonnet 0/0/1/1, P3 Haiku 0/0/0/1) ; la hauteur des lignes attend Q-A et aura sa passe, puis le gate complet et l'E2E complet.
- 2026-12-09 — **Q-A et Q-B tranchées par le Project Lead** : la hauteur suit le mode (48 px en Guidé, 36 px en Expert) ; pas de clic sur toute la ligne des Factures. Dernier commit prévu, `3206f4a68` (Dev Agent Record). P4 **ciblée** sur ce seul commit, par Sonnet, la P3 étant Haiku (`98-4-review-prompt-p4-ciblee.md`). Le commit touche la production d'un seul module, `components/ui`, et de deux pages déjà dans le périmètre.
- 2026-12-09 : **story close**. Le premier gate (tête `406234069`) a rougi sur `exports_global_e2e::seuls_deux_fichiers_lisent_le_journal_en_production` : la branche était partie d'un état intermédiaire de la release, sans le commit `1a7b09ffb` de la 96-7 ; reprise de `origin/release/2026-12-11` (`64faee492`). Gate complet sur idefix à `64faee492` : `gate-ci` 7580 passés, 0 échoué ; frontend vert ; E2E 696 passés, 23 ignorés, 7 échecs, tous de la KF-029. Revue close sur la passe ciblée P4 (Sonnet, 0/0/0/0).
