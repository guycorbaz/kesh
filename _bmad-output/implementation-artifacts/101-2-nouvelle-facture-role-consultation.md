# Story 101.2 : le bouton « Nouvelle facture » n'est plus offert au rôle Consultation (#1986)

Status: drafted

*Epic 101 (corrections de la v0.27.0), story 101-2 ; issue [#1986](https://github.com/guycorbaz/kesh/issues/1986) (bug, **P2**), milestone **v0.27.0** (provisoire). **Sans migration, sans changement du contrat de l'API** (le serveur refuse déjà : la story ne touche que l'interface). Fiche rédigée le 2026-12-14 (Opus 5.5) sur `story/101-2-nouvelle-facture-role-consultation`, partie de `epic/101-corrections-0270` à `b3a771596` (Epic 99 fusionné) ; code lu à cette tête. Validation : à lancer (boucle de la règle *Review Iteration*).*

## Story

En tant que personne au rôle **Consultation**,
je veux que l'écran des factures ne m'offre pas un geste que Kesh me refusera,
afin de ne pas remplir tout un formulaire de facture pour essuyer un refus à l'enregistrement.

## L'état des lieux, au code (lu à `b3a771596`)

1. **Le bouton** : `frontend/src/routes/(app)/invoices/+page.svelte:345-351` : `<PageHeader>` dont l'emplacement `actions` porte `<Button onclick={() => goto('/invoices/new')} data-testid="invoice-create-button">` **sans condition de rôle**. Le fichier ne connaît que `isAdmin` (l. 79, réservé à *Supprimer*, l. 553) ; il n'a pas de `canWrite`.
2. **La page `invoices/new`** : `invoices/new/+page.svelte` (11 lignes : titre, `<InvoiceForm />`) ; **pas de `+page.ts`**, donc ouverte à tout rôle authentifié. Le serveur refuse : `POST /api/v1/invoices` est monté sous `comptable_routes` (`crates/kesh-api/src/lib.rs:784`), le `GET` est ouvert à tous (l. 1364).
3. **Le motif de la maison**, deux formes, toutes deux au même critère `role === 'Admin' || role === 'Comptable'` (relevé au grep de `canWrite`, `role` et `Consultation` dans `frontend/src`) :
   - **garde de route** `+page.ts` : `audit-log/+page.ts`, `accounts/groups/+page.ts`, `settings/projects/+page.ts`, `bank-import/manual/+page.ts` : `if (browser && role !== 'Admin' && role !== 'Comptable') throw redirect(302, <écran parent>)` ; test de patron `audit-log/audit-log-page.test.ts` et `accounts/groups/groups-page.test.ts` ;
   - **bouton masqué** par un dérivé `canWrite` : `supplier-invoices/+page.svelte:188, 286` (le bouton *Enregistrer une facture* est derrière `{#if canWrite}`), `journal-entries/+page.svelte:77`, `bank-import/+page.svelte:16`, `accounts/+page.svelte:580`, `journal-entries/[id]/+page.svelte:365` ;
   - **avis de rôle dans la page** (au lieu d'une redirection) : `invoices/[id]/edit` (`invoice-edit-forbidden`), `supplier-invoices/new` et `supplier-invoices/[id]/edit`.
4. **L'équivalent fournisseur est déjà juste pour le bouton** ; sa page `supplier-invoices/new` porte son avis de rôle. Il n'y a donc **rien à reprendre côté factures fournisseurs**.
5. **Le test de la liste** (`invoices/invoices-list-page.test.ts:23`) monte `authState` en **constante** `Admin` : un test au rôle Consultation exige un mock modifiable (patron : `audit-log-page.test.ts`).
6. **Le harnais E2E a un compte Consultation** : `createUser(page, 'Consultation')` (`frontend/tests/e2e/helpers/api-fixtures.ts:37`, mot de passe `USER_PASSWORD`), déjà employé par `invoice-edit-guard.spec.ts:66`, `audit-log.spec.ts:137`, `accounts-groups.spec.ts:186`, `payment-batches.spec.ts:693`. Aucun nouveau compte à créer.

## Décision de conception

1. **Le bouton** : un dérivé `canWrite` dans `invoices/+page.svelte` (`role === 'Admin' || role === 'Comptable'`, le critère de `supplier-invoices/+page.svelte:188`, copié mot pour mot), et `{#if canWrite}` autour du `<Button>` dans l'emplacement `actions`, comme la liste des factures fournisseurs (l. 286). Pas de bouton grisé : un bouton absent, la règle du dépôt pour Consultation (C-15-8-14).
2. **La page `new`** : un `invoices/new/+page.ts` qui reprend la garde de `accounts/groups/+page.ts` (même forme, même `ssr = false`) et redirige vers **`/invoices`**, l'écran d'où l'on vient, qui masque le geste sans rien refuser. C'est la lecture de l'issue : « `invoices/new` renvoyée comme les autres pages réservées ». *(Variante écartée : l'avis de rôle dans la page, forme de `invoices/[id]/edit` ; voir Q1.)*
3. **Le serveur ne change pas.** Le 403 reste le filet ; le masquage d'interface ne protège rien (le doc-comment de la garde le dit, comme `audit-log/+page.ts`).
4. **Aucune clé de texte neuve** : pas d'avis, pas de message. Le catalogue i18n et `sitesTotal` de `i18n-keys.test.ts` ne bougent pas (à confirmer au `grep`, T5).

## Recoupement avec la 101-3 (même fichier)

La **101-3** (#1987, état d'erreur de la liste) modifie `invoices/+page.svelte`, **en parallèle, sur une autre branche**. Zones attendues : la 101-2 touche **l'emplacement `actions` du `PageHeader` (l. 345-351)**, **un dérivé** à côté de `isAdmin` (l. 79) et, si Q2 est retenue, **le `{#if inv.status === 'draft'}` de la rangée (l. 542-546)** ; la 101-3 touche `load()`, le `catch` et le rendu d'état de la liste. **Diff minimal exigé** : aucune réorganisation, aucun reformatage, aucune extraction. Le second arrivé résout dans sa branche, en gardant les deux intentions ; `invoices-list-page.test.ts` est aussi commun (le mock d'`authState` devient modifiable ici : la 101-3 le reprend tel quel).

## Critères d'acceptation

1. **AC1** : au rôle **Consultation**, la liste des factures ne montre pas *Nouvelle facture* (`invoice-create-button` absent du DOM) ; au **Comptable** et à l'**Administrateur**, il y est, avec son « + », à droite du titre (R466 inchangée).
2. **AC2** : au rôle **Consultation**, l'adresse `/invoices/new` redirige vers `/invoices` sans afficher le formulaire ; au Comptable et à l'Administrateur, le formulaire s'ouvre comme avant (les parcours de `invoices.spec.ts` et `onboarding.spec.ts` qui font `page.goto('/invoices/new')` restent verts : preuve que la garde ne redirige pas à tort un rechargement direct).
3. **AC3** *(sous réserve de Q2)* : au rôle Consultation, l'icône *Modifier* d'un brouillon n'est pas offerte dans la rangée ; *Voir* l'est.
4. **AC4** : le serveur est inchangé ; `POST /api/v1/invoices` reste refusé en 403 au rôle Consultation (déjà couvert ; la story n'y touche pas).
5. **AC5** : aucun texte neuf dans les quatre locales ; les tests de titre de `new` (`new-page-i18n.test.ts`) restent verts.
6. **AC6** : la règle est écrite au manuel utilisateur (T4).

## Tâches

- [ ] **T0 — Relire** les lignes citées à la tête de la branche (les numéros qui ont bougé se corrigent au Dev Agent Record) ; `git diff epic/101-corrections-0270...origin/story/101-3-factures-erreur-de-chargement -- 'frontend/src/routes/(app)/invoices/+page.svelte'` si la branche de la 101-3 est poussée : dire si les zones se recoupent.
- [ ] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #1986`)
  - [ ] `invoices/invoices-list-page.test.ts` : le mock d'`authState` devient modifiable (objet exporté par le mock, rôle posé par test) ; **tests** : Admin et Comptable voient `invoice-create-button` (sonde positive) ; Consultation ne le voit pas (mutation attrapée : l'ancien code, sans condition, rend le bouton) ; (AC3) Consultation : pas d'icône *Modifier* sur un brouillon, *Voir* présent.
  - [ ] `invoices/new/new-page-guard.test.ts` (neuf ; pas de `+page.test.ts`, préfixe `+` réservé), patron `accounts/groups/groups-page.test.ts` : `load()` lève une redirection **302 vers `/invoices`** pour Consultation et pour un rôle absent, ne lève rien pour Admin et Comptable ; `browser` simulé à `true` (la garde est inerte côté serveur).
  - [ ] `frontend/tests/e2e/invoice-create-role.spec.ts` (neuf, patron `invoice-edit-guard.spec.ts`) : avec `createUser(page, 'Consultation')` et `createUser(page, 'Comptable')`, `seedTestState('with-company')` : (a) Comptable : `/invoices` montre `invoice-create-button`, le clic ouvre le formulaire (`form` présent) ; (b) Consultation : `/invoices` ne le montre pas (`toHaveCount(0)`, après que la liste a rendu, sonde positive : la table ou le message de liste vide est visible), et `page.goto('/invoices/new')` aboutit à `/invoices` (`toHaveURL`), sans `form`. Captures (T3).
- [ ] **T2 — Le code** (`frontend/src/routes/(app)/invoices/`)
  - [ ] `+page.svelte` : dérivé `canWrite` (doc-comment d'une ligne : #1986, `POST /invoices` est Comptable+) ; `{#if canWrite}` autour du bouton ; (Q2) idem autour de l'icône *Modifier*. **Aucune autre ligne.**
  - [ ] `new/+page.ts` (neuf) : `ssr = false`, `load()` garde Comptable+, redirection 302 vers `/invoices`, doc-comment (« le masquage ne protège rien : le 403 de la route fait foi »).
- [ ] **T3 — Recette visuelle** : captures, thème clair, base de démonstration, hors dépôt (`kesh-gate-logs/e101/101-2/`), jointes au Dev Agent Record et au prompt de la revue : (1) liste des factures en Consultation (sans bouton) ; (2) la même en Comptable (avec bouton) ; (3) `/invoices/new` en Consultation, après redirection (la liste) ; (4) *(Q2)* rangée d'un brouillon en Consultation (sans crayon). Prises par `page.screenshot` dans le spec E2E.
- [ ] **T4 — Manuel** (marqueurs **R1290 à R1292**, à revérifier libres par `git grep` sur `refs/remotes/origin` et `refs/heads` à T0 : au 2026-12-14, le plus haut relevé est R1285) : `docs/manual/fr/chapitres/utilisateur/facturation.tex`, `\subsection{Créer une facture}`, liste *keshregles* (après R466, l. 65) :
  - **R1290** seuls le *Comptable* et l'*Administrateur* créent une facture ; le rôle *Consultation* lit la liste et les fiches, mais ne voit pas le bouton *Nouvelle facture* ;
  - **R1291** une personne au rôle *Consultation* qui ouvre l'adresse de création est renvoyée à la liste des factures ;
  - **R1292** *(Q2)* le rôle *Consultation* n'a pas non plus l'icône *Modifier* d'un brouillon ;
  - et la ligne « qui peut quoi » ajoutée à l'étape « Ouvrez *Factures*, puis cliquez sur *Nouvelle facture* » (l. 79) : « (Comptable et Administrateur) ». PDF **non commités** (règle des branches d'epic).
  - Les PDF du manuel : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` aplati **avant** de greper, pour la passe de validation ; vérifier que le manuel ne contredit pas (`grep -n "Consultation" facturation.tex` ne dit rien d'autre sur la création).
- [ ] **T5 — Propagation** (grep du symptôme, après le patch) : `grep -rn "invoice-create-button\|invoices/new" frontend/src frontend/tests docs/manual/fr` : chaque site traité ou dit au Dev Agent Record ; `grep -rn "i18nMsg('invoice-new" frontend/src` : aucun texte neuf ; `sitesTotal` recompté depuis la source seulement s'il a bougé.
- [ ] **T6 — Gates** : ciblé entre deux passes (`npm run check`, `npx vitest run` sur les trois fichiers touchés, `npm run lint-i18n-ownership`) ; **complet au push** (frontend entier : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build`) ; **E2E complet au dernier commit de code** (aucun Rust ne change : pas de `cargo`) ; montage `docs/testing.md` § *Prérequis Playwright local* ; échecs attendus jugés fichier par fichier.

## Les autres écrans : même défaut, relevé au code (sans issue ouverte)

Méthode : `grep` de `canWrite`, `role`, `Consultation`, `isAdmin` sur `frontend/src/routes`, puis lecture du bouton de création de chaque liste et du rôle de sa route `POST` dans `crates/kesh-api/src/lib.rs`.

**Dans le domaine des factures et de leurs écrans voisins (traité ici ou déjà juste)** :

| Écran | Constat |
|---|---|
| `invoices` (liste) | **bouton à masquer : cette story** ; icône *Modifier* d'un brouillon : même défaut (Q2) |
| `invoices/new` | **page à garder : cette story** |
| `invoices/[id]/edit` | déjà juste (avis de rôle, `canWrite`, 64-1) |
| `invoices/[id]` (fiche) | déjà juste (`canWrite` l. 113, `isAdmin` l. 121) |
| `supplier-invoices` (liste), `new`, `[id]/edit`, `[id]` | déjà justes (`canWrite`) |
| `journal-entries` (liste, fiche) | déjà justes (`canWrite`) |
| `payment-batches` | avis de rôle déjà en place (`payment-batches.spec.ts:667`) |
| `accounts` | déjà juste (l. 580) |

**Autres écrans au même défaut : à ouvrir en issues par le Project Lead** (une issue par écran, rien n'est ouvert par cette fiche) :

1. **`contacts/+page.svelte:962`** : bouton *Nouveau contact* (`data-testid="contact-new"`) sans condition de rôle ; `POST /api/v1/contacts` est Comptable+ (`lib.rs:749`). Les actions de rangée (modifier, archiver) sont à relire à l'ouverture de l'issue.
2. **`products/+page.svelte:592`** : bouton *Nouveau produit* sans condition de rôle ; `POST /api/v1/products` est Comptable+ (`lib.rs:769`).
3. **`reconciliation/rules/+page.svelte:78-84`** : bouton *Nouvelle règle* (`rules-create-button`) sans condition ; `POST /reconciliation/rules` est Comptable+ (`lib.rs:1222`).
4. **`bank-import/profiles/+page.svelte:13-20`** : lien *Nouveau profil* (`bank-import-profile-new-link`) et page `profiles/new` sans condition ; `POST /bank-profiles` est Comptable+ (`lib.rs:1118`).

Le **panneau du recoupement** reste celui des voisines #1883, #1884, #1886, #1887 (entrées de menu et pages ouvertes à tort), **hors story**. *Angle mort assumé* : les actions de rangée d'autres listes (clôture, suppression) n'ont pas toutes été relues une à une ; la liste ci-dessus ne porte que ce qui s'est vu à la création.

## Version, migration, contrat de l'API

Aucune migration. Contrat de l'API inchangé (AC4). Release `b` par la migration de la 101-9a, non par cette story.

## Modules (règle de splitting)

Un seul : le frontend, route `invoices` (liste, `new`) ; le manuel (`facturation.tex`) en plus. Bien sous la borne de cinq. Aucun module Rust, aucun `kesh-i18n`.

## Charte d'interface

Règle exercée : un geste qu'on n'a pas le droit de faire ne s'offre pas (bouton absent, non grisé, C-15-8-14 ; BO7 ne s'applique pas : il n'y a pas de bouton à expliquer). La page `new` redirige vers l'écran parent, comme `accounts/groups`. Aucune couleur, aucun texte neuf.

## Dev Notes

- **Ne pas inventer un nouveau critère de rôle** : `role === 'Admin' || role === 'Comptable'`, comme dans les neuf sites cités ; aucun helper partagé n'existe dans `frontend/src/lib` (le grep ne le montre pas) : **n'en pas créer ici** (diff minimal, la 101-3 touche le même fichier) ; l'extraction, si elle se justifie, est une affaire de nettoyage.
- `invoices/new` n'a pas de `+page.ts` : le créer, c'est la seule nouveauté de structure.
- Le rechargement direct de `/invoices/new` en Admin doit rester ouvert : la garde lit `authState.currentUser?.role` comme `audit-log/+page.ts`, dont l'E2E (`audit-log.spec.ts`) prouve qu'un rechargement d'un Admin n'est pas renvoyé. Les `page.goto('/invoices/new')` de `invoices.spec.ts` sont la preuve en cas de doute.
- Le `PageHeader` sans bouton : l'emplacement `actions` vide ne laisse pas de trou (à vérifier à la capture 1).
- Le story file n'affirme que ce qui a tourné.

## Questions au Project Lead

- **Q1 — `invoices/new` : redirection ou avis de rôle ?** *Recommandation retenue dans la fiche* : **redirection vers `/invoices`** (lecture de l'issue, patron des gardes `+page.ts`). L'avis de rôle dans la page est la forme de `invoices/[id]/edit` et de `supplier-invoices/new`, voisines de domaine : une page qui dit « Votre rôle ne permet pas de créer une facture » et renvoie à la liste. Elle demande 4 clés de texte (quatre locales) et un test de plus. Le domaine des factures porterait alors deux formes pour une même règle ; à trancher.
- **Q2 — l'icône *Modifier* d'un brouillon**, offerte à la Consultation, mène à l'avis de rôle de la page d'édition (même défaut que le bouton, même écran, une ligne de plus). *Recommandation* : **l'inclure** (même fichier, même défaut, sans texte neuf). Sans réponse, la fiche l'inclut ; la retirer ôte AC3, R1292 et un test.

## Notes de version

*Corrigé* : au rôle *Consultation*, la liste des factures n'offre plus le bouton *Nouvelle facture* (ni l'icône *Modifier* d'un brouillon), et l'adresse de création de facture renvoie à la liste. Le serveur refusait déjà la création : la personne remplissait tout le formulaire pour essuyer un refus à l'enregistrement. Aucun effet sur les comptes.

## Dev Agent Record

### Agent Model Used

*(à remplir au développement)*

### Debug Log References

### Completion Notes List

### Gates exécutés

### File List

Prévu : `frontend/src/routes/(app)/invoices/+page.svelte`, `frontend/src/routes/(app)/invoices/new/+page.ts` (neuf), `frontend/src/routes/(app)/invoices/invoices-list-page.test.ts`, `frontend/src/routes/(app)/invoices/new/new-page-guard.test.ts` (neuf), `frontend/tests/e2e/invoice-create-role.spec.ts` (neuf), `docs/manual/fr/chapitres/utilisateur/facturation.tex`.

## Change Log

- 2026-12-14 — **Fiche créée** (Opus 5.5) ; recoupement avec la 101-3 déclaré ; autres écrans listés pour des issues (contacts, produits, règles de réconciliation, profils bancaires) ; Q1 et Q2 ouvertes ; boucle de validation à lancer : première passe complète, Sonnet.
