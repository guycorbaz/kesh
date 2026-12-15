# Story 101.2 : un rôle ne voit pas ce qu'il ne peut pas faire — les factures clients (#1986)

Status: drafted (en validation : boucle neuve ouverte le 2026-12-15 ; passes B2-P1 et B2-P2 faites et remédiées, passe B2-P3 à relancer)

*Epic 101 (corrections de la v0.27.0), story 101-2 ; issue [#1986](https://github.com/guycorbaz/kesh/issues/1986) (bug, **P2**), milestone **v0.27.0** (provisoire). **Sans migration, sans changement du contrat de l'API** (le serveur refuse déjà : la story ne touche que l'interface). Fiche rédigée le 2026-12-14 (Opus 5.5), **réancrée et remédiée le 2026-12-15** sur `story/101-2-nouvelle-facture-role-consultation`, après la fusion de `epic/101-corrections-0270` à `6e1fc5ec5` (main + Epics 99 et 100) ; **tout le code cité est lu à cette tête**. Le périmètre a changé le 2026-12-15 (décisions de Guy, ci-dessous) : l'issue #1986 ne parle que du bouton *Nouvelle facture* ; son titre et sa description sont à élargir par le Project Lead (« les gestes de facture client que le rôle Consultation ne peut pas faire »).*

## Décisions de Guy du 2026-12-15 (elles font foi)

1. **Règle générale : un rôle ne voit pas ce qu'il ne peut pas faire** : boutons, entrées de menu, liens cachés. Le serveur refuse de toute façon ; cacher ne protège rien, cela évite de proposer un geste voué à l'échec. (La charte le dit déjà en BO7 et NA4 ; la décision la rend applicable écran par écran, et fixe le cas de l'adresse tapée.)
2. **Accès direct à une adresse interdite** (`/invoices/new` tapée ou en favori par le rôle Consultation) : **renvoi simple vers la liste des factures, sans message** (pas d'avis de rôle). Cela **clôt Q1** de la fiche d'origine.
3. **La 101-2 couvre les factures clients** : le bouton *Nouvelle facture* de la liste ; sur la page d'une facture (`invoices/[id]/+page.svelte`, dérivé `canManage`), *Valider*, *Modifier*, *Enregistrer un règlement* et toute autre mutation que le rôle ne peut pas faire (inventaire clos ci-dessous) ; les adresses de création et de modification interdites renvoient à la liste. Cela **clôt Q2** : l'icône *Modifier* d'un brouillon est cachée au rôle Consultation.
4. **Hors périmètre, chacun en issue séparée** (ouvertes par le Project Lead) : *Régler* de l'échéancier, boutons de création des contacts, articles, règles de réconciliation, profils d'import bancaire, et tout autre écran que l'inventaire a trouvé (§ *Hors périmètre*).
5. **La règle générale s'écrit à la charte d'interface seulement** (T4, avec la mention qu'elle s'applique écran par écran, une issue par écran) ; **le manuel utilisateur ne dit que ce que la story fait : les factures clients** (T5). Une promesse générale au manuel serait fausse tant que les écrans du hors-périmètre ne sont pas corrigés.
6. **Tests attendus** : unitaires (vitest) par bouton caché ou visible selon le rôle, et par redirection ; E2E Playwright pour le parcours Consultation.

## Story

En tant que personne au rôle **Consultation**,
je veux que les écrans des factures clients ne m'offrent aucun geste que Kesh me refusera,
afin de ne pas remplir tout un formulaire ou chercher un règlement pour essuyer un refus à l'enregistrement.

## L'état des lieux, au code fusionné (tête `6e1fc5ec5`)

Source du rôle partout : `authState.currentUser?.role`, critère unique **`role === 'Admin' || role === 'Comptable'`** (c'est celui des routes serveur sous `comptable_routes`, dont le `route_layer(require_comptable_role)` ferme à `crates/kesh-api/src/lib.rs:1278`). Les noms de dérivé varient (`canWrite`, `canManage`) ; il n'y a pas de critère de nom, seulement de condition.

### La liste (`frontend/src/routes/(app)/invoices/+page.svelte`, 660 lignes)

| Geste | Site | Gardé ? | Serveur |
|---|---|---|---|
| *Nouvelle facture* (`invoice-create-button`) | `:364`, dans `actions` du `PageHeader` (`:361-368`) | **non : à cacher** | `POST /invoices` `lib.rs:784` (Comptable+) |
| icône *Modifier* d'un brouillon | `:568-573`, dans `{#if inv.status === 'draft'}` (`:567`) | **non : à cacher** | `PUT /invoices/{id}` `lib.rs:786` (Comptable+) |
| *Supprimer* d'un brouillon | `:578`, `{#if isAdmin}` (`isAdmin` `:84`) | oui | `DELETE /invoices/{id}` `lib.rs:383` (`admin_routes`) |
| icône *Voir* | `:560-566` | lecture | `GET /invoices/{id}` `lib.rs:1379` |

La liste est paginée (#1374, composant `Pagination` après le tableau) : la story ne la touche pas.

### La fiche (`frontend/src/routes/(app)/invoices/[id]/+page.svelte`, 2339 lignes)

Dérivés : `canManage` (`:112-114`, Admin ou Comptable), `isAdmin` (`:121`). **Le classement « déjà juste » de la fiche d'origine était faux** (`canWrite` n'existe pas ici ; `canManage` ne garde que certains boutons). Inventaire **clos** des gestes de mutation de la page, un par un :

| Geste | Site | Gardé ? | Serveur |
|---|---|---|---|
| *Valider* (brouillon, `invoice-validate-button`) | `:1254` | **non : à cacher** | `POST /invoices/{id}/validate` `lib.rs:888` (Comptable+) |
| *Modifier* (brouillon, `goto(.../edit)`) | `:1258` | **non : à cacher** | `PUT /invoices/{id}` `lib.rs:786` |
| *Supprimer* (brouillon) | `:1266`, `{#if isAdmin}` | oui | `lib.rs:383` (Admin) |
| *Enregistrer un règlement* (`settle-open`) | `:1282-1290`, dans `{#if !invoice.paidAt}` (`:1281`) | **non : à cacher** (le commentaire de `:1290` ne couvre que *Solder le reste*) | `POST /invoices/{id}/settlements` `lib.rs:917` (Comptable+) |
| *Solder le reste* (`write-off-open`) | `:1291`, `canManage && hasAmountDue` | oui | `lib.rs:926` |
| *Refiger le document* | `:1221`, `isAdmin` | oui | `lib.rs:588` (Admin) |
| *Envoyer / Renvoyer par e-mail* | `:1305`, `{#if canManage}` | oui | `lib.rs:974` |
| *Créer un avoir* | `:1361`, `canManage` | oui | `POST /credit-notes` `lib.rs:791` |
| *Changer le compte analytique* | `:1236`, `canManage` | oui | `lib.rs:933` |
| *Suspendre / Reprendre les rappels* | `:1376`, `canManage && !paidAt` | oui | `lib.rs:943,947` |
| *Dévalider* | `:1409`, `canManage` | oui | `lib.rs:894` |
| liste des règlements : *Annuler*, *Annuler le rapprochement* | composant `InvoiceSettlements` (`{canManage}` passé à `:1820`, lu à `lib/features/invoices/InvoiceSettlements.svelte:89,108`) | oui | `lib.rs:921` |
| historique des rappels : *Annuler un rappel* | `ReminderHistory`, `canCancel={isAdmin}` (`:1843`) | oui | `lib.rs:396` (Admin) |
| *Imprimer / Télécharger PDF*, *Voir l'écriture comptable*, *Voir les avoirs*, *Retour* | `:1203-1228`, `:1344-1351`, `:1426`, `:1247-1251` | lectures | `GET` ouverts (`lib.rs:1393`) |

**À cacher à la fiche : trois gestes** (*Valider*, *Modifier*, *Enregistrer un règlement*). Les autres sont déjà justes.

### Les pages de saisie

- `invoices/new/+page.svelte` (11 lignes) : **pas de `+page.ts`**, ouverte à tout rôle authentifié.
- `invoices/[id]/edit/+page.svelte` : porte aujourd'hui un **avis de rôle** (`{#if !canWrite}`, `:48-58`, clé `invoice-edit-forbidden`, lien `invoice-edit-back`), le dérivé `canWrite` (`:18-20`) et une sortie anticipée dans `onMount` (`:22-26`) ; pas de `+page.ts`. Les décisions 2 et 3 le remplacent par la redirection.
- Aucun autre lien vers `/invoices/new` ou `/invoices/{id}/edit` dans `frontend/src` que les trois sites ci-dessus (grep du 2026-12-15 : `invoices/+page.svelte:364,569`, `invoices/[id]/+page.svelte:1258`) ; `lib/components/ui/page-header/page-header.svelte:18` est un **exemple en commentaire** de la doc du composant : ce n'est pas un site, **ne pas y toucher**.

### Le patron de garde existant

`frontend/src/routes/(app)/accounts/groups/+page.ts` : `export const ssr = false;` puis `load()` qui lève `redirect(302, '/accounts')` si `browser && role !== 'Admin' && role !== 'Comptable'`. Même forme pour `audit-log`, `settings/projects`, `bank-import/manual`. Modèle de test de `load()` : `audit-log/audit-log-page.test.ts` (`:115-132`, rôle posé sur l'`authState` réel, sans mock de l'état).

## Décision de conception

1. **Un dérivé `canWrite`** dans `invoices/+page.svelte` (`role === 'Admin' || role === 'Comptable'`), `{#if canWrite}` autour du bouton *Nouvelle facture* et autour de l'icône *Modifier* d'un brouillon (`IconLink`, `:568-573`, **sans `data-testid`** : les tests la désignent par `a[href$="/edit"]` ou par l'`aria-label` « Modifier la facture … » ; ajouter un `data-testid` dans la même ligne reste permis). **Le `{#if inv.status === 'draft'}` de la ligne n'est pas touché** : la garde va sur l'icône seule, car le bloc enveloppe aussi *Supprimer*, qui a sa propre condition (`isAdmin`).
2. **La fiche réutilise `canManage`** (aucun dérivé neuf) : `{#if canManage}` autour de *Valider* et de *Modifier* (pour le Consultation, la rangée d'un brouillon est alors vide : le conteneur `flex gap-2` ne laisse pas de trou, à vérifier à la capture 3), et autour de *Enregistrer un règlement* (`:1282-1290`) **sans** retirer à *Solder le reste* sa propre condition.
3. **Les deux adresses de saisie** : un `+page.ts` neuf pour `invoices/new` et pour `invoices/[id]/edit`, chacun avec la garde du patron, **redirection 302 vers `/invoices`, sans message**. Pour `[id]/edit`, la redirection va à **la liste** et non à la fiche (décision 2 : « la liste des factures »).
4. **L'avis de rôle de `[id]/edit` disparaît** (il ne s'afficherait plus jamais : la garde de route passe d'abord) : le bloc `{#if !canWrite}` (`:48-58`), le dérivé et la sortie anticipée d'`onMount` (`:18-26`) se retirent ; la clé **`invoice-edit-forbidden`** se retire des **quatre locales** (`crates/kesh-i18n/locales/{fr,de,en,it}-CH/messages.ftl`, lignes 704, 710, 710 et 710 à la tête fusionnée) ; `invoice-edit-back` reste (l'avis « validée ou annulée » l'emploie). Le doc-comment de la garde dit que **le masquage ne protège rien** : le 403 de la route fait foi.
5. **Le serveur ne change pas.** Aucune route Rust, aucune migration.
6. **Pas de bouton grisé** : un bouton absent (BO7 de la charte).
7. **Aucune clé de texte neuve** ; une clé retirée (décision 4) ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` se **recompte depuis la source** après le retrait : deux sites `i18nMsg` en moins dans le bloc retiré de `[id]/edit/+page.svelte` (`invoice-edit-forbidden` et le premier `invoice-edit-back`), soit 4423 → 4421 à la tête d'aujourd'hui ; **recompté par la garde après fusion** (la 101-3 porte la valeur à 4427 sur sa branche).

## Recoupements (l'une ou l'autre d'abord ; la seconde résout)

- **101-3** (#1987, état d'erreur de la liste ; fiche rédigée, branche `story/101-3-factures-erreur-de-chargement`) touche `invoices/+page.svelte` (déclaration d'état, `load()`, rendu), ni l'en-tête ni les filtres ; **101-4** (#1990, dialogues de facture, recoupe la PR #1997) touche `invoices/[id]/+page.svelte`. **Aucun ordre imposé** : la première des deux fiches développée entre, la seconde résout dans sa branche en gardant les deux intentions (comme la 101-3). Les marqueurs R1703 et R1704 de la 101-3 n'entrent pas en collision avec R1711. **Conflit de texte certain avec la 101-4** : elle réécrit la ligne `onclick={() => (validateOpen = true)}` du bouton *Valider* (`invoices/[id]/+page.svelte:~1254`), que la 101-2 enveloppe de `{#if canManage}` ; les hunks sont adjacents, la seconde arrivée résout en gardant les deux intentions. **Diff minimal exigé** dans les deux fichiers : aucune réorganisation, aucun reformatage, aucune extraction. Zones touchées ici : `actions` du `PageHeader` et l'icône *Modifier* de la liste ; les trois boutons de la fiche (`:1252-1290`).
- `invoices-list-page.test.ts` est commun avec la 101-3 : le mock d'`authState` devient modifiable ici.

## Critères d'acceptation

1. **AC1** : au rôle **Consultation**, la liste ne montre ni *Nouvelle facture* (`invoice-create-button` absent) ni l'icône *Modifier* d'un brouillon ; l'icône *Voir* y est. Au **Comptable** et à l'**Administrateur**, le bouton (avec son « + », à droite du titre, R466) et l'icône y sont.
2. **AC2** : au rôle **Consultation**, la fiche d'une facture ne montre pas *Valider*, *Modifier* (brouillon) ni *Enregistrer un règlement* (validée non soldée) ; elle montre toujours le PDF, *Voir l'écriture comptable* et la liste des règlements en lecture. Au Comptable et à l'Administrateur, les trois boutons y sont.
3. **AC3** : au rôle **Consultation**, `/invoices/new` et `/invoices/{id}/edit` redirigent vers `/invoices`, **sans aucun message** ni formulaire ; au Comptable et à l'Administrateur, elles s'ouvrent comme avant (les `page.goto('/invoices/new')` et `/invoices/{id}/edit` de `invoices.spec.ts`, `invoice-comment-lines.spec.ts`, `invoice-contact-tardif.spec.ts`, `invoice-create-unknown-outcome.spec.ts` restent verts : preuve qu'un rechargement direct d'un Comptable ou d'un Admin n'est pas renvoyé).
4. **AC4** : le serveur est inchangé ; `POST /api/v1/invoices` reste refusé en 403 au rôle Consultation (couverture générique, non propre à cette route : `crates/kesh-api/tests/rbac_e2e.rs:281`, `consultation_blocked_on_comptable_route`, sur une route de test sous `require_comptable_role` ; aucun test ne vise `POST /invoices` seul, et la story n'en ajoute pas : le serveur ne change pas).
5. **AC5** : aucun texte neuf ; la clé `invoice-edit-forbidden` est retirée des quatre locales et plus aucun site ne la nomme (`grep -rnE "(^|[^-])invoice-edit-forbidden" frontend crates` : vide ; la clé `supplier-invoice-edit-forbidden` de la facture fournisseur, hors périmètre, reste) ; les tests de clés i18n et `new-page-i18n.test.ts` restent verts.
6. **AC6** : la règle générale est écrite à la charte d'interface (T4) ; le manuel utilisateur (T5) dit ce que la story fait, les factures clients.

## Tâches

- [ ] **T0 — Relire et libérer les marqueurs.** Relire les lignes citées à la tête de la branche (celles qui ont bougé se corrigent au Dev Agent Record). **Marqueurs `% R<n>`** : au 2026-12-15, le plus haut relevé sur toutes les refs est **R1702** (`for r in $(git for-each-ref --format='%(refname)' refs/heads refs/remotes); do git grep -hoE "% R[0-9]+" $r -- docs; done | sed 's/% R//' | sort -un | tail`) ; le numéro **R1711** est retenu (R1710, R1712, R1713 et R1714 rendus) et **se revérifie libre à T0** par la même commande (aucun résultat pour `R1711`), avec une sonde positive écrite au Dev Agent Record (la commande rend bien `1702`). Si un numéro est pris, en prendre un au-dessus du plus haut et le dire.
- [ ] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #1986`). **Chaque test nomme sa mutation.**
  - [ ] `invoices/invoices-list-page.test.ts` : le mock d'`authState` devient **modifiable** (objet exporté, rôle posé par test ; patron `invoice-pdf-page.test.ts:48-51`). Tests : Admin et Comptable voient `invoice-create-button` **et** l'icône *Modifier* (sondes positives) ; Consultation ne voit ni l'un ni l'autre et voit *Voir*. Sélecteur de l'icône *Modifier* : `a[href$="/edit"]` ou l'`aria-label` (l'icône n'a pas de `data-testid`).
  - [ ] `invoices/[id]/invoice-role-page.test.ts` (neuf, patron `invoice-pdf-page.test.ts`) : brouillon et validée non soldée, par rôle : Admin et Comptable voient `invoice-validate-button` et *Modifier* (brouillon), `settle-open` (validée) ; Consultation ne les voit pas. **Sonde positive que la page a rendu** : `invoice-detail-date` (`[id]/+page.svelte:1560`) pour le **brouillon** (un brouillon n'a pas de bouton PDF : `canDownloadPdf` ne vaut que pour `validated`, ou `cancelled` avec un document figé), et le bouton PDF (`invoice-download-pdf`) pour la **validée**.
  - [ ] `invoices/new/new-page-guard.test.ts` et `invoices/[id]/edit/edit-page-guard.test.ts` (neufs ; pas de `+page.test.ts`, préfixe `+` réservé ; modèle `audit-log-page.test.ts:115-132`, `vi.mock('$app/environment', () => ({ browser: true }))`) : `load()` lève une redirection **302 vers `/invoices`** pour Consultation et pour un rôle absent, ne lève rien pour Admin et Comptable.
  - [ ] `invoices/[id]/edit/invoice-edit-page.test.ts` (`:82`, `:97`) : le test AC5-bis de l'avis `invoice-edit-forbidden` (`:93-105`, ouverture à `:93`) est **retiré** : la page n'a plus d'avis ; son en-tête (`:3-4`, « un rôle sans droit d'écriture (AC5-bis) ») est **réécrit** ; l'import `waitFor` (`:11`, seul emploi à `:100`, dans le test retiré) devient inutilisé : **à retirer s'il l'est** ; les tests Admin et Comptable restent, **et l'assertion `queryByTestId('invoice-edit-forbidden')` de `:82`** (dans le test Admin/Comptable qui reste) **se retire aussi** (sans quoi le grep vide d'AC5 échoue).
  - [ ] `invoices/[id]/invoice-write-off-page.test.ts` (`:167-171`, test « masqué pour un rôle en lecture seule ») : il pose `role: "Consultation"` puis sonde `findByTestId("settle-open")` comme **sonde positive** ; `settle-open` étant caché au Consultation (AC2), `findByTestId` expirerait et le test rougirait. **La sonde devient `invoice-detail-date`** (facture validée non soldée, même rendu) ; l'assertion sur `write-off-open` ne change pas.
  - [ ] `frontend/src/lib/shared/navigation/link-class.test.ts` (`:313`) : le compte de liens `LINK_UNDERLINE_CLASS` de `'routes/(app)/invoices/[id]/edit/+page.svelte'` passe de **2 à 1** (l'avis de rôle `:52-58` porte le lien retiré ; reste celui de `:71-77`) ; commentaire citant la 101-2.
  - [ ] `frontend/tests/e2e/invoice-edit-guard.spec.ts` (`:90-100`) : l'étape Consultation passe de « l'avis de rôle visible » à « `page.goto('/invoices/{id}/edit')` aboutit à `/invoices` (`toHaveURL`), sans `form`, sans texte d'avis » ; les assertions `invoice-edit-forbidden` (`:77`, `:95`) et l'assertion `invoice-edit-back` du Consultation (`:96-99`) disparaissent ; le titre du test (`:63`, « … ; Consultation : avis de rôle ») est **réécrit** (« … ; Consultation : renvoi à la liste ») et le commentaire de `:91` aussi.
  - [ ] `frontend/tests/e2e/invoice-role-consultation.spec.ts` (neuf, patron `invoice-edit-guard.spec.ts:24` : **`seedTestState('with-company')` en `beforeAll`, puis `createUser(page, 'Consultation')` et `createUser(page, 'Comptable')`** — l'inverse effacerait les comptes) : (a) Comptable : `/invoices` montre le bouton, le clic ouvre le formulaire ; sa fiche de brouillon montre *Valider* et *Modifier* ; (b) Consultation : `/invoices` ne montre pas le bouton (`toHaveCount(0)`, **après que la liste a rendu**, sonde positive : une ligne ou le message de liste vide est visible) ; sa fiche de brouillon ne montre ni *Valider* ni *Modifier* mais `invoice-detail-date` (sonde positive : pas de PDF sur un brouillon), et celle d'une validée non soldée ne montre pas *Enregistrer un règlement* mais le PDF ; `goto('/invoices/new')` aboutit à `/invoices` sans `form` ; (c) captures (T3).
  - [ ] **Mutations à attraper** (à écrire au Dev Agent Record, chacune jouée et vue rouge) : **M1** retirer le `{#if canWrite}` du bouton → test Consultation de la liste rouge ; **M2** réduire le critère à `role === 'Admin'` → test Comptable rouge (liste et fiche) ; **M3** retirer le `{#if canWrite}` de l'icône *Modifier* → rouge ; **M4** masquer l'icône à tous → sonde positive Comptable rouge ; **M5** retirer `{#if canManage}` de *Valider*, de *Modifier* ou de *Enregistrer un règlement* (un à la fois) → le test Consultation de la fiche rouge ; **M6** retirer `new/+page.ts` ou `[id]/edit/+page.ts` → test `load()` et E2E rouges ; **M7** redirection vers une autre cible que `/invoices` → test d'URL rouge (**la mutation « garde sans `browser &&` » est écartée** : le modèle de test fixe `browser: true` (`audit-log-page.test.ts:10`), la retirer ne change rien, et `ssr = false` du layout rend la branche invisible en E2E ; ajouter un cas `browser: false` demanderait `vi.resetModules` et `vi.doMock`, plus lourd que le gain : le `browser &&` est la convention du patron, non une règle de la story) ; **M8** `canManage` de la fiche posé sur toute la rangée (au lieu des seuls boutons) → test PDF Consultation rouge. **AC5 (aucun texte neuf)** n'a pas de test propre : il se contrôle par le grep de T6 et `i18n-keys.test.ts`.
- [ ] **T2 — Le code** (`frontend/src/routes/(app)/invoices/`, **aucune autre ligne**)
  - [ ] `+page.svelte` : dérivé `canWrite` (doc-comment d'une ligne : #1986, `POST` et `PUT /invoices` sont Comptable+) ; `{#if canWrite}` autour du bouton et autour de l'icône *Modifier*.
  - [ ] `[id]/+page.svelte` : `{#if canManage}` autour de *Valider*, de *Modifier* et de *Enregistrer un règlement* ; commentaire de `:1290` mis à jour (« réservé au Comptable » vaut pour les deux boutons).
  - [ ] `new/+page.ts` et `[id]/edit/+page.ts` (neufs) : `ssr = false`, `load()` garde Comptable+, `redirect(302, '/invoices')`, doc-comment (« le masquage ne protège rien : le 403 de la route fait foi »).
  - [ ] `[id]/edit/+page.svelte` : retrait de l'avis, du dérivé et de la sortie anticipée (décision de conception 4) ; l'import `authState` (`:9`) devient inutilisé et se retire (`LINK_UNDERLINE_CLASS` et `i18nMsg` restent employés) ; clé retirée des quatre `messages.ftl`.
- [ ] **T3 — Recette visuelle** : captures, thème clair, base de démonstration, hors dépôt (`kesh-gate-logs/e101/101-2/`), jointes au Dev Agent Record et au prompt de la revue : (1) liste en Consultation (sans bouton, sans crayon) ; (2) la même en Comptable ; (3) fiche d'un brouillon en Consultation (sans *Valider* ni *Modifier*, pas de trou dans la rangée ; sonde : `invoice-detail-date`, pas de PDF sur un brouillon) ; (4) fiche d'une facture validée non soldée en Consultation (sans *Enregistrer un règlement*, PDF présent) ; (5) idem en Comptable ; (6) `/invoices/new` et `/invoices/{id}/edit` en Consultation, après redirection (la liste, sans message). Prises par `page.screenshot` dans le spec E2E.
- [ ] **T4 — Charte d'interface** (`_bmad-output/planning-artifacts/charte-interface.md`, décision de Guy du 2026-12-15). **BO7** devient : « Un bouton qu'un **rôle ne peut pas utiliser ne lui est pas montré** ; un bouton désactivé pour une autre raison dit pourquoi (bulle d'aide). **L'adresse d'une page de saisie qu'un rôle ne peut pas utiliser le renvoie à la liste de l'objet, sans message.** » **NA4** reçoit la même phrase finale pour la garde de page. La § *15* de la charte s'intitule « Décisions de Guy du 2026-12-10 » (`charte-interface.md:238`) : son intitulé s'élargit en « Décisions de Guy des 2026-12-10 et 2026-12-15 », ou le bloc suivant porte un sous-titre « Décision du 2026-12-15 ». Le bloc reçu : « **Décision du 2026-12-15** — Un rôle ne voit pas ce qu'il ne peut pas faire : boutons, entrées de menu et liens cachés ; le serveur refuse de toute façon (cacher ne protège rien, cela évite de proposer un geste voué à l'échec). L'accès direct à une adresse interdite renvoie à la liste, sans message. **Deux cas seulement** : un bouton interdit est caché ; une page de saisie interdite renvoie à sa liste, sans message. L'avis des écrans en lecture seule (TE10, `charte-interface.md:50` : une valeur affichée sans pouvoir la changer, avec la phrase qui dit qui le peut) reste tel quel. **La règle s'applique écran par écran** : la 101-2 couvre les factures clients, les autres écrans sont suivis par une issue chacun (hors-périmètre de la fiche 101-2). »
- [ ] **T5 — Manuel utilisateur** (`docs/manual/fr/chapitres/utilisateur/facturation.tex` seul ; **une seule phrase neuve**, marqueur **R1711** ; R1710, R1712, R1713 et R1714 rendus ; R1711 se revérifie libre à T0 ; PDF **non commités** : règle des branches d'epic). Décision de Guy du 2026-12-15 : éviter les répétitions au manuel. **`premiers-pas.tex` n'est pas touché** : la règle générale n'y entre pas tant que les écrans du hors-périmètre ne sont pas corrigés (un manuel qui promet ce que le code ne fait pas est un défaut ; contre-exemples au code : `comptabilite-analytique.tex:30`, `reconciliation-bancaire.tex:106`, `contacts/+page.svelte:962`).
  - **La phrase**, mot pour mot, **sans « depuis la version »**, dans la liste *keshregles* de la liste des factures, sur son propre `\item`, **après R474** (`:58`) : « Le rôle \emph{Consultation} ne voit ni \emph{Nouvelle facture}, ni \emph{Modifier}, ni \emph{Valider}, ni \emph{Enregistrer un règlement}~; s'il ouvre l'adresse d'une page de saisie de facture, Kesh le renvoie à la liste des factures. » `% R1711`
  - **Recoupements relus (grep de tout `docs/manual/fr`), pour ne rien répéter** : R060 (`:287`, « Seuls le Comptable et l'Administrateur valident ») et R265 (`:823`, « enregistrent un règlement »), R227 (`:684`), R291 (`:883`), R305 (`:913`), R361 (`:1049`) disent *qui peut* : ils restent vrais et ne sont pas touchés ; R474 (`:58`, suppression) et R392 (`:1202`) idem. La phrase neuve dit *ce que le Consultation voit*, une seule fois : ni R1712 (renvoi, couvert par la phrase), ni R1714 (e-mail, solde, compte analytique, rappels : déjà dits ou hors de cette story), ni la règle générale n'entrent au manuel.
  - **Deux phrases existantes deviennent fausses sans réserve de rôle et se retouchent au plus court** : **R473** (`:57`) : « sur un brouillon, l'icône \emph{Modifier} le formulaire » devient « sur un brouillon, l'icône \emph{Modifier} ouvre le formulaire (le Comptable et l'Administrateur seulement) » ; **R466** (`:65`) : « Le bouton \emph{Nouvelle facture} … » devient « Pour le Comptable et l'Administrateur, le bouton \emph{Nouvelle facture} … ». L'étape « cliquez sur \emph{Nouvelle facture} » (`:86`) ne change pas : la phrase R1711 la borne.
  - **Contrôle** : `pdftotext <pdf> - | tr '\n' ' ' | tr -s ' '` **aplati avant de greper** `Consultation`, `Modifier`, `Régler` : le manuel ne doit rien promettre au rôle Consultation sur ces gestes.
- [ ] **T6 — Propagation** (grep du symptôme, après le patch ; chaque site traité ou dit au Dev Agent Record) : `grep -rn "invoice-create-button\|invoices/new\|/edit" frontend/src frontend/tests docs/manual/fr` ; `grep -rnE "(^|[^-])invoice-edit-forbidden" frontend crates` : vide (la ligne `supplier-invoice-edit-forbidden` reste : hors périmètre) ; `grep -rn "invoice-validate-button\|settle-open" frontend/src/routes` : aucun bouton de facture client de plus sans garde ; `sitesTotal` recompté.
- [ ] **T7 — Gates** : ciblé entre deux passes (`npm run check`, `npx vitest run` sur les fichiers touchés, `npm run lint-i18n-ownership`) ; **complet au push** (frontend entier : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; **et le gate Rust complet**, car quatre `messages.ftl` changent : `kesh-i18n` et ses gardes de parité) ; **E2E complet au dernier commit de code** ; montage `docs/testing.md` § *Prérequis Playwright local* ; échecs attendus jugés fichier par fichier.

## Hors périmètre : chacun en issue séparée (à ouvrir par le Project Lead)

Relevé au code fusionné (`6e1fc5ec5`) ; le serveur refuse chaque geste au Consultation, l'écran l'offre. Une issue par écran.

| N° | Écran | Site (fichier:ligne) | Serveur |
|---|---|---|---|
| 1 | Échéancier, *Régler* d'une facture | `frontend/src/routes/(app)/invoices/due-dates/+page.svelte:662-671` (`due-dates-settle-{id}`) | `POST /invoices/{id}/settlements` `lib.rs:917` |
| 2 | Contacts, *Nouveau contact* | `frontend/src/routes/(app)/contacts/+page.svelte:962` (`contact-new`) ; actions de rangée à relire | `POST /contacts` `lib.rs:749` |
| 3 | Articles, *Nouveau produit* | `frontend/src/routes/(app)/products/+page.svelte:592` ; actions de rangée à relire | `POST /products` `lib.rs:769` |
| 4 | Règles de réconciliation, *Nouvelle règle* | `frontend/src/routes/(app)/reconciliation/rules/+page.svelte:78-84` (`rules-create-button`) | `POST /reconciliation/rules` `lib.rs:1222` |
| 5 | Profils d'import bancaire, *Nouveau profil* et page `profiles/new` | `frontend/src/routes/(app)/bank-import/profiles/+page.svelte:15-21` (`bank-import-profile-new-link`) | `POST /bank-profiles` `lib.rs:1118` |
| 6 | Comptes bancaires, *Nouveau compte bancaire* | `frontend/src/routes/(app)/bank-accounts/+page.svelte:1606` (`create-bank-account-button`) | `POST /bank-accounts` `lib.rs:1195` |
| 7 | Rapprochement, *Accepter* et *Rejeter* | `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte:748-766` (`reconciliation-accept-btn`, `-reject-btn`) | `POST /reconciliation/accept` et `/reject` `lib.rs:1129,1133` |
| 8 | Pages de saisie : l'**avis de rôle** devient la redirection de la décision 2 (cohérence de forme) | `supplier-invoices/new/+page.svelte:239`, `supplier-invoices/[id]/edit/+page.svelte:215`, `invoices/reminders/+page.svelte:326` (`reminders-forbidden`), sous `frontend/src/routes/(app)/` | — |
| 9 | Import bancaire manuel : la garde renvoie à `/` au lieu de la liste de l'objet | `frontend/src/routes/(app)/bank-import/manual/+page.ts:16` | — (route sous `require_comptable_role`) |
| 10 | Import de factures fournisseurs : idem | `frontend/src/routes/(app)/supplier-invoices/import/+page.ts:15` | — |

*Taux de TVA* : non listé, car `settings/vat-rates/+page.ts:9-12` renvoie déjà à `/` tout rôle autre qu'Admin (le Comptable et le Consultation ne voient jamais *Nouveau taux*) ; le renvoi à `/` des gardes de `settings/*` et de l'administration relève de #1884 et de l'epic du menu (angle mort assumé : ce ne sont pas des pages de saisie d'un objet listé).

*Angle mort assumé* : les actions de rangée des listes 2, 3 et 6, les écrans des paramètres (`settings/*`) et les entrées de menu (#1883 à #1887, voisines) n'ont pas été relus un à un ; l'issue de chaque écran porte son propre inventaire clos.

## Version, migration, contrat de l'API

Aucune migration. Contrat de l'API inchangé (AC4). Release `b` par la migration de la 101-9a, non par cette story.

## Modules (règle de splitting)

Trois modules de production : le frontend (`routes/(app)/invoices`), les catalogues `kesh-i18n` (retrait d'une clé dans quatre fichiers, sans code Rust) et le manuel (`facturation.tex`) ; la charte est un document de planification. Sous la borne de cinq. Le périmètre a grandi (liste, fiche, deux gardes) ; aucune clé neuve, aucune route Rust.

## Charte d'interface

Règles exercées : **BO7** (un bouton qu'un rôle ne peut pas utiliser ne lui est pas montré) et **NA4** (une carte, un onglet ou un bouton non plus ; la garde de page). La décision du 2026-12-15 les complète (T4). Aucune couleur, aucun texte neuf.

## Dev Notes

- **Ne pas inventer un nouveau critère de rôle** : `role === 'Admin' || role === 'Comptable'` ; **ne pas créer de helper partagé** ici (diff minimal : les 101-3 et 101-4 touchent les mêmes fichiers) ; `navigation/droits.ts` que la charte prévoit (NA4) n'existe pas encore, l'extraction est l'affaire de l'epic du menu. **Écart assumé avec NA4** : cette story ajoute deux `+page.ts` identiques et un troisième critère Comptable+ (`canWrite` de la liste) au lieu de la table unique ; les gardes de route (ces deux-là et celles qui existent) se regrouperont dans cette table des droits (`navigation/droits.ts`, « tranche 2 du menu », `charte-interface.md:222`) par une **issue future**, sans l'élargir ici.
- La fiche ne cache pas la rangée entière : le PDF, *Voir l'écriture comptable* et la liste des règlements restent lisibles au Consultation (M8).
- Le rechargement direct de `/invoices/new` en Admin ou Comptable reste ouvert : la garde lit `authState.currentUser?.role` ; `authState.hydrate()` s'exécute avant tout `load()` (`hooks.client.ts`) et `(app)/+layout.ts` renvoie à `/login` un non-connecté : au rendu de `(app)` le rôle est connu. Un changement de rôle en cours de session se règle par le 403.
- `ssr = false` dans le `+page.ts` est redondant (`(app)/+layout.ts:7`) mais conforme au patron ; deux `load` concurrents existent (layout et page) : pour un non-connecté, celui du layout renvoie à `/login` et celui de la page à `/invoices` ; SvelteKit les traite dans l'ordre, le layout d'abord, donc `/login` l'emporte (résultat juste).
- Le story file n'affirme que ce qui a tourné.

## Notes de version

*Corrigé* : au rôle *Consultation*, les écrans des factures n'offrent plus un geste que Kesh refuse : le bouton *Nouvelle facture*, l'icône *Modifier* d'un brouillon, et, sur la fiche, *Valider*, *Modifier* et *Enregistrer un règlement*. L'adresse de création ou de modification d'une facture, tapée à la main, renvoie à la liste des factures, sans message. Le serveur refusait déjà ces gestes. Aucun effet sur les comptes.

## Dev Agent Record

### Agent Model Used

*(à remplir au développement)*

### Debug Log References

### Completion Notes List

### Gates exécutés

### File List

Prévu : `frontend/src/routes/(app)/invoices/+page.svelte`, `frontend/src/routes/(app)/invoices/[id]/+page.svelte`, `frontend/src/routes/(app)/invoices/new/+page.ts` (neuf), `frontend/src/routes/(app)/invoices/[id]/edit/+page.ts` (neuf), `frontend/src/routes/(app)/invoices/[id]/edit/+page.svelte`, `crates/kesh-i18n/locales/{fr,de,en,it}-CH/messages.ftl`, `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`) ; tests : `invoices/invoices-list-page.test.ts`, `invoices/[id]/invoice-role-page.test.ts` (neuf), `invoices/new/new-page-guard.test.ts` (neuf), `invoices/[id]/edit/edit-page-guard.test.ts` (neuf), `invoices/[id]/edit/invoice-edit-page.test.ts`, `frontend/tests/e2e/invoice-role-consultation.spec.ts` (neuf), `frontend/tests/e2e/invoice-edit-guard.spec.ts` ; `_bmad-output/planning-artifacts/charte-interface.md` ; `docs/manual/fr/chapitres/utilisateur/facturation.tex` (`premiers-pas.tex` n'est pas touché), `frontend/src/lib/shared/navigation/link-class.test.ts` (`:313`, 2 à 1), `frontend/src/routes/(app)/invoices/[id]/invoice-write-off-page.test.ts` (`:167-171`, sonde `invoice-detail-date`).

## Change Log

- 2026-12-14 — **Fiche créée** (Opus 5.5) ; recoupement avec la 101-3 déclaré ; autres écrans listés pour des issues ; Q1 et Q2 ouvertes ; boucle de validation à lancer.
- 2026-12-15 — **Réancrage** : `epic/101-corrections-0270` (`6e1fc5ec5`) fusionnée dans la branche (conflit de `sprint-status.yaml`, les deux côtés gardés, `20a405cf8`) ; la fiche avait été écrite sur une base sans la charte d'interface (#2081), la pagination (#1374) ni l'Epic 100 : **tous les numéros de ligne, chemins et marqueurs relus au code fusionné** (le bouton passe de `:345-351` à `:361-368`, l'icône *Modifier* est à `:568-573`, `isAdmin` à `:84`).
- 2026-12-15 — **Remédiation de la passe P1** (Sonnet ; 1 HIGH, 2 MEDIUM, 2 LOW ; chaque prémisse relue au code avant traitement) :
  - **HIGH-1** (classement « déjà juste » de `invoices/[id]` faux ; Valider, Modifier, Enregistrer un règlement visibles au Consultation) : **confirmé** au code (`[id]/+page.svelte:1254,1258,1281-1290`, serveur `lib.rs:786,888,917`) ; la table est réécrite en inventaire clos de la fiche (`canManage`, non `canWrite`), le périmètre est étendu à la fiche (décision de Guy 3) ; `due-dates` (*Régler*) passe en **hors périmètre**, ligne 1.
  - **MEDIUM-1** (R1290-R1292 déjà pris) : **confirmé** (`R1292` à `premier-demarrage.tex`, `R1291` à `facturation.tex`, marqueurs jusqu'à `R1702` sur toutes les refs) ; la phrase « le plus haut est R1285 » est retirée ; **R1710 à R1714** retenus, à revérifier libres à T0 avec sonde positive (T0, T5).
  - **MEDIUM-2** (mutations incomplètes) : **confirmé** ; huit mutations M1 à M8 listées en T1 ; AC5 dit sans test propre, contrôlé par grep (T6) et `i18n-keys.test.ts`.
  - **LOW-1** (noms de dérivé, `page-header.svelte:18`) : critère nommé `Admin || Comptable` partout, sans critère de nom ; l'exemple du `PageHeader` est dit « pas un site » (§ *Les pages de saisie*) ; modèle de test de la garde : `audit-log-page.test.ts:115-132` (et non `groups-page.test.ts`).
  - **LOW-2** (ordre contradictoire avec la 101-3) : un seul ordre, **la 101-2 d'abord** ; la 101-4 (`invoices/[id]/+page.svelte`) est ajoutée au recoupement.
  - **Greps du symptôme** sur toute la fiche : `canWrite` (ne subsiste que pour la liste, où il est créé, et pour l'ancien état de `[id]/edit`), `R1285`, `R1290`, `R1291`, `R1292` (retirés), `Q1`/`Q2` (clos par les décisions 2 et 3, plus de question ouverte), « avis de rôle » (remplacé par la redirection), « neuf sites » (retiré : décompte non contrôlé).
  - **Recomptages** : un site `i18nMsg('invoice-edit-forbidden', …)` en moins ; `sitesTotal` à recompter depuis la source au développement ; trois boutons de la fiche à cacher ; un bouton et une icône à la liste ; neuf écrans en hors périmètre (table recomptée).
- 2026-12-15 — **Décisions de Guy du 2026-12-15 intégrées** : (1) un rôle ne voit pas ce qu'il ne peut pas faire ; (2) adresse interdite : renvoi à la liste, sans message ; (3) périmètre = factures clients (liste, fiche, adresses de saisie) ; (4) neuf écrans hors périmètre listés pour des issues ; (5) règle écrite à la charte (BO7, NA4, § 15) et au manuel utilisateur ; (6) tests vitest et Playwright. **Ces décisions changent le périmètre : elles ouvrent une boucle de validation neuve** (déclarée ici, à son ouverture ; le décompte des passes repart à zéro). Première passe de la boucle neuve : complète, Opus (la passe précédente était Sonnet), jamais ciblée ni Haiku. Statut inchangé : en validation, pas `ready-for-dev`.
- 2026-12-15 — **Passe B2-P1 (Opus) : 0/1/5/11** (rapport `kesh-gate-logs/e101/101-2-validation-B2-P1.md` ; chaque prémisse relue au code avant traitement, toutes confirmées) :
  - **H1** (phrase générale R1710 fausse : `comptabilite-analytique.tex:30`, `reconciliation-bancaire.tex:106`, boutons de création sans garde) : **confirmé** ; `premiers-pas.tex` n'est plus touché, R1710 rendu ; la règle générale ne va qu'à la charte (T4), avec la mention « écran par écran, une issue chacun » ; R1711 et R1712 bornent le manuel aux factures clients.
  - **M1** (`link-class.test.ts:313` passe de 2 à 1) : **confirmé** ; ajouté à T1 et à la File List.
  - **M2** (`invoice-write-off-page.test.ts:167-171` sonde `settle-open` en Consultation) : **confirmé** ; sonde changée en `invoice-detail-date` (T1, File List).
  - **M3** (pas de PDF sur un brouillon) : **confirmé** (`canDownloadPdf`) ; sonde du brouillon = `invoice-detail-date` (`:1560`) en T1, E2E (b) et capture 3 ; PDF gardé pour la validée.
  - **M4** (M7a ne peut pas rougir, `browser: true` fixé) : **mutation retirée** (le cas `browser: false` demande `vi.resetModules`/`vi.doMock`, plus lourd que le gain) ; M7 se borne à la cible de redirection.
  - **M5** (gardes vers `/` de `bank-import/manual/+page.ts:16` et `supplier-invoices/import/+page.ts:15`) : **confirmé** ; deux lignes au hors-périmètre (9 et 10), angle mort dit pour les autres gardes vers `/`.
  - **L1** : ligne 8 (TVA) retirée, `vat-rates/+page.ts:9-12` renvoie déjà ; note ajoutée. **L2** : retrait de l'assertion `invoice-edit-page.test.ts:82` en T1. **L3** : R1713 retiré (R474, R392) ; R1714 reformulée sans R368 ni R398 et complétée (solder le reste, annuler un règlement, compte analytique). **L4** : R1711 et R1712 placés après R474. **L5** : citations corrigées (`:1344-1351`, `:1247-1251`, `:48-51`). **L6** : phrase des deux `load` réécrite (le layout l'emporte). **L7** : recoupement « l'une ou l'autre d'abord ; la seconde résout », comme la 101-3. **L8** : AC4 cite `rbac_e2e.rs:281` et dit la couverture générique. **L9** : intitulé de la § 15 élargi (T4). **L10** : écart avec NA4 nommé, gardes de route à regrouper par une issue future (Dev Notes). **L11** : sélecteur de l'icône *Modifier* nommé (T1, T2).
  - **Greps du symptôme** : `R1710`, `R1713`, `R171[0-4]`, `premiers-pas`, `neuf écrans`, `Valider`/`PDF` sur brouillon, `avant ou après`, `invoice-edit-forbidden` relus sur toute la fiche. **Recomptages** : hors-périmètre = 10 lignes (9 d'avant, moins la ligne 8 TVA = 8, plus 2 neuves, renumérotées 1 à 10) ; marqueurs retenus : R1711, R1712, R1714 (trois). Statut inchangé.
- 2026-12-15 — **Passe B2-P2 (Sonnet) : 0/0/3/6 ; premier recyclage, variante simple retenue par Guy** (rapport `kesh-gate-logs/e101/101-2-validation-B2-P2.md` ; chaque prémisse relue au code avant traitement, toutes confirmées) :
  - **Variante simple (décision de Guy du 2026-12-15)** : au manuel, **une seule phrase** (R1711) remplace R1711, R1712 et R1714 ; à la charte, **deux cas seulement** (bouton interdit caché, page de saisie interdite renvoyée à sa liste sans message), l'avis de TE10 (lecture seule) restant tel quel ; le manuel évite les répétitions.
  - **M1** (grep d'AC5 et de T6 jamais vide : `supplier-invoice-edit-forbidden`, `supplier-invoices/[id]/edit/+page.svelte:215`) : **confirmé** ; motif `(^|[^-])invoice-edit-forbidden`, la ligne fournisseur dite restante. **M2** (R1714 et moitié de R1711 répètent R227, R291, R305, R361, R060, R265) : **confirmé** ; R1712 et R1714 supprimées, R1711 réduite à la visibilité du Consultation, recoupements relus nommés en T5. **M3** (bloc de charte contredit TE10, `charte-interface.md:50`) : **confirmé** ; bloc borné aux deux cas, avis de TE10 conservé (T4).
  - **L1** : `sitesTotal` 4423 → 4421 (deux sites : `invoice-edit-forbidden` et le premier `invoice-edit-back`), « recompté par la garde après fusion » (la 101-3 le porte à 4427) ; **L2** : AC5-bis à `:93-105`, en-tête `:3-4` à réécrire, import `waitFor` à retirer s'il est inutilisé ; **L3** : titre et assertion `invoice-edit-back` de l'E2E nommés, import `authState` (`[id]/edit/+page.svelte:9`) à retirer ; **L4** : R473 réécrite en phrase entière, R466 qualifiée (T5) ; **L5** : conflit certain avec la 101-4 sur le `onclick` de *Valider* nommé (Recoupements) ; **L6** : ligne de statut à jour.
  - **Greps du symptôme** : `R1712`, `R1714`, `R171[0-4]`, `invoice-edit-forbidden`, `4423`, `avis de rôle`, `passe P1` relus sur toute la fiche. **Recomptages** : marqueurs retenus = un (R1711) ; sites i18n retirés = deux ; phrases existantes retouchées = deux (R473, R466). Statut inchangé.
