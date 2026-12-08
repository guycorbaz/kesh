# Story 98.3 — Un titre de page, une pagination et une liste vide de même forme, sur trois écrans

Status: drafted

Epic 98 (`planning-artifacts/epic-98-socle-interface.md`), release visée : v0.26.0 (18 décembre 2026, numéro provisoire). Issue : **#1973** (N4 du fichier d'epic). **#1525** garde le déploiement de la pagination aux autres écrans. Aucune migration, aucun changement d'API, aucune règle comptable. **Un seul libellé neuf** (le nom de la navigation par pages), dans les quatre langues.

## Story

En tant que **personne qui tient ses comptes dans Kesh**,
je veux **que le titre d'une page, le passage d'une page de liste à l'autre et le message d'une liste vide aient partout la même forme**,
afin de **me repérer sans réapprendre l'écran, sur des pages plus nettes**.

## Vérification préalable

Faite le 2026-12-08 sur `eb70a2364` (98-2 comprise, en revue). Aucun composant commun de titre, de pagination ou de liste vide : `components/ui/` n'en a pas, `lib/shared/components/` ne tient que des bandeaux. #1973 et #1525 sont ouvertes et vraies au code. Aucune autre issue sur ce sujet (titres et corps, `--state all`).

**Étape 0 du développement** : recompter les trois inventaires ci-dessous ; `git diff --name-only origin/main...<branche>` sur les branches actives pour les fichiers de § *Fichiers touchés* ; relire la 98-2 fusionnée (couleurs de `text-text-muted`, filets) avant les captures « avant ».

## Ce qui se lit au code

Chemins relatifs à `frontend/src`.

### 1. Titres de page

