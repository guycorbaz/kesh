# Story 98.3 — Un titre de page, une pagination et une liste vide de même forme, sur trois écrans

Status: done

Epic 98 (`planning-artifacts/epic-98-socle-interface.md`), release visée : v0.26.0 (18 décembre 2026, numéro provisoire). Issue : **#1973** (N4 du fichier d'epic). **#1525** garde le déploiement de la pagination aux autres écrans. Aucune migration, aucun changement d'API, aucune règle comptable. **Deux libellés neufs** (le nom de la navigation par pages et la plage « 51–100 sur 120 »), dans les quatre langues.

## Story

En tant que **personne qui tient ses comptes dans Kesh**,
je veux **que le titre d'une page, le passage d'une page de liste à l'autre et le message d'une liste vide aient partout la même forme**,
afin de **me repérer sans réapprendre l'écran, sur des pages plus nettes**.

## Vérification préalable

Faite le 2026-12-08 sur `eb70a2364` (98-2 comprise, en revue) ; reprise sur la tête de la 98-2 (`5f7f2af90`) à la remédiation de la P1. Aucun composant commun de titre, de pagination ou de liste vide : `components/ui/` n'en a pas, `lib/shared/components/` ne tient que des bandeaux. #1973 et #1525 sont ouvertes et vraies au code. Aucune autre issue sur ce sujet (titres et corps, `--state all`).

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

**Neuf fichiers** écrivent « Précédent / Suivant » à la main (motif `common-previous` ou texte nu `Précédent`, tests et commentaires exclus) : les **deux listes pilotes** et **sept autres** (`invoices/due-dates`, `journal-entries`, `products`, `audit-log`, `contacts`, `users` et `features/open-items/OpenItemsTable.svelte`). **Seuls les deux pilotes entrent ici** ; les sept autres restent à #1525 et à leurs epics (`due-dates` : 94-3 ; `contacts` et `users` : 94-3b ; `journal-entries` : TVA).

| Pilote | Aujourd'hui |
|---|---|
| Factures, `:471-491` | compteur (`invoice-list-count-one` / `-other`, sans plage), deux `Button variant="outline" size="sm"`, **toujours affichés**, désactivés aux extrémités ; pas de `data-testid` ; `offset` en état local, `limit` 20 |
| Factures fournisseurs, `:361-388` | compteur (`supplier-invoices-count-one` / `-other`, sans plage), deux **`<button>` faits à la main** (`rounded border border-border px-3 py-1`), `data-testid` `supplier-invoices-count`, `-prev`, `-next` ; `offset` lu dans l'adresse, `limit` 50 |
| Comptes analytiques | aucune (liste non paginée) : rien à poser |

Les clés `common-previous` et `common-next` existent déjà, dans les quatre langues. Le modèle de la plage est `audit-log-range` (`{ $from }–{ $to } sur { $total }`, quatre langues), que la liste du journal d'audit écrit à la main (`audit-log/+page.svelte:421`).

### 3. Listes vides

| Pilote | Aujourd'hui |
|---|---|
| Factures, `:405-406` | `<p class="text-sm text-text-muted">` + `invoice-empty-list`, sans `data-testid` ; **un seul message**, que des filtres soient posés ou non |
| Factures fournisseurs, `:283-300` | même `<p>`, `data-testid="supplier-invoices-empty"` ; **quatre messages** selon la cause (recherche, état, annulées masquées, rien) ; un test lit le texte à l'octet |
| Comptes analytiques, `:250-253` | même `<p>`, `data-testid="projects-empty"` ; une invitation à créer le premier compte |

Le chargement (`common-loading`) et l'erreur de chargement sont aussi des `<p>` ; **ils restent hors de cette story** (voir *Angles morts*).

## Décisions

### De Guy (2026-12-05 et 2026-12-08)

