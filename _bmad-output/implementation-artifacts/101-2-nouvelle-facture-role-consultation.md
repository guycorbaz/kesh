# Story 101.2 : un rôle ne voit pas ce qu'il ne peut pas faire — les factures clients (#1986)

Status: drafted (en validation : boucle neuve ouverte le 2026-12-15, passe P1 à relancer)

*Epic 101 (corrections de la v0.27.0), story 101-2 ; issue [#1986](https://github.com/guycorbaz/kesh/issues/1986) (bug, **P2**), milestone **v0.27.0** (provisoire). **Sans migration, sans changement du contrat de l'API** (le serveur refuse déjà : la story ne touche que l'interface). Fiche rédigée le 2026-12-14 (Opus 5.5), **réancrée et remédiée le 2026-12-15** sur `story/101-2-nouvelle-facture-role-consultation`, après la fusion de `epic/101-corrections-0270` à `6e1fc5ec5` (main + Epics 99 et 100) ; **tout le code cité est lu à cette tête**. Le périmètre a changé le 2026-12-15 (décisions de Guy, ci-dessous) : l'issue #1986 ne parle que du bouton *Nouvelle facture* ; son titre et sa description sont à élargir par le Project Lead (« les gestes de facture client que le rôle Consultation ne peut pas faire »).*

## Décisions de Guy du 2026-12-15 (elles font foi)

1. **Règle générale : un rôle ne voit pas ce qu'il ne peut pas faire** : boutons, entrées de menu, liens cachés. Le serveur refuse de toute façon ; cacher ne protège rien, cela évite de proposer un geste voué à l'échec. (La charte le dit déjà en BO7 et NA4 ; la décision la rend applicable écran par écran, et fixe le cas de l'adresse tapée.)
2. **Accès direct à une adresse interdite** (`/invoices/new` tapée ou en favori par le rôle Consultation) : **renvoi simple vers la liste des factures, sans message** (pas d'avis de rôle). Cela **clôt Q1** de la fiche d'origine.
3. **La 101-2 couvre les factures clients** : le bouton *Nouvelle facture* de la liste ; sur la page d'une facture (`invoices/[id]/+page.svelte`, dérivé `canManage`), *Valider*, *Modifier*, *Enregistrer un règlement* et toute autre mutation que le rôle ne peut pas faire (inventaire clos ci-dessous) ; les adresses de création et de modification interdites renvoient à la liste. Cela **clôt Q2** : l'icône *Modifier* d'un brouillon est cachée au rôle Consultation.
4. **Hors périmètre, chacun en issue séparée** (ouvertes par le Project Lead) : *Régler* de l'échéancier, boutons de création des contacts, articles, règles de réconciliation, profils d'import bancaire, et tout autre écran que l'inventaire a trouvé (§ *Hors périmètre*).
5. **La règle s'écrit à la charte d'interface et au manuel utilisateur** (T4 et T5, phrases exactes).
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
| *Imprimer / Télécharger PDF*, *Voir l'écriture comptable*, *Voir les avoirs*, *Retour* | `:1203-1228`, `:1397`, `:1426` | lectures | `GET` ouverts (`lib.rs:1393`) |

**À cacher à la fiche : trois gestes** (*Valider*, *Modifier*, *Enregistrer un règlement*). Les autres sont déjà justes.

### Les pages de saisie

- `invoices/new/+page.svelte` (11 lignes) : **pas de `+page.ts`**, ouverte à tout rôle authentifié.
- `invoices/[id]/edit/+page.svelte` : porte aujourd'hui un **avis de rôle** (`{#if !canWrite}`, `:48-58`, clé `invoice-edit-forbidden`, lien `invoice-edit-back`), le dérivé `canWrite` (`:18-20`) et une sortie anticipée dans `onMount` (`:22-26`) ; pas de `+page.ts`. Les décisions 2 et 3 le remplacent par la redirection.
- Aucun autre lien vers `/invoices/new` ou `/invoices/{id}/edit` dans `frontend/src` que les trois sites ci-dessus (grep du 2026-12-15 : `invoices/+page.svelte:364,569`, `invoices/[id]/+page.svelte:1258`) ; `lib/components/ui/page-header/page-header.svelte:18` est un **exemple en commentaire** de la doc du composant : ce n'est pas un site, **ne pas y toucher**.

### Le patron de garde existant

`frontend/src/routes/(app)/accounts/groups/+page.ts` : `export const ssr = false;` puis `load()` qui lève `redirect(302, '/accounts')` si `browser && role !== 'Admin' && role !== 'Comptable'`. Même forme pour `audit-log`, `settings/projects`, `bank-import/manual`. Modèle de test de `load()` : `audit-log/audit-log-page.test.ts` (`:115-132`, rôle posé sur l'`authState` réel, sans mock de l'état).

## Décision de conception

1. **Un dérivé `canWrite`** dans `invoices/+page.svelte` (`role === 'Admin' || role === 'Comptable'`), `{#if canWrite}` autour du bouton *Nouvelle facture* et autour de l'icône *Modifier* d'un brouillon. **Le `{#if inv.status === 'draft'}` de la ligne n'est pas touché** : la garde va sur l'icône seule, car le bloc enveloppe aussi *Supprimer*, qui a sa propre condition (`isAdmin`).
2. **La fiche réutilise `canManage`** (aucun dérivé neuf) : `{#if canManage}` autour de *Valider* et de *Modifier* (pour le Consultation, la rangée d'un brouillon est alors vide : le conteneur `flex gap-2` ne laisse pas de trou, à vérifier à la capture 3), et autour de *Enregistrer un règlement* (`:1282-1290`) **sans** retirer à *Solder le reste* sa propre condition.
3. **Les deux adresses de saisie** : un `+page.ts` neuf pour `invoices/new` et pour `invoices/[id]/edit`, chacun avec la garde du patron, **redirection 302 vers `/invoices`, sans message**. Pour `[id]/edit`, la redirection va à **la liste** et non à la fiche (décision 2 : « la liste des factures »).
4. **L'avis de rôle de `[id]/edit` disparaît** (il ne s'afficherait plus jamais : la garde de route passe d'abord) : le bloc `{#if !canWrite}` (`:48-58`), le dérivé et la sortie anticipée d'`onMount` (`:18-26`) se retirent ; la clé **`invoice-edit-forbidden`** se retire des **quatre locales** (`crates/kesh-i18n/locales/{fr,de,en,it}-CH/messages.ftl`, lignes 704, 710, 710 et 710 à la tête fusionnée) ; `invoice-edit-back` reste (l'avis « validée ou annulée » l'emploie). Le doc-comment de la garde dit que **le masquage ne protège rien** : le 403 de la route fait foi.
5. **Le serveur ne change pas.** Aucune route Rust, aucune migration.
6. **Pas de bouton grisé** : un bouton absent (BO7 de la charte).
7. **Aucune clé de texte neuve** ; une clé retirée (décision 4) ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` se **recompte depuis la source** après le retrait (un site `i18nMsg('invoice-edit-forbidden', …)` en moins).

## Recoupements (ordre unique : la 101-2 passe d'abord)

- **101-3** (#1987, état d'erreur de la liste, fiche à rédiger) touche `invoices/+page.svelte` ; **101-4** (#1990, dialogues de facture, recoupe la PR #1997) touche `invoices/[id]/+page.svelte`. La 101-2 entre en premier ; le second arrivé résout dans sa branche en gardant les deux intentions. **Diff minimal exigé** dans les deux fichiers : aucune réorganisation, aucun reformatage, aucune extraction. Zones touchées ici : `actions` du `PageHeader` et l'icône *Modifier* de la liste ; les trois boutons de la fiche (`:1252-1290`).
- `invoices-list-page.test.ts` est commun avec la 101-3 : le mock d'`authState` devient modifiable ici.

## Critères d'acceptation

1. **AC1** : au rôle **Consultation**, la liste ne montre ni *Nouvelle facture* (`invoice-create-button` absent) ni l'icône *Modifier* d'un brouillon ; l'icône *Voir* y est. Au **Comptable** et à l'**Administrateur**, le bouton (avec son « + », à droite du titre, R466) et l'icône y sont.
2. **AC2** : au rôle **Consultation**, la fiche d'une facture ne montre pas *Valider*, *Modifier* (brouillon) ni *Enregistrer un règlement* (validée non soldée) ; elle montre toujours le PDF, *Voir l'écriture comptable* et la liste des règlements en lecture. Au Comptable et à l'Administrateur, les trois boutons y sont.
3. **AC3** : au rôle **Consultation**, `/invoices/new` et `/invoices/{id}/edit` redirigent vers `/invoices`, **sans aucun message** ni formulaire ; au Comptable et à l'Administrateur, elles s'ouvrent comme avant (les `page.goto('/invoices/new')` et `/invoices/{id}/edit` de `invoices.spec.ts`, `invoice-comment-lines.spec.ts`, `invoice-contact-tardif.spec.ts`, `invoice-create-unknown-outcome.spec.ts` restent verts : preuve qu'un rechargement direct d'un Comptable ou d'un Admin n'est pas renvoyé).
4. **AC4** : le serveur est inchangé ; `POST /api/v1/invoices` reste refusé en 403 au rôle Consultation (déjà couvert).
5. **AC5** : aucun texte neuf ; la clé `invoice-edit-forbidden` est retirée des quatre locales et plus aucun site ne la nomme (`grep -rn "invoice-edit-forbidden" frontend crates` : vide) ; les tests de clés i18n et `new-page-i18n.test.ts` restent verts.
6. **AC6** : la règle est écrite à la charte d'interface (T4) et au manuel utilisateur (T5).

## Tâches

- [ ] **T0 — Relire et libérer les marqueurs.** Relire les lignes citées à la tête de la branche (celles qui ont bougé se corrigent au Dev Agent Record). **Marqueurs `% R<n>`** : au 2026-12-15, le plus haut relevé sur toutes les refs est **R1702** (`for r in $(git for-each-ref --format='%(refname)' refs/heads refs/remotes); do git grep -hoE "% R[0-9]+" $r -- docs; done | sed 's/% R//' | sort -un | tail`) ; les numéros **R1710 à R1714** sont retenus et **se revérifient libres à T0** par la même commande (aucun résultat pour `R171[0-4]`), avec une sonde positive écrite au Dev Agent Record (la commande rend bien `1702`). Si un numéro est pris, en prendre un au-dessus du plus haut et le dire.
- [ ] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #1986`). **Chaque test nomme sa mutation.**
  - [ ] `invoices/invoices-list-page.test.ts` : le mock d'`authState` devient **modifiable** (objet exporté, rôle posé par test ; patron `invoice-pdf-page.test.ts:49`). Tests : Admin et Comptable voient `invoice-create-button` **et** l'icône *Modifier* (sondes positives) ; Consultation ne voit ni l'un ni l'autre et voit *Voir*.
  - [ ] `invoices/[id]/invoice-role-page.test.ts` (neuf, patron `invoice-pdf-page.test.ts`) : brouillon et validée non soldée, par rôle : Admin et Comptable voient `invoice-validate-button`, *Modifier* et `settle-open` ; Consultation ne les voit pas, et voit le PDF (sonde positive que la page a rendu).
  - [ ] `invoices/new/new-page-guard.test.ts` et `invoices/[id]/edit/edit-page-guard.test.ts` (neufs ; pas de `+page.test.ts`, préfixe `+` réservé ; modèle `audit-log-page.test.ts:115-132`, `vi.mock('$app/environment', () => ({ browser: true }))`) : `load()` lève une redirection **302 vers `/invoices`** pour Consultation et pour un rôle absent, ne lève rien pour Admin et Comptable.
  - [ ] `invoices/[id]/edit/invoice-edit-page.test.ts` (`:82`, `:97`) : le test de l'avis `invoice-edit-forbidden` (`:97`) est **retiré** : la page n'a plus d'avis ; les tests Admin et Comptable restent.
  - [ ] `frontend/tests/e2e/invoice-edit-guard.spec.ts` (`:90-100`) : l'étape Consultation passe de « l'avis de rôle visible » à « `page.goto('/invoices/{id}/edit')` aboutit à `/invoices` (`toHaveURL`), sans `form`, sans texte d'avis » ; les assertions `invoice-edit-forbidden` (`:77`, `:95`) disparaissent.
  - [ ] `frontend/tests/e2e/invoice-role-consultation.spec.ts` (neuf, patron `invoice-edit-guard.spec.ts:24` : **`seedTestState('with-company')` en `beforeAll`, puis `createUser(page, 'Consultation')` et `createUser(page, 'Comptable')`** — l'inverse effacerait les comptes) : (a) Comptable : `/invoices` montre le bouton, le clic ouvre le formulaire ; sa fiche de brouillon montre *Valider* et *Modifier* ; (b) Consultation : `/invoices` ne montre pas le bouton (`toHaveCount(0)`, **après que la liste a rendu**, sonde positive : une ligne ou le message de liste vide est visible) ; sa fiche de brouillon et celle d'une validée non soldée ne montrent ni *Valider*, *Modifier* ni *Enregistrer un règlement*, mais le PDF ; `goto('/invoices/new')` aboutit à `/invoices` sans `form` ; (c) captures (T3).
  - [ ] **Mutations à attraper** (à écrire au Dev Agent Record, chacune jouée et vue rouge) : **M1** retirer le `{#if canWrite}` du bouton → test Consultation de la liste rouge ; **M2** réduire le critère à `role === 'Admin'` → test Comptable rouge (liste et fiche) ; **M3** retirer le `{#if canWrite}` de l'icône *Modifier* → rouge ; **M4** masquer l'icône à tous → sonde positive Comptable rouge ; **M5** retirer `{#if canManage}` de *Valider*, de *Modifier* ou de *Enregistrer un règlement* (un à la fois) → le test Consultation de la fiche rouge ; **M6** retirer `new/+page.ts` ou `[id]/edit/+page.ts` → test `load()` et E2E rouges ; **M7** garde sans `browser &&` ou redirection vers une autre cible que `/invoices` → test d'URL rouge ; **M8** `canManage` de la fiche posé sur toute la rangée (au lieu des seuls boutons) → test PDF Consultation rouge. **AC5 (aucun texte neuf)** n'a pas de test propre : il se contrôle par le grep de T6 et `i18n-keys.test.ts`.
- [ ] **T2 — Le code** (`frontend/src/routes/(app)/invoices/`, **aucune autre ligne**)
  - [ ] `+page.svelte` : dérivé `canWrite` (doc-comment d'une ligne : #1986, `POST` et `PUT /invoices` sont Comptable+) ; `{#if canWrite}` autour du bouton et autour de l'icône *Modifier*.
  - [ ] `[id]/+page.svelte` : `{#if canManage}` autour de *Valider*, de *Modifier* et de *Enregistrer un règlement* ; commentaire de `:1290` mis à jour (« réservé au Comptable » vaut pour les deux boutons).
  - [ ] `new/+page.ts` et `[id]/edit/+page.ts` (neufs) : `ssr = false`, `load()` garde Comptable+, `redirect(302, '/invoices')`, doc-comment (« le masquage ne protège rien : le 403 de la route fait foi »).
  - [ ] `[id]/edit/+page.svelte` : retrait de l'avis, du dérivé et de la sortie anticipée (décision de conception 4) ; clé retirée des quatre `messages.ftl`.
- [ ] **T3 — Recette visuelle** : captures, thème clair, base de démonstration, hors dépôt (`kesh-gate-logs/e101/101-2/`), jointes au Dev Agent Record et au prompt de la revue : (1) liste en Consultation (sans bouton, sans crayon) ; (2) la même en Comptable ; (3) fiche d'un brouillon en Consultation (sans *Valider* ni *Modifier*, pas de trou dans la rangée) ; (4) fiche d'une facture validée non soldée en Consultation (sans *Enregistrer un règlement*, PDF présent) ; (5) idem en Comptable ; (6) `/invoices/new` et `/invoices/{id}/edit` en Consultation, après redirection (la liste, sans message). Prises par `page.screenshot` dans le spec E2E.
- [ ] **T4 — Charte d'interface** (`_bmad-output/planning-artifacts/charte-interface.md`, décision de Guy du 2026-12-15). **BO7** devient : « Un bouton qu'un **rôle ne peut pas utiliser ne lui est pas montré** ; un bouton désactivé pour une autre raison dit pourquoi (bulle d'aide). **L'adresse d'une page de saisie qu'un rôle ne peut pas utiliser le renvoie à la liste de l'objet, sans message.** » **NA4** reçoit la même phrase finale pour la garde de page. La § *15. Décisions de Guy* reçoit un bloc : « **Décision du 2026-12-15** — Un rôle ne voit pas ce qu'il ne peut pas faire : boutons, entrées de menu et liens cachés ; le serveur refuse de toute façon (cacher ne protège rien, cela évite de proposer un geste voué à l'échec). L'accès direct à une adresse interdite renvoie à la liste, sans message ; l'avis de rôle dans la page ne s'emploie plus. »
- [ ] **T5 — Manuel utilisateur** (`docs/manual/fr/chapitres/utilisateur/`, marqueurs **R1710 à R1714**, libres à T0 ; PDF **non commités** : règle des branches d'epic). Phrases à écrire, mot pour mot, **sans « depuis la version »** :
  - `premiers-pas.tex`, **liste des règles de l'écran, après l'item du menu utilisateur (`:111`)** : « Kesh ne montre pas un bouton, une entrée de menu ou un lien que votre rôle ne vous permet pas d'utiliser. Si vous tapez à la main l'adresse d'une page de saisie qui vous est interdite, Kesh vous renvoie à la liste de l'objet, sans message. » `% R1710`
  - `facturation.tex`, **`\subsection{La facture et ses états}`, liste *keshregles* (après R006)** :
    - « Seuls le \emph{Comptable} et l'\emph{Administrateur} créent, modifient et valident une facture, et enregistrent un règlement. Le rôle \emph{Consultation} lit la liste et les fiches : il ne voit ni le bouton \emph{Nouvelle facture}, ni l'icône \emph{Modifier} d'un brouillon, ni \emph{Valider}, \emph{Modifier} ou \emph{Enregistrer un règlement} sur la fiche. » `% R1711`
    - « Le rôle \emph{Consultation} qui ouvre l'adresse de création ou de modification d'une facture est renvoyé à la liste des factures, sans message. » `% R1712`
    - « Seul l'\emph{Administrateur} supprime un brouillon. » `% R1713` (**à contrôler d'abord** : `grep -n "Supprimer\|supprime" facturation.tex` ; si le manuel le dit déjà, ne pas le répéter et rendre le marqueur)
    - « Le \emph{Comptable} et l'\emph{Administrateur} envoient une facture par e-mail, créent un avoir, dévalident et suspendent les rappels ; le rôle \emph{Consultation} ne voit pas ces boutons. » `% R1714`
  - **`:57`** : « l'icône \emph{Modifier} » devient « l'icône \emph{Modifier}, pour le Comptable et l'Administrateur ».
  - **`:86`** (étape « cliquez sur \emph{Nouvelle facture} ») : ajouter « (Comptable et Administrateur) ».
  - **Contrôle** : `pdftotext <pdf> - | tr '\n' ' ' | tr -s ' '` **aplati avant de greper** `Consultation`, `Modifier`, `Régler` : le manuel ne doit rien promettre au rôle Consultation sur ces gestes.
- [ ] **T6 — Propagation** (grep du symptôme, après le patch ; chaque site traité ou dit au Dev Agent Record) : `grep -rn "invoice-create-button\|invoices/new\|/edit" frontend/src frontend/tests docs/manual/fr` ; `grep -rn "invoice-edit-forbidden" frontend crates` : vide ; `grep -rn "invoice-validate-button\|settle-open" frontend/src/routes` : aucun bouton de facture client de plus sans garde ; `sitesTotal` recompté.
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
| 8 | Taux de TVA, *Nouveau taux* (route **Admin** : le Comptable est aussi concerné) | `frontend/src/routes/(app)/settings/vat-rates/+page.svelte:284` (`vat-rates-new`) | `POST /vat-rates` `lib.rs:357` (`admin_routes`) |
| 9 | Pages de saisie : l'**avis de rôle** devient la redirection de la décision 2 (cohérence de forme) | `supplier-invoices/new/+page.svelte:239`, `supplier-invoices/[id]/edit/+page.svelte:215`, `invoices/reminders/+page.svelte:326` (`reminders-forbidden`), sous `frontend/src/routes/(app)/` | — |

*Angle mort assumé* : les actions de rangée des listes 2, 3, 6 et 8, les écrans des paramètres (`settings/*`) et les entrées de menu (#1883 à #1887, voisines) n'ont pas été relus un à un ; l'issue de chaque écran porte son propre inventaire clos.

## Version, migration, contrat de l'API

Aucune migration. Contrat de l'API inchangé (AC4). Release `b` par la migration de la 101-9a, non par cette story.

## Modules (règle de splitting)

Trois modules de production : le frontend (`routes/(app)/invoices`), les catalogues `kesh-i18n` (retrait d'une clé dans quatre fichiers, sans code Rust) et le manuel (`premiers-pas.tex`, `facturation.tex`) ; la charte est un document de planification. Sous la borne de cinq. Le périmètre a grandi (liste, fiche, deux gardes) ; aucune clé neuve, aucune route Rust.

## Charte d'interface

Règles exercées : **BO7** (un bouton qu'un rôle ne peut pas utiliser ne lui est pas montré) et **NA4** (une carte, un onglet ou un bouton non plus ; la garde de page). La décision du 2026-12-15 les complète (T4). Aucune couleur, aucun texte neuf.

## Dev Notes

- **Ne pas inventer un nouveau critère de rôle** : `role === 'Admin' || role === 'Comptable'` ; **ne pas créer de helper partagé** ici (diff minimal : les 101-3 et 101-4 touchent les mêmes fichiers) ; `navigation/droits.ts` que la charte prévoit (NA4) n'existe pas encore, l'extraction est l'affaire de l'epic du menu.
- La fiche ne cache pas la rangée entière : le PDF, *Voir l'écriture comptable* et la liste des règlements restent lisibles au Consultation (M8).
- Le rechargement direct de `/invoices/new` en Admin ou Comptable reste ouvert : la garde lit `authState.currentUser?.role` ; `authState.hydrate()` s'exécute avant tout `load()` (`hooks.client.ts`) et `(app)/+layout.ts` renvoie à `/login` un non-connecté : au rendu de `(app)` le rôle est connu. Un changement de rôle en cours de session se règle par le 403.
- `ssr = false` dans le `+page.ts` est redondant (`(app)/+layout.ts:7`) mais conforme au patron ; deux `load` concurrents (layout et page) pour un non-connecté donnent deux redirections vers la même issue (`/login`).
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

Prévu : `frontend/src/routes/(app)/invoices/+page.svelte`, `frontend/src/routes/(app)/invoices/[id]/+page.svelte`, `frontend/src/routes/(app)/invoices/new/+page.ts` (neuf), `frontend/src/routes/(app)/invoices/[id]/edit/+page.ts` (neuf), `frontend/src/routes/(app)/invoices/[id]/edit/+page.svelte`, `crates/kesh-i18n/locales/{fr,de,en,it}-CH/messages.ftl`, `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`) ; tests : `invoices/invoices-list-page.test.ts`, `invoices/[id]/invoice-role-page.test.ts` (neuf), `invoices/new/new-page-guard.test.ts` (neuf), `invoices/[id]/edit/edit-page-guard.test.ts` (neuf), `invoices/[id]/edit/invoice-edit-page.test.ts`, `frontend/tests/e2e/invoice-role-consultation.spec.ts` (neuf), `frontend/tests/e2e/invoice-edit-guard.spec.ts` ; `_bmad-output/planning-artifacts/charte-interface.md` ; `docs/manual/fr/chapitres/utilisateur/{premiers-pas,facturation}.tex`.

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