`<h1>` : **62 balises dans 61 fichiers** (`grep -rn "<h1" --include=*.svelte`, tests exclus), dont `/design-system`. Le relevé du kickoff en compte 55 en `font-semibold` et 7 en `font-bold`, de tailles `text-2xl` ou `text-xl` (à recompter à l'étape 0). L'en-tête de l'application ne pose aucun `<h1>` : la page en porte un seul.

Les trois pilotes :

| Écran | Titre | Action principale | Aide sous le titre |
|---|---|---|---|
| Factures, `routes/(app)/invoices/+page.svelte:293-299` | `text-2xl font-semibold text-text` | `Button` avec icône `Plus`, `data-testid="invoice-create-button"` | non |
| Factures fournisseurs, `…/supplier-invoices/+page.svelte:218-230` | `text-2xl font-semibold` | **`<a>` fait à la main** (`rounded bg-primary px-4 py-2`), `supplier-invoice-new`, seulement si `canWrite` | non |
| Comptes analytiques, `…/settings/projects/+page.svelte:163-175` | `text-2xl font-semibold` | `Button` sans icône, `project-new` | oui (`projects-subtitle`) |

### 2. Paginations

Sept écrans écrivent « Précédent / Suivant » à la main (motif `common-previous` ou texte nu `Précédent`, tests et commentaires exclus) : les deux listes pilotes, `invoices/due-dates`, `journal-entries`, `products`, `audit-log`, `contacts`, `users` et `features/open-items/OpenItemsTable.svelte` (neuf fichiers). **Seuls les deux pilotes entrent ici** ; les sept autres restent à #1525 et à leurs epics (`due-dates` : 94-4 ; `contacts` et `users` : 94-3b ; `journal-entries` : TVA).

| Pilote | Aujourd'hui |
|---|---|
| Factures, `:471-491` | compteur (`invoice-list-count-one` / `-other`), deux `Button variant="outline" size="sm"`, **toujours affichés**, désactivés aux extrémités ; pas de `data-testid` ; `offset` en état local, `limit` 20 |
| Factures fournisseurs, `:361-388` | compteur (`supplier-invoices-count-one` / `-other`), deux **`<button>` faits à la main** (`rounded border border-border px-3 py-1`), `data-testid` `supplier-invoices-count`, `-prev`, `-next` ; `offset` lu dans l'adresse, `limit` 50 |
| Comptes analytiques | aucune (liste non paginée) : rien à poser |

Les clés `common-previous` et `common-next` existent déjà, dans les quatre langues.

### 3. Listes vides

| Pilote | Aujourd'hui |
|---|---|
| Factures, `:405-406` | `<p class="text-sm text-text-muted">` + `invoice-empty-list`, sans `data-testid` ; **un seul message**, que des filtres soient posés ou non |
| Factures fournisseurs, `:283-300` | même `<p>`, `data-testid="supplier-invoices-empty"` ; **quatre messages** selon la cause (recherche, état, annulées masquées, rien) ; un test lit le texte à l'octet |
| Comptes analytiques, `:250-253` | même `<p>`, `data-testid="projects-empty"` ; une invitation à créer le premier compte |

Le chargement (`common-loading`) et l'erreur de chargement sont aussi des `<p>` ; **ils restent hors de cette story** (voir *Angles morts*).

## Décisions

### De Guy (2026-12-05 et 2026-12-08)

- **D1, règle 6** : un gabarit de page unique, bouton principal « + » à droite. **D1, règle 8** : le compteur de pages est masqué s'il n'y a qu'une page. **Q1** : les trois pilotes. **2026-12-08** : les captures des 98-1 et 98-2 lui conviennent, avec des adaptations possibles à l'usage ; la 98-3 peut partir.
- **Hors de la story, à ne pas gêner** (suggestions de Guy du 2026-12-08, accord sur la release en attente) : un filtre « payée / non payée » aux factures clients, un filtre d'état aux factures fournisseurs (#1584), une fiche de contact plus large. **Où vivent les filtres d'une liste** : dans la page, dans un bloc propre à la liste, **sous** `PageHeader` et **au-dessus** du tableau ; `PageHeader` ne porte ni filtre ni recherche.

### Choix de l'orchestration (à juger comme tels)

- **C-1. `PageHeader`** : `title` (texte déjà traduit), `description` facultatif, un seul emplacement `actions` (le bouton principal, à droite). Il rend `<header>` avec **le** `<h1>` (`text-2xl font-semibold text-text`), la description en `<p class="text-sm text-text-muted">`, les actions à droite, qui passent sous le titre quand la place manque (`flex-wrap`). Pas de fil d'Ariane, pas de retour, pas de second niveau : aucune des trois pages n'en a besoin.
- **C-2. `Pagination`** : `total`, `offset`, `limit`, `count` (le texte du compteur, déjà traduit : chaque liste a ses deux clés singulier et pluriel, **le pluriel reste choisi par la page**, le frontend recevant les messages sans sélecteur Fluent), `onoffset(nouvelOffset)`, et `data-testid` facultatif dont le composant déduit `-count`, `-prev` et `-next`. **Il porte lui-même** ses trois textes fixes (`common-previous`, `common-next`, et le nom neuf de la navigation) : les écrire à chaque site serait la duplication que #1525 dénonce. Exception assumée à l'usage de `components/ui`, dont les autres briques reçoivent leurs textes.
- **C-3. Une seule page : pas de boutons.** Quand `total <= limit`, le compteur reste (« 3 factures ») et les deux boutons disparaissent, avec la navigation. Au-delà, la navigation (`<nav aria-label>`) porte les deux `Button variant="outline" size="sm"`, **désactivés** (attribut `disabled`, natif) aux extrémités. *Motif : D1 règle 8 ; deux boutons toujours éteints sur trois factures sont du bruit.* Le compteur de plage « 51-100 sur 120 » n'est pas posé (Q1).
- **C-4. `EmptyState`** : un emplacement de texte (`children`), les attributs `data-*` transmis ; aucun titre, aucune icône, aucun bouton. Allure : bloc calme, `rounded-lg border border-dashed border-border bg-surface-alt px-6 py-10 text-center text-sm text-text-muted`. Le texte reste **la clé que la page choisit** : les quatre messages des Factures fournisseurs ne changent pas d'un mot, le composant ne les connaît pas. Le texte est rendu à l'octet (le test des Factures fournisseurs lit `textContent.trim()`).
- **C-5. Les boutons principaux** : les trois portent l'icône `Plus` et passent par `Button` ; celui des Factures fournisseurs devient `<Button href="/supplier-invoices/new">` (reste un lien, donc une navigation au clavier et au clic droit comme aujourd'hui), toujours masqué sans `canWrite`.
- **C-6. Factures : liste vide avec filtres.** Le message unique `invoice-empty-list` (« Aucune facture. ») est gardé : une cause par message, comme aux Factures fournisseurs, serait une autre story (texte, quatre langues).
- **C-7. Le nom de la navigation** : une clé neuve, `common-pagination` (fr « Pagination », de « Seitennavigation », en « Pagination », it « Impaginazione »), posée près de `common-next` dans les quatre catalogues.
- **C-8. Les classes en entier**, sans fragment assemblé (Tailwind ne voit pas `px-${n}`) ; une classe reçue du site est **ignorée**, comme pour `StatusBadge` et `Amount` : la forme est la même partout.