- **D1, règle 6** : un gabarit de page unique, bouton principal « + » à droite. **D1, règle 8** (texte du fichier d'epic) : « compteur « 1-N sur N » masqué s'il n'y a qu'une page ». **Q1 de l'epic** : les trois pilotes. **2026-12-08** : les captures des 98-1 et 98-2 lui conviennent, avec des adaptations possibles à l'usage ; la 98-3 peut partir.
- **Hors de la story, à ne pas gêner** (suggestions de Guy du 2026-12-08, accord sur la release en attente) : un filtre « payée / non payée » aux factures clients, un filtre d'état aux factures fournisseurs (#1584), une fiche de contact plus large. **Où vivent les filtres d'une liste** : dans la page, dans un bloc propre à la liste, **sous** `PageHeader` et **au-dessus** du tableau ; `PageHeader` ne porte ni filtre ni recherche.

### Choix de l'orchestration (à juger comme tels)

- **C-1. `PageHeader`** : `title` (texte déjà traduit), `description` facultatif, un seul emplacement `actions` (le bouton principal, à droite). Il rend `<header>` avec **le** `<h1>` (`text-2xl font-semibold text-text`), la description en `<p class="text-sm text-text-muted">`, les actions à droite, sur la même ligne : le bloc du titre est en `min-w-0` (il se resserre, son texte passe à la ligne) et un `gap-4` le sépare des actions ; **pas de `flex-wrap`**. Pas de fil d'Ariane, pas de retour, pas de second niveau : aucune des trois pages n'en a besoin.
- **C-2. `Pagination`** : `total`, `offset`, `limit`, `count` (le texte du nombre d'éléments, déjà traduit : chaque liste a ses deux clés singulier et pluriel, **le pluriel reste choisi par la page**, le frontend recevant les messages sans sélecteur Fluent), `onoffset(nouvelOffset)`, et `data-testid` facultatif dont le composant déduit `-count`, `-prev` et `-next`. **Il porte lui-même** ses quatre textes fixes (`common-previous`, `common-next`, et les deux noms neufs : la navigation et la plage) : les écrire à chaque site serait la duplication que #1525 dénonce. Exception assumée à l'usage de `components/ui`, dont les autres briques reçoivent leurs textes.
- **C-3. Une seule page : ni plage, ni boutons.** La navigation ne se masque que si `offset === 0 && total <= limit` (une page 2 que la liste a laissée sans élément garde ses boutons, pour revenir). **La plage se masque aussi quand `total` vaut 0** : un échec de chargement avec `offset > 0` laisse `total` à 0, et « 51–0 sur 0 » serait faux ; les boutons restent alors, pour revenir. Alors le nombre d'éléments reste (« 3 factures ») ; la plage et les deux boutons disparaissent, avec la navigation. Au-delà, le nombre d'éléments est suivi de la **plage « 51–100 sur 120 »** (clé commune `common-pagination-range`, `{ $from }–{ $to } sur { $total }`, modèle `audit-log-range`) et la navigation (`<nav aria-label>`) porte les deux `Button variant="outline" size="sm"`, **désactivés** (attribut `disabled`, natif) aux extrémités ; `to` vaut `min(offset + limit, total)`. *Motif : D1 règle 8, qui masque la plage « 1-N sur N » à une page et la montre au-delà ; deux boutons toujours éteints sur trois factures sont du bruit.* **Choix de l'orchestration** : garder « 3 factures » à une page et y masquer les boutons, la règle 8 ne parlant que de la plage.
- **C-4. `EmptyState`** : un emplacement de texte (`children`), les attributs `data-*` transmis ; aucun titre, aucune icône, aucun bouton. Allure : bloc calme, `rounded-lg border border-dashed border-border bg-surface-alt px-6 py-10 text-center text-sm text-text-muted`. Le texte reste **la clé que la page choisit** : les quatre messages des Factures fournisseurs ne changent pas d'un mot, le composant ne les connaît pas. Le texte est rendu à l'octet (le test des Factures fournisseurs lit `textContent.trim()`).
- **C-5. Les boutons principaux** : les trois portent l'icône `Plus` et passent par `Button` ; celui des Factures fournisseurs devient `<Button href="/supplier-invoices/new">` (reste un lien, donc une navigation au clavier et au clic droit comme aujourd'hui), toujours masqué sans `canWrite`.
- **C-6. Factures : liste vide avec filtres.** Le message unique `invoice-empty-list` (« Aucune facture. ») est gardé : une cause par message, comme aux Factures fournisseurs, serait une autre story (texte, quatre langues).
- **C-7. Le nom de la navigation** : une clé neuve, `common-pagination` (fr « Pagination », de « Seitennavigation », en « Pagination », it « Impaginazione ») et `common-pagination-range` (fr « { $from }–{ $to } sur { $total } », de « von », en « of », it « di »), posées près de `common-next` dans les quatre catalogues.
- **C-8. Les classes en entier**, sans fragment assemblé (Tailwind ne voit pas `px-${n}`) ; une classe reçue du site est **ignorée**, comme pour `StatusBadge` et `Amount` : la forme est la même partout.

## Critères d'acceptation

1. **AC1 — Un seul `<h1>`, de même forme.** Les trois pages rendent **un** `<h1>` (`getByRole('heading', { level: 1 })` en compte un), de classe `text-2xl font-semibold text-text`, dans un `<header>`. Les titres, `<title>` et libellés sont inchangés dans les quatre langues.
2. **AC2 — Bouton principal à droite, avec « + ».** Les trois boutons portent l'icône `Plus` (`aria-hidden`), gardent leur `data-testid` et leur libellé ; celui des Factures fournisseurs est un `<a href="/supplier-invoices/new">` rendu par `Button`, absent sans le droit d'écrire. L'aide des Comptes analytiques reste sous le titre.
3. **AC3 — Pagination.** Sur 120 factures fournisseurs (page de 50) : compteur « 120 factures » et plage « 1–50 sur 120 », navigation nommée (`<nav aria-label>` du catalogue), « Précédent » désactivé, « Suivant » actif ; « Suivant » demande `offset=50` (plage « 51–100 sur 120 »), puis `100` (« 101–120 sur 120 ») où il se désactive ; l'adresse suit. Sur les Factures (page de 20), même comportement en état local. Les `data-testid` `supplier-invoices-count`, `-prev` et `-next` sont gardés.
4. **AC4 — Une seule page.** Quand `offset === 0 && total <= limit` : le compteur s'affiche (singulier à 1, pluriel à 2 et plus, **choisi par la page**), **aucune plage**, **aucun** bouton, **aucune** navigation. À `total` 0, rien de plus que le compteur de la page ; avec `offset > 0` et `total` 0, **aucune plage** (jamais « 51–0 sur 0 »), les deux boutons restent, « Précédent » actif : cas du **composant** ; sur les deux pages pilotes, la pagination n'est montrée que sous une liste non vide, donc un échec de chargement ne l'atteint pas (revue P1, L2).
5. **AC5 — Un `offset` hors borne, une dernière page vidée.** `Précédent` ne passe jamais sous 0, `Suivant` ne dépasse pas le total ; la page des Factures fournisseurs ramenée à la dernière page par `?offset=500` (comportement existant, `supplier-invoices/+page.svelte:190-195`) est inchangée. **Les Factures** reçoivent le même repli : si la page chargée est vide alors que `total > 0` et `offset > 0` (suppression du seul élément de la dernière page, `confirmDelete` puis `load()`), `offset` passe à la dernière page, `Math.floor((total - 1) / limit) * limit`, sans liste vide ni navigation perdue ; un test le prouve (`invoices-list-page-i18n.test.ts` ou un fichier voisin : 21 factures, `offset` 20, suppression de la 21e).
6. **AC6 — Liste vide.** Chaque pilote rend son message dans un `EmptyState` : même bloc pour les trois, texte identique à l'octet à celui d'aujourd'hui (quatre variantes des Factures fournisseurs comprises), `data-testid` `supplier-invoices-empty` et `projects-empty` gardés. Chargement et erreur de chargement inchangés.
7. **AC7 — Quatre langues.** `common-pagination` et `common-pagination-range` existent en fr-CH, de-CH, en-CH et it-CH ; aucun autre libellé n'est ajouté, changé ni retiré ; `common-previous`, `common-next` et la plage sont employés par le composant seul sur les deux pilotes.
8. **AC8 — Garde de récidive.** `components/ui/gabarit-inventory.test.ts` lit le **balisage** de chaque `.svelte` par `svelte/compiler` (modèle `status-badge/pastilles.test-helper.ts`), pas le texte brut, et **compte par fichier** : (a) les `<h1>` faits à la main **égalent** une table close (celle d'aujourd'hui moins les trois pilotes) ; (b) les fichiers dont le balisage écrit « Précédent / Suivant » ou les clés `common-previous` / `common-next` égalent une seconde table close (les sept autres écrans) ; `page-header.svelte` (le `<h1>`) et `pagination.svelte` (les deux clés) sont **exemptés**, comme les composants le sont dans la garde des pastilles ; `/design-system` aussi, avec son motif écrit : sa page de référence montre plusieurs `PageHeader`, donc plusieurs `<h1>` (exception écrite, aucune option de niveau au composant) ; (c) les trois pilotes n'ont **aucun** `<h1>` à la main et emploient `PageHeader` une fois ; les deux listes emploient `Pagination`, les trois `EmptyState`. La table ne fait que raccourcir.
9. **AC9 — Rien d'autre ne change**, hors le repli de la dernière page des Factures (AC5). Données, tris, filtres, recherche, adresse (`offset`, `limit`, `status`, `cancelled`), `data-testid` des lignes, dialogues, droits. Aucun fichier de la TVA, de `contacts` ni de `users` dans le diff.
10. **AC10 — Page de référence.** `/design-system` montre le titre avec et sans aide, la pagination (page 1, page du milieu, dernière, une seule page) et la liste vide.
11. **AC11 — Manuel.** Les règles visibles de § *Manuel* sont écrites ; les mots du manuel suivent l'écran.
12. **AC12 — Captures.** Avant et après, de chaque état de § *Recette visuelle*, jointes au Dev Agent Record et au prompt de revue.

## Tâches

- [x] **T0 — Étape 0** : § *Vérification préalable*. Relever les tests qui lisent un titre, un bouton de pagination ou un message vide (liste de départ en T3).
- [x] **T1 — Captures « avant »**, mêmes vues et mêmes données que « après », avant tout changement.
- [x] **T2 — Tests rouges d'abord**, commités rouges, chacun pour la bonne raison :
  - `ui/page-header/page-header.test.ts` : un `<h1>` dans un `<header>`, classes écrites en toutes lettres, description facultative, emplacement `actions` ; une classe reçue est ignorée (sonde) ;
  - `ui/pagination/pagination.test.ts` : AC3 à AC5 sur `total`/`offset`/`limit` écrits en toutes lettres (0, 1, `limit`, `limit + 1`, 120) ; `onoffset` reçoit 0, 50, 100 ; `disabled` natif ; `data-testid` déduits ; nom de la navigation lu par l'attribut ; plage `from`/`to` (1–50, 51–100, 101–120) absence de plage à une page, **absence de plage quand `total` vaut 0 avec `offset` 50** (boutons gardés) ; sonde de montage (le composant monte vraiment avec le catalogue simulé `⟦clé⟧`) ;
  - `ui/empty-state/empty-state.test.ts` : texte rendu à l'octet, `data-*` transmis, classes en toutes lettres ;
  - `ui/gabarit-inventory.test.ts` : AC8, sur le modèle de `status-badge/pastilles-inventory.test.ts` et de son aide `pastilles.test-helper.ts` (`svelte/compiler`) ; sondes sur source synthétique (un `<h1>` en plus, un « Précédent » en plus, un composant retiré, un `<h1>` en commentaire qui ne compte pas).
- [x] **T3 — Tests existants** à adapter ou garder verts : `invoices/invoices-list-page-i18n.test.ts:160-170` exige `common-previous` et `common-next` dans la page rendue **avec une seule facture** : le test passe à deux pages (les deux clés se lisent alors) et un second cas dit l'absence de boutons à une page (AC4) ; `supplier-invoices-list-page.test.ts` (compteur, `-prev`, `-next`, vide, 120 factures : doivent rester verts sans changement ; **si** un cas lit le texte exact du compteur, la plage s'y ajoute) ; `settings/projects/projects-page.test.ts` ; **`lib/shared/navigation/link-class.test.ts:331`** : la table `AUTRES_COULEURS`, comparée par `toEqual`, perd la ligne `supplier-invoices/+page.svelte text-primary-foreground` (le bouton plein fait à la main devient `Button`) ; un cas neuf ou adapté pour le repli des Factures (AC5).
- [x] **T4 — Les trois composants**, dans `components/ui/{page-header,pagination,empty-state}/` (un `index.ts` chacun, en-tête `@component` qui dit quand employer et quand ne pas employer, comme `StatusBadge`).
- [x] **T5 — Les trois pages** : C-1 à C-6, et le repli des Factures (AC5, `load`). Retirer les classes et boutons faits à la main ; garder `data-testid`, clés et conditions.
- [x] **T6 — Catalogues** : `common-pagination` et `common-pagination-range` dans les quatre `messages.ftl`. Recompter `sitesTotal` (`lib/shared/i18n-keys.test.ts`) depuis la source, après les fusions ; contrôler la parité des quatre langues.
- [x] **T7 — `/design-system`** : AC10.
- [x] **T8 — Manuel** : § *Manuel*. Numéros `% Rnnn` : le premier libre, relu sur **toutes** les branches (R461 est pris à `eb70a2364`).
- [x] **T9 — Recette visuelle** : § *Recette visuelle*, après les captures « avant » de T1.
- [x] **T10 — Gates** : gate ciblé entre les passes ; gate complet et **E2E complet** au dernier commit de code, base remise à zéro avant.

## Ce qui change à l'écran, pilote par pilote

- **Factures** : titre un peu plus net (même taille, même graisse), bouton « Nouvelle facture » inchangé ; compteur, plage « 51–100 sur 120 » et boutons dans une navigation nommée ; **à une seule page, la plage et les deux boutons éteints disparaissent** ; après la suppression du seul élément de la dernière page, la liste revient à la page d'avant au lieu de rester vide ; liste vide dans un bloc calme à bord pointillé au lieu d'une ligne de texte.
- **Factures fournisseurs** : le bouton « Enregistrer une facture » prend la forme des autres boutons principaux et un « + » ; les deux boutons de pagination prennent la forme des boutons du reste de l'application (bord, survol, focus) ; à une seule page, ils disparaissent avec la plage ; les quatre messages vides dans le même bloc.
- **Comptes analytiques** : titre et aide inchangés ; « Nouveau compte analytique » gagne un « + » ; message vide dans le bloc commun.

## Ce que les tests et l'E2E figent

À garder : `invoice-create-button`, `supplier-invoice-new`, `project-new`, `supplier-invoices-count`, `-prev`, `-next`, `supplier-invoices-empty`, `projects-empty`, `invoice-row-total`, `invoice-status-badge`. E2E : `invoices.spec.ts:87` (`getByRole('heading', { name: 'Factures' })`), `supplier-invoices.spec.ts:180-195` (compteur et boutons sur 55 brouillons), `supplier-internal-number.spec.ts:175` (vide), `projects.spec.ts:37` (`heading` de niveau 1 : **il doit en rester un seul**, sinon le mode strict de Playwright refuse). Relevé de départ : `grep -rn "heading\|-prev\|-next\|-empty\|-count" tests/e2e`, à refaire à l'étape 0. Le gate E2E complet fait foi.