## Critères d'acceptation

1. **AC1 — Un seul `<h1>`, de même forme.** Les trois pages rendent **un** `<h1>` (`getByRole('heading', { level: 1 })` en compte un), de classe `text-2xl font-semibold text-text`, dans un `<header>`. Les titres, `<title>` et libellés sont inchangés dans les quatre langues.
2. **AC2 — Bouton principal à droite, avec « + ».** Les trois boutons portent l'icône `Plus` (`aria-hidden`), gardent leur `data-testid` et leur libellé ; celui des Factures fournisseurs est un `<a href="/supplier-invoices/new">` rendu par `Button`, absent sans le droit d'écrire. L'aide des Comptes analytiques reste sous le titre.
3. **AC3 — Pagination.** Sur 120 factures fournisseurs (page de 50) : compteur « 120 factures », navigation nommée (`<nav aria-label>` du catalogue), « Précédent » désactivé, « Suivant » actif ; « Suivant » demande `offset=50`, puis `100` où il se désactive ; l'adresse suit. Sur les Factures (page de 20), même comportement en état local. Les `data-testid` `supplier-invoices-count`, `-prev` et `-next` sont gardés.
4. **AC4 — Une seule page.** Quand `total <= limit` : le compteur s'affiche (singulier à 1, pluriel à 2 et plus, **choisi par la page**), **aucun** bouton, **aucune** navigation.
5. **AC5 — Un `offset` hors borne.** `Précédent` ne passe jamais sous 0, `Suivant` ne dépasse pas le total ; la page des Factures fournisseurs ramenée à la dernière page par `?offset=500` (comportement existant) est inchangée.
6. **AC6 — Liste vide.** Chaque pilote rend son message dans un `EmptyState` : même bloc pour les trois, texte identique à l'octet à celui d'aujourd'hui (quatre variantes des Factures fournisseurs comprises), `data-testid` `supplier-invoices-empty` et `projects-empty` gardés. Chargement et erreur de chargement inchangés.
7. **AC7 — Quatre langues.** `common-pagination` existe en fr-CH, de-CH, en-CH et it-CH ; aucun autre libellé n'est ajouté, changé ni retiré ; `common-previous` et `common-next` sont employés par le composant seul sur les deux pilotes.
8. **AC8 — Garde de récidive.** `components/ui/gabarit-inventory.test.ts` : (a) tout `<h1>` fait à la main, par fichier, **égale** une table close (celle d'aujourd'hui moins les trois pilotes, `/design-system` écarté avec son motif) ; (b) tout fichier qui écrit « Précédent / Suivant » à la main égale une seconde table close (les sept autres écrans) ; (c) les trois pilotes n'ont **aucun** `<h1>` à la main et emploient `PageHeader` une fois ; les deux listes emploient `Pagination`, les trois `EmptyState`. La table ne fait que raccourcir.
9. **AC9 — Rien d'autre ne change.** Données, tris, filtres, recherche, adresse (`offset`, `limit`, `status`, `cancelled`), `data-testid` des lignes, dialogues, droits. Aucun fichier de la TVA, de `contacts` ni de `users` dans le diff.
10. **AC10 — Page de référence.** `/design-system` montre le titre avec et sans aide, la pagination (page 1, page du milieu, dernière, une seule page) et la liste vide.
11. **AC11 — Manuel.** Les règles visibles de § *Manuel* sont écrites ; les mots du manuel suivent l'écran.
12. **AC12 — Captures.** Avant et après, de chaque état de § *Recette visuelle*, jointes au Dev Agent Record et au prompt de revue.

## Tâches

- [ ] **T0 — Étape 0** : § *Vérification préalable*. Relever les tests qui lisent un titre, un bouton de pagination ou un message vide (liste de départ en T3).
- [ ] **T1 — Captures « avant »**, mêmes vues et mêmes données que « après », avant tout changement.
- [ ] **T2 — Tests rouges d'abord**, commités rouges, chacun pour la bonne raison :
  - `ui/page-header/page-header.test.ts` : un `<h1>` dans un `<header>`, classes écrites en toutes lettres, description facultative, emplacement `actions` ; une classe reçue est ignorée (sonde) ;
  - `ui/pagination/pagination.test.ts` : AC3 à AC5 sur `total`/`offset`/`limit` écrits en toutes lettres (0, 1, `limit`, `limit + 1`, 120) ; `onoffset` reçoit 0, 50, 100 ; `disabled` natif ; `data-testid` déduits ; nom de la navigation lu par l'attribut ; sonde de montage (le composant monte vraiment avec le catalogue simulé `⟦clé⟧`) ;
  - `ui/empty-state/empty-state.test.ts` : texte rendu à l'octet, `data-*` transmis, classes en toutes lettres ;
  - `ui/gabarit-inventory.test.ts` : AC8, sur le modèle de `status-badge/pastilles-inventory.test.ts` ; sondes sur source synthétique (un `<h1>` en plus, un « Précédent » en plus, un composant retiré).
- [ ] **T3 — Tests existants** à adapter ou garder verts : `invoices/invoices-list-page-i18n.test.ts:160-170` exige `common-previous` et `common-next` dans la page rendue **avec une seule facture** : le test passe à deux pages (les deux clés se lisent alors) et un second cas dit l'absence de boutons à une page (AC4) ; `supplier-invoices-list-page.test.ts` (compteur, `-prev`, `-next`, vide, 120 factures : doivent rester verts sans changement) ; `settings/projects/projects-page.test.ts`.
- [ ] **T4 — Les trois composants**, dans `components/ui/{page-header,pagination,empty-state}/` (un `index.ts` chacun, en-tête `@component` qui dit quand employer et quand ne pas employer, comme `StatusBadge`).
- [ ] **T5 — Les trois pages** : C-1 à C-6. Retirer les classes et boutons faits à la main ; garder `data-testid`, clés et conditions.
- [ ] **T6 — Catalogues** : `common-pagination` dans les quatre `messages.ftl`. Recompter `sitesTotal` (`lib/shared/i18n-keys.test.ts`) depuis la source, après les fusions ; contrôler la parité des quatre langues.
- [ ] **T7 — `/design-system`** : AC10.
- [ ] **T8 — Manuel** : § *Manuel*. Numéros `% Rnnn` : le premier libre, relu sur **toutes** les branches (R461 est pris à `eb70a2364`).
- [ ] **T9 — Recette visuelle** : § *Recette visuelle*, après les captures « avant » de T1.
- [ ] **T10 — Gates** : gate ciblé entre les passes ; gate complet et **E2E complet** au dernier commit de code, base remise à zéro avant.

## Ce qui change à l'écran, pilote par pilote

- **Factures** : titre un peu plus net (même taille, même graisse), bouton « Nouvelle facture » inchangé ; compteur et boutons dans une navigation nommée ; **à une seule page, les deux boutons éteints disparaissent** ; liste vide dans un bloc calme à bord pointillé au lieu d'une ligne de texte.
- **Factures fournisseurs** : le bouton « Enregistrer une facture » prend la forme des autres boutons principaux et un « + » ; les deux boutons de pagination prennent la forme des boutons du reste de l'application (bord, survol, focus) ; à une seule page, ils disparaissent ; les quatre messages vides dans le même bloc.
- **Comptes analytiques** : titre et aide inchangés ; « Nouveau compte analytique » gagne un « + » ; message vide dans le bloc commun.

## Ce que les tests et l'E2E figent