## Garde

Une seule, `gabarit-inventory.test.ts` (AC8) : elle vaut son entretien parce que D1 (règle 1) la demande et que #1525 déploie sur sept écrans qui la raccourcissent un à un. Lue au balisage, elle ignore un `<h1>` ou un « Précédent » en commentaire ou en chaîne de script. Elle ne détecte pas : un titre sans `<h1>` ni `PageHeader` (un `<h2>` en guise de titre), une pagination sans le mot « Précédent », une liste vide faite à la main. **Aucune garde pour les listes vides** : leur forme (`<p class="text-text-muted">`) est partagée avec des textes qui n'en sont pas ; un détecteur ferait plus de faux positifs que de bien.

## Mutations à jouer

Chacune fait rougir au moins un test ; elle se joue, se constate, se restaure (puis `touch` du fichier : cargo ou Vite gardent sinon l'état muté).

1. `PageHeader` : retirer `<h1>` → AC1. Ajouter un second `<h1>` à `EmptyState` → AC1 et AC8.
2. `Pagination` : `disabled={offset === 0}` retiré de « Précédent » → AC3 ; `offset + limit >= total` devient `>` → AC3, AC5 ; retirer le masquage à une page → AC4 ; ôter `aria-label` de la navigation → AC3.
3. `EmptyState` : ajouter un texte fixe → AC6 (comparaison à l'octet).
4. Remettre un `<h1>` à la main sur Comptes analytiques → AC8 (c) ; remettre un `<button>` « Précédent » sur Factures fournisseurs → AC8 (b).
5. Retirer un `data-testid` déduit (`-next`) → AC3 et l'E2E des 55 brouillons.

## Recette visuelle

Captures **avant et après**, mêmes vues et mêmes données, 1440 px et 1280 px, thème clair, base de démonstration jetable, hors du dépôt, dans `kesh-gate-logs/s98-3/{avant,apres}/` :

- Factures : liste de plus de 20 factures (page 1, page du milieu, dernière) ; liste de moins de 20 ; liste vide ; liste vide avec un filtre posé ; suppression du seul élément de la dernière page (21 factures, page 2).
- Factures fournisseurs : plus de 50 factures (page 1, dernière) ; moins de 50 ; quatre listes vides (recherche, état, annulées masquées, rien) ; utilisateur sans droit d'écriture (pas de bouton).
- Comptes analytiques : liste vide ; liste remplie ; formulaire ouvert ; **1280 px, en français et en allemand** (titre long et bouton « + » sur la même ligne, le titre se resserre ; rien ne déborde).
- `/design-system`.

À l'œil : le bloc vide se lit-il comme un état, non comme une erreur ? la navigation est-elle discrète ? le « + » est-il à sa place à droite ?

## Manuel

Le manuel utilisateur (`docs/manual/fr/chapitres/utilisateur/`) ne montre aucune capture de ces trois listes. **Phrases à changer** : `factures-fournisseurs-et-paiements.tex:590-591` (« avec leur nombre et les boutons *Précédent* et *Suivant* » : dire que les boutons et la plage « 51–100 sur 120 » n'apparaissent que s'il y a plus d'une page) ; une phrase au chapitre des factures (`facturation.tex`, près de la ligne 36, la liste des factures) pour les 20 factures par page et les mêmes boutons ; une phrase au chapitre de la comptabilité analytique (liste vide, bouton « + »). Règles visibles à écrire : taille de page (20 et 50), plage et boutons masqués à une page, retour à la dernière page quand on supprime la seule facture de la page (Factures), bouton principal à droite avec « + », message d'une liste vide. Le PDF se relit aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, motifs « Précédent », « sur », « par page », « Aucune facture »). Manuel d'administration, brochure et site : rien (aucune de ces listes n'y est décrite) ; à contrôler par `grep`.

## Recoupements

| Epic | Fichiers communs | Conduite |
|---|---|---|
| **94** | 94-3 : `invoices/due-dates/+page.svelte` (pagination, hors de cette story), `lib/shared/i18n-keys.test.ts` (`sitesTotal`) ; 94-3b : `contacts`, `users` ; `epic/94` touche aussi les quatre `messages.ftl` et `facturation.tex` | aucune page pilote ; `messages.ftl` et le compteur : garder les deux côtés, recompter après la fusion |
| **95** et **96** | Recontrôlé le 2026-12-08 par `git diff --name-only origin/main...<branche>` (`epic/95-tableau-de-bord`, `story/96-6-ide-de-la-societe`, `96-7-export-droits`, `96-8-cout-investi`, `epic/96-corrections-p2`) : **`messages.ftl` des quatre langues** (96-6, 96-7, 96-8 et Epic 95) ; **`i18n-keys.test.ts`** (Epic 95 et 96-8, 96-6, 96-7) ; **`factures-fournisseurs-et-paiements.tex`** (96-6, 96-7, 96-8, `epic/96`) et **`facturation.tex`** (Epic 95, 96-6, 96-7, `epic/94`), deux fichiers de la 98-3 (T8) | `messages.ftl` : les deux clés neuves vont près de `common-next`, les autres branches écrivent ailleurs, garder les deux côtés ; recompter `sitesTotal` après la fusion ; manuel : phrases ajoutées, aucune ligne existante réécrite, garder les deux côtés |
| **91** et **97** | `ui/` (91-1a1 crée un composant d'onglets) ; `settings/projects/+page.ts` | la 98-3 ne touche pas `+page.ts` ; l'Epic 91 prend `PageHeader` pour Paramètres |
| **92** | aucun fichier commun | — |
| **81 à 83** (TVA, contributeur) | aucun des trois pilotes, ni `components/ui` | à annoncer : `PageHeader`, `Pagination` et `EmptyState` existent ; ses écrans neufs peuvent les prendre |
| **70**, **80** | écrans neufs (`leases`, récurrentes) | leurs tableaux et titres s'inscrivent à la garde d'AC8 ou prennent les composants : **à annoncer** |
| **98-4** (suivante) | mêmes deux pages | 98-4 part de la 98-3 fusionnée |
| **98-5** et **98-6** (après) | page Comptes analytiques | idem |
| **77-13** (PR #1983, `origin/docs/77-13-analytique-export`, pas encore dans `main` le 2026-12-08) | réécrit `comptabilite-analytique.tex` et livre la capture `comptes-analytiques.png` | la 98-3 n'y ajoute qu'une phrase (T8) ; **la capture se reprend une seule fois, après la 98-5 et la 98-6**, non à la 98-3 ; relire `% Rnnn` et le fichier après la fusion de #1983 |

## Angles morts assumés

- **Chargement et erreur de chargement** (`<p>` de `common-loading` et d'erreur) : hors de la story ; un composant d'état de page (chargement, erreur, vide) viendrait avec #1525 si le besoin se confirme.
- **Pagination de la liste des Comptes analytiques** : elle n'est pas paginée aujourd'hui et ne l'est pas ici.
- **Les 57 autres fichiers à `<h1>`** (hors `/design-system`, exempté avec son motif d'AC8) (tailles et graisses variées) : écrans non pilotes, à leur déploiement ; la table de la garde les liste.
- **Deux apparences pendant le déploiement** : sept écrans gardent l'ancienne pagination jusqu'à #1525 ; l'ensemble clos d'AC8 les borne.
- **Filtres, recherche, bouton secondaire d'en-tête** : hors du gabarit (voir *Décisions*) ; un second bouton à droite serait une option de plus, ajoutée le jour où un écran en a besoin.
- **Factures fournisseurs, page vide à l'offset même de la dernière page** (suppression concurrente entre le décompte et la lecture) : la liste garde sa valeur précédente, sans « Chargement… » figé ; un rechargement en sort (revue P2).

## Splitting

Modules de production : **trois** (`components/ui`, les trois pages — une par domaine —, `kesh-i18n`). Pas de découpage. Si la validation recycle ses défauts, la ligne de coupe est prête : **98-3a** `PageHeader` et `EmptyState` sur trois pages ; **98-3b** `Pagination` sur les deux listes. Non recommandée : mêmes pages, mêmes captures deux fois.

## Notes de version

- Listes des factures, des factures fournisseurs et des comptes analytiques : un titre, un bouton principal et un message de liste vide de même forme. La plage affichée (« 51–100 sur 120 ») et les boutons « Précédent » et « Suivant » ne s'affichent que lorsque la liste compte plus d'une page.
- Factures : après la suppression de la seule facture de la dernière page, la liste revient à la page précédente au lieu de rester vide.

## Fichiers touchés

Dans `frontend/src` : `lib/components/ui/{page-header,pagination,empty-state}/` (neufs, avec leurs tests) ; `lib/components/ui/gabarit-inventory.test.ts` (neuf) ; `routes/(app)/{invoices,supplier-invoices,settings/projects}/+page.svelte` (Factures : `load` gagne le repli) ; leurs tests (`invoices-list-page-i18n.test.ts`) ; `routes/design-system/+page.svelte` ; `lib/shared/i18n-keys.test.ts` (compteur) ; `lib/shared/navigation/link-class.test.ts` (une ligne de table en moins) ; leur test du repli des Factures ; `crates/kesh-i18n/locales/{fr-CH,de-CH,en-CH,it-CH}/messages.ftl` ; manuel : `facturation.tex`, `factures-fournisseurs-et-paiements.tex`, `comptabilite-analytique.tex`. Aucun PDF commité. Pas de CHANGELOG.

## À tracer par l'orchestrateur (revue P1, hors périmètre)

- **Issue ouverte, #1987** : sur Factures et Factures fournisseurs, une erreur de chargement s'affiche comme une liste vide (antérieur à la 98-3).
- **Tracé** : l'Échéancier, les Contacts et les Articles n'ont pas le repli vers la dernière page après suppression (#1988) ; « Nouvelle facture » s'affiche au rôle Consultation alors que la route est réservée au Comptable (#1986).
- **Focus** : le focus perdu au changement de page reste pour #1525.

## Questions au Project Lead

Aucune : la plage est tranchée par la règle 8 de D1 (approuvée), et le choix de garder « 3 factures » à une page est déclaré en C-3 comme choix de l'orchestration.

## Dev Agent Record

Développement : Opus 5.5, 2026-12-08, sur `story/98-3-gabarit-de-page` (tête de départ `a8dc33778`). Étape 0 : les trois inventaires recomptés au code, identiques à la fiche (61 fichiers et 62 `<h1>` dont `/design-system` ; 9 fichiers à pagination faite à la main ; recoupements `git diff --name-only origin/main...<branche>` relus, `comptabilite-analytique.tex` et #1983 : **la PR n'est pas dans `main`**, voir ci-dessous).

**Livré.** `components/ui/{page-header,pagination,empty-state}/` (`index.ts`, en-tête `@component`) ; `gabarit.test-helper.ts` et `gabarit-inventory.test.ts` (garde AC8 par `svelte/compiler`, tables : 57 `<h1>` hors pilotes et `/design-system`, 7 paginations) ; les trois pages (T5) ; `common-pagination` et `common-pagination-range` dans les quatre `messages.ftl` ; section « Titre de page, pagination et liste vide » de `/design-system` ; manuel : `facturation.tex` (R462 à R467) et `factures-fournisseurs-et-paiements.tex` (3 phrases).

**Choix et écarts, au code.**
- Le compteur et la plage sont deux `<span>` côte à côte (`-count` seul porte le `data-testid` du compteur, comme avant) ; aucun `data-testid` de plage.
- **Plage masquée aussi quand `offset >= total`** (en plus de `total` 0) : `?offset=500` transitoire ne dit jamais « 501–120 ». Un test le dit.
- Factures : `data-testid="invoice-pagination"` ajouté (la fiche n'en avait pas) pour les tests ; le repli (AC5) pose `replie` dans `load()` et laisse `loading` vrai entre les deux lectures, sans flash de liste vide.
- `sitesTotal` de `i18n-keys.test.ts` **inchangé à 4279** : les quatre sites du composant remplacent les quatre des deux pages (recompté par le test, qui passe).
- Un clic simulé sur un bouton `disabled` passe en jsdom ; le test ne le tente pas et vérifie l'attribut natif (le navigateur ne livre aucun clic).
- `Button href` rend un `<a>` : `link-class.test.ts` perd la ligne `supplier-invoices … text-primary-foreground`.
- **`comptabilite-analytique.tex` non modifié** (consigne de l'orchestrateur : #1983 n'est pas entrée dans `main`) : **restent à écrire après la fusion de #1983** les phrases du bouton « + » à droite du titre et du bloc de liste vide de Comptes analytiques (règles R468 et R469 proposées ; `% R462` à `% R467` sont pris, R461 était le dernier sur toutes les branches et worktrees lus).

**Tests rouges d'abord** (commit `6922a4cb8`, squelettes qui rendent un `<div>` vide) : 43 échecs sur 8 fichiers, chacun sur son assertion.

**Mutations** (`kesh-gate-logs/s98-3/mutations*.log`), toutes vues rouges puis restaurées par `git checkout` et `touch`, `git status` propre ensuite : 1a `<h1>` retiré de `PageHeader` (8 tests, 5 fichiers) ; 1b second `<h1>` dans `EmptyState` (10 tests ; `gabarit-inventory` et `empty-state` rougissent) ; 2a `disabled` de Précédent retiré (3) ; **2b `>=` devient `>` : d'abord VERT** (120 éléments ne touchent pas la frontière) → test ajouté (100 éléments, 2 pages), puis rouge (1) ; 2c masquage à une page retiré (7) ; 2d `aria-label` retiré (5) ; 2e plage à `total` 0 (2) ; 3 texte fixe dans `EmptyState` (7) ; 4a `<h1>` remis sur Comptes analytiques (2, garde AC8 c) ; 4b « Précédent » à la main sur Factures fournisseurs (2, garde AC8 b) ; 5 `data-testid` `-next` retiré (4 tests unitaires **et** `supplier-invoices.spec.ts:153`, E2E des 55 brouillons, 1 échec sur 4) ; 6 repli des Factures retiré (1).

**Contrôles** (journaux dans `kesh-gate-logs/s98-3/`) : `npm run check` 0 erreur (30 avertissements, existants) ; `lint-i18n-ownership` PASS ; `test:unit` complet 406 fichiers, 7195 tests verts (avant l'ajout du test de la frontière, +1 ensuite, repassé en ciblé) ; `npm run build` ok ; `cargo test -p kesh-i18n` 43 tests verts (cible cargo propre à `kesh-gate-logs/s98-3/cible-i18n`, retirée) ; E2E ciblé (backend et base `kesh_98_3`, port 3983, montage de `docs/testing.md`) : `invoices`, `supplier-invoices`, `supplier-internal-number`, `projects`, `destructive-buttons`, `sidebar-navigation`, `supplier-invoice-scan`, `supplier-documents`, `reports-navigation` : **87 verts, 0 échec**. Ni gate complet ni E2E complet : à l'orchestrateur. Binaire `kesh-api` de la 98-2 réutilisé pour les captures : les deux clés neuves y manquent, le frontend retombe sur leur repli français (identique au catalogue fr-CH) ; aucune capture ne montre la pagination en allemand.

**Captures** (AC12), `kesh-gate-logs/s98-3/{avant,apres}/` en 1440 et 1280, pages entières, données inventées (45 factures, 58 factures fournisseurs, 4 comptes analytiques, un lecteur sans droit d'écriture) ; page `avant-apres.html`. Lu à l'œil : la plage « 21–40 sur 45 » se lit bien à côté du compteur et la navigation est discrète ; le bloc vide à bord pointillé se lit comme un état, mais son bord est très pâle (jugement à Guy) ; le « + » est à droite, sur la ligne du titre ; Comptes analytiques en allemand à 1280 px : titre, aide sur deux lignes et bouton « Neues analytisches Konto » tiennent sans débordement ; la suppression de la 45e facture ramène à une liste pleine (« 44 factures », limite 44) au lieu de « Aucune facture. ».

**Angles morts.** Les trois pilotes seulement ; aucune garde pour les listes vides (voir *Garde*) ; un `<h1>` de plus dans `/design-system` (exempté) ; pagination en allemand non capturée (ci-dessus).

## Change Log

- 2026-12-08 — Fiche rédigée (Opus 5.5) d'après le code de `eb70a2364`, `drafted`, et son prompt de validation P1. Aucun code, aucune écriture sur GitHub.
- 2026-12-08 — Validation P1 (Opus, tête `756f28179`) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 5 LOW ; tendance P1 : 0/0/3/5. Fiche reprise sur la tête de la 98-2 (`5f7f2af90`). Remédiation, relue au code : **V1-1 (M)** la règle 8 de D1 masque la plage « 1-N sur N » à une page, elle ne la supprime pas : `Pagination` montre la plage au-delà d'une page (clé commune `common-pagination-range`, modèle `audit-log-range`), Q1 retirée (déjà tranchée), C-2, C-3, AC3, AC4, AC7, manuel et notes de version suivent ; garder « 3 factures » et masquer les boutons à une page est un choix de l'orchestration, déclaré ; **V1-2 (M)** vrai : `invoices/+page.svelte` (`confirmDelete` puis `load()`) laisse une page vide sans repli, contrairement aux Factures fournisseurs (`:190-195`) ; même repli, un test, AC5 et AC9 ajustés, une ligne aux notes de version, navigation masquée seulement si `offset === 0 && total <= limit` ; **V1-3 (M)** pas de `flex-wrap`, bloc titre en `min-w-0`, `gap-4`, recette à 1280 px en français et en allemand sur Comptes analytiques ; **V1-4** `link-class.test.ts:331` (`toEqual`) perd une ligne, T3 et Fichiers touchés ; **V1-5** recoupements refaits (#1983 et 77-13, 96-6 à 96-8 et Epic 95, due-dates vient de la 94-3) ; **V1-6** garde AC8 par `svelte/compiler`, composants exemptés, comptage par fichier ; **V1-7** `/design-system` : exception écrite, sans option de niveau ; **V1-8** neuf fichiers à pagination dont deux pilotes. Passe ciblée P2 (Sonnet, car la remédiation change plusieurs règles) à lancer : `98-3-validation-prompt-p2-ciblee.md`.
- 2026-12-08 — Passe ciblée P2 (Sonnet, tête `0b9527fa7`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW ; validation terminée. LOW corrigés en un lot : **« 57 autres fichiers à `<h1>` »** (61 fichiers moins les trois pilotes, `/design-system` compris : 57 hors `/design-system` ; recompté par `grep -rl "<h1" frontend/src`) ; **recoupements** recontrôlés par `git diff --name-only origin/main...<branche>` (Epic 95, 96-6, 96-7, 96-8, `epic/96`, `epic/94`, #1983) : `messages.ftl` des quatre langues, `i18n-keys.test.ts`, `factures-fournisseurs-et-paiements.tex`, `facturation.tex` ; **plage masquée quand `total` vaut 0** (échec de chargement avec `offset > 0`), C-3, AC4, T2, un test. Statut `ready-for-dev`.
- 2026-12-08 — Développement (Opus 5.5) : T1 à T9 faits (T8 sans `comptabilite-analytique.tex`, #1983 non fusionnée), tests rouges `6922a4cb8`, code `4ef13b01e`, test de frontière après la mutation 2b vue verte. Statut `review`. Prompt de la revue P1 complète (Opus) : `98-3-review-prompt-p1.md`. Gate complet et E2E complet à lancer par l'orchestrateur.
- 2026-12-08 — Revue P1 complète (Opus, tête `66ab4ed98`) : 0/0/0/5. Lot des LOW : **L1** repli des Factures seulement si la dernière page est inférieure à l'offset (test rouge `invoices-list-page.test.ts`, total 21, page vide à l'offset 20) ; **L2** en-tête de `Pagination`, C-3/AC4 : cas du composant, non atteint sur les pages ; erreur de chargement montrée comme liste vide, à ouvrir en issue par l'orchestrateur ; **L3** manuel : point après « boutons », R463 « grisé et inactif » ; **L4** `role="status"` sur la plage, focus pour #1525 ; **L5** deux écarts à tracer par l'orchestrateur. Fusion de `main` (#1983 entrée) ; `comptabilite-analytique.tex` : R052 et R053 (mesure, structure, glossaire sans écart, `textes_coherents` 44 verts). Passe ciblée P2 (Sonnet) : `98-3-review-prompt-p2-ciblee.md`.
- 2026-12-08 — **Revue P2 ciblée** (Sonnet, commits après `66ab4ed98`) : 0/0/0/2. R053 disait « sans compte analytique » alors que les comptes archivés masqués donnent la même liste vide : corrigé ; « éteints » aligné sur R463 au chapitre des fournisseurs ; course des Factures fournisseurs déclarée en angle mort. Boucle terminée ; gate complet et E2E complet à suivre.
- 2026-12-09 — **Terminée.** Gate complet sur le serveur d'exécution à la tête `97012ef1f` (run 20261209-015405) : 7479 tests Rust passés, 0 échec ; 7197 tests Vitest, `check`, `lint-i18n-ownership` et `build` verts ; E2E complet : 657 passés, 22 ignorés, 7 échecs, ceux de la KF-029. Le commit qui suit ne touche que cette fiche et le suivi.