À garder : `invoice-create-button`, `supplier-invoice-new`, `project-new`, `supplier-invoices-count`, `-prev`, `-next`, `supplier-invoices-empty`, `projects-empty`, `invoice-row-total`, `invoice-status-badge`. E2E : `invoices.spec.ts:87` (`getByRole('heading', { name: 'Factures' })`), `supplier-invoices.spec.ts:180-195` (compteur et boutons sur 55 brouillons), `supplier-internal-number.spec.ts:175` (vide), `projects.spec.ts:37` (`heading` de niveau 1 : **il doit en rester un seul**, sinon le mode strict de Playwright refuse). Relevé de départ : `grep -rn "heading\|-prev\|-next\|-empty\|-count" tests/e2e`, à refaire à l'étape 0. Le gate E2E complet fait foi.

## Garde

Une seule, `gabarit-inventory.test.ts` (AC8) : elle vaut son entretien parce que D1 (règle 1) la demande et que #1525 déploie sur sept écrans qui la raccourcissent un à un. Elle ne détecte pas : un titre sans `<h1>` ni `PageHeader` (un `<h2>` en guise de titre), une pagination sans le mot « Précédent », une liste vide faite à la main. **Aucune garde pour les listes vides** : leur forme (`<p class="text-text-muted">`) est partagée avec des textes qui n'en sont pas ; un détecteur ferait plus de faux positifs que de bien.

## Mutations à jouer

Chacune fait rougir au moins un test ; elle se joue, se constate, se restaure (puis `touch` du fichier : cargo ou Vite gardent sinon l'état muté).

1. `PageHeader` : retirer `<h1>` → AC1. Ajouter un second `<h1>` à `EmptyState` → AC1 et AC8.
2. `Pagination` : `disabled={offset === 0}` retiré de « Précédent » → AC3 ; `offset + limit >= total` devient `>` → AC3, AC5 ; retirer le masquage à une page → AC4 ; ôter `aria-label` de la navigation → AC3.
3. `EmptyState` : ajouter un texte fixe → AC6 (comparaison à l'octet).
4. Remettre un `<h1>` à la main sur Comptes analytiques → AC8 (c) ; remettre un `<button>` « Précédent » sur Factures fournisseurs → AC8 (b).
5. Retirer un `data-testid` déduit (`-next`) → AC3 et l'E2E des 55 brouillons.

## Recette visuelle

Captures **avant et après**, mêmes vues et mêmes données, 1440 px et 1280 px, thème clair, base de démonstration jetable, hors du dépôt, dans `kesh-gate-logs/s98-3/{avant,apres}/` :

- Factures : liste de plus de 20 factures (page 1, page du milieu, dernière) ; liste de moins de 20 ; liste vide ; liste vide avec un filtre posé ; fenêtre étroite (1280 px) où le bouton passe sous le titre.
- Factures fournisseurs : plus de 50 factures (page 1, dernière) ; moins de 50 ; quatre listes vides (recherche, état, annulées masquées, rien) ; utilisateur sans droit d'écriture (pas de bouton).
- Comptes analytiques : liste vide ; liste remplie ; formulaire ouvert.
- `/design-system`.

À l'œil : le bloc vide se lit-il comme un état, non comme une erreur ? la navigation est-elle discrète ? le « + » est-il à sa place à droite ?

## Manuel

Le manuel utilisateur (`docs/manual/fr/chapitres/utilisateur/`) ne montre aucune capture de ces trois listes. **Phrases à changer** : `factures-fournisseurs-et-paiements.tex:590-591` (« avec leur nombre et les boutons *Précédent* et *Suivant* » : dire que les boutons n'apparaissent que s'il y a plus d'une page) ; une phrase au chapitre des factures (`facturation.tex`, près de la ligne 36, la liste des factures) pour les 20 factures par page et les mêmes boutons ; une phrase au chapitre de la comptabilité analytique (liste vide, bouton « + »). Règles visibles à écrire : taille de page (20 et 50), boutons masqués à une page, bouton principal à droite avec « + », message d'une liste vide. Le PDF se relit aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, motifs « Précédent », « par page », « Aucune facture »). Manuel d'administration, brochure et site : rien (aucune de ces listes n'y est décrite) ; à contrôler par `grep`.

## Recoupements

| Epic | Fichiers communs | Conduite |
|---|---|---|
| **94** | 94-4 : `invoices/due-dates/+page.svelte` (pagination, hors de cette story), `lib/shared/i18n-keys.test.ts` (`sitesTotal`) ; 94-3b : `contacts`, `users` | aucune page pilote ; le compteur : garder les deux côtés, recompter après la fusion |
| **95** | `i18n-keys.test.ts` (95-4) | idem |
| **91** et **97** | `ui/` (91-1a1 crée un composant d'onglets) ; `settings/projects/+page.ts` | la 98-3 ne touche pas `+page.ts` ; l'Epic 91 prend `PageHeader` pour Paramètres |
| **92**, **96** | aucun fichier commun | — |
| **81 à 83** (TVA, contributeur) | aucun des trois pilotes, ni `components/ui` | à annoncer : `PageHeader`, `Pagination` et `EmptyState` existent ; ses écrans neufs peuvent les prendre |
| **70**, **80** | écrans neufs (`leases`, récurrentes) | leurs tableaux et titres s'inscrivent à la garde d'AC8 ou prennent les composants : **à annoncer** |
| **98-4** (suivante) | mêmes deux pages | 98-4 part de la 98-3 fusionnée |
| **98-5** (après) | page Comptes analytiques | idem |

## Angles morts assumés

- **Chargement et erreur de chargement** (`<p>` de `common-loading` et d'erreur) : hors de la story ; un composant d'état de page (chargement, erreur, vide) viendrait avec #1525 si le besoin se confirme.
- **Plage « 51-100 sur 120 »** : non posée (Q1) ; la position se lit à l'adresse (`offset`) et aux boutons.
- **Pagination de la liste des Comptes analytiques** : elle n'est pas paginée aujourd'hui et ne l'est pas ici.
- **Les 58 autres fichiers à `<h1>`** (tailles et graisses variées) : écrans non pilotes, à leur déploiement ; la table de la garde les liste.
- **Deux apparences pendant le déploiement** : sept écrans gardent l'ancienne pagination jusqu'à #1525 ; l'ensemble clos d'AC8 les borne.
- **Filtres, recherche, bouton secondaire d'en-tête** : hors du gabarit (voir *Décisions*) ; un second bouton à droite serait une option de plus, ajoutée le jour où un écran en a besoin.

## Splitting

Modules de production : **trois** (`components/ui`, les trois pages — une par domaine —, `kesh-i18n`). Pas de découpage. Si la validation recycle ses défauts, la ligne de coupe est prête : **98-3a** `PageHeader` et `EmptyState` sur trois pages ; **98-3b** `Pagination` sur les deux listes. Non recommandée : mêmes pages, mêmes captures deux fois.

## Notes de version

- Listes des factures, des factures fournisseurs et des comptes analytiques : un titre, un bouton principal et un message de liste vide de même forme. Les boutons « Précédent » et « Suivant » ne s'affichent que lorsque la liste compte plus d'une page.

## Fichiers touchés

Dans `frontend/src` : `lib/components/ui/{page-header,pagination,empty-state}/` (neufs, avec leurs tests) ; `lib/components/ui/gabarit-inventory.test.ts` (neuf) ; `routes/(app)/{invoices,supplier-invoices,settings/projects}/+page.svelte` ; leurs tests (`invoices-list-page-i18n.test.ts`) ; `routes/design-system/+page.svelte` ; `lib/shared/i18n-keys.test.ts` (compteur) ; `crates/kesh-i18n/locales/{fr-CH,de-CH,en-CH,it-CH}/messages.ftl` ; manuel : `facturation.tex`, `factures-fournisseurs-et-paiements.tex`, `comptabilite-analytique.tex`. Aucun PDF commité. Pas de CHANGELOG.

## Questions au Project Lead

- **Q1.** Faut-il montrer la plage « 51-100 sur 120 » à côté du nombre de factures ? *Recommandation : non dans cette story ; on le verra sur les captures, et s'il manque, une phrase de plus au composant le règle partout.*

## Dev Agent Record

*À remplir au développement.*

## Change Log

- 2026-12-08 — Fiche rédigée (Opus 5.5) d'après le code de `eb70a2364`, `drafted`, et son prompt de validation P1. Aucun code, aucune écriture sur GitHub.
