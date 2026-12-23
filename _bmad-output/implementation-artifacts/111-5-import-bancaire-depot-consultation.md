# Story 111.5 : un rôle ne voit pas ce qu'il ne peut pas faire — la zone de dépôt de l'import bancaire (#2182)

Status: done

*Epic 111 (corrections de la v0.28.0), story 111-5 ; issue [#2182](https://github.com/guycorbaz/kesh/issues/2182) (`bug`, **P2**). **Sans migration, sans changement du contrat de l'API.** Fiche rédigée le 2026-12-20 (Sonnet 5.5) ; **code lu sur `kesh-rel0280`** (branche de release de la 0.28.0). Motif : **101-2**, **108-2**, **108-3**, et **108-4** pour la page `bank-import/manual` voisine (règle de Guy du 2026-12-15).*

## Prémisse vérifiée au code

- `frontend/src/routes/(app)/bank-import/+page.svelte:113` : `<BankImportUpload {bankAccounts} {onSuccess} />` rendu pour tout rôle ; `:17-20` : `canEnterManually` (Admin ou Comptable) ne garde que le lien de saisie (usage `:117`, dérivée `:18`). **Prémisse exacte.**
- Ce que le composant offre (`lib/features/bank-import/BankImportUpload.svelte`) : `bank-import-upload` (`:369`), `bank-account-select` (`:375`), `bank-import-drop-zone` (`:403`), `bank-import-file-input` (`:430`), lien `bank-import-profiles-link` (`:452`), puis aperçu et confirmation : **tout le composant est un geste d'écriture**.
- Serveur : `POST /api/v1/bank-imports/preview` et `POST /api/v1/bank-imports` sous `comptable_routes` (`crates/kesh-api/src/lib.rs:1170-1181`, garde `:1436-1438`) ; la suppression `DELETE /bank-imports/{id}` aussi (`:1183`). **La lecture** `GET /api/v1/bank-imports` (liste) et `GET /bank-imports/{id}` (détail) est ouverte à tout rôle (`lib.rs:1769-1771`) : **le Consultation garde la liste des imports précédents** (`BankImportList`, `+page.svelte` fin de page, qui ne porte aucun geste d'écriture) et le détail, dont le bouton de suppression est déjà gardé (`DeleteBankImportAction`, prop `canManage`).
- Le chargement de la société (`loadCompany`, `:29-43`, `GET /api/v1/companies/current`) ne sert **qu'au sélecteur de compte** de la zone de dépôt (`bankAccounts`, `:113`) ; au Consultation, il deviendrait une lecture inutile, dont l'échec poserait un avis d'erreur (`bank-import-company-load-error`) sans objet.

## Critères d'acceptation

1. **AC1** : au **Consultation** (et sans rôle), `/bank-import` ne montre ni `bank-import-upload`, ni `bank-account-select`, ni `bank-import-drop-zone`, ni `bank-import-file-input`, ni `bank-import-profiles-link`, ni l'état de chargement/erreur de la société (`bank-import-company-loading`, `bank-import-company-load-error`) ; il montre le titre (`bank-import-page-title`) et la liste des imports précédents (`bank-import-list-loading`, puis la liste, ou son avis d'erreur `bank-import-list-load-error` avec `bank-import-list-retry`).
2. **AC2** : au Consultation, **aucune** requête `GET /api/v1/companies/current` n'est émise ; la liste des imports est lue (`listBankImports`).
3. **AC3** : à l'**Admin** et au **Comptable**, tout est inchangé : chargement de la société, zone de dépôt, lien de saisie manuelle (`bank-import-manual-link`), avis par lecture (story 105-5) ; les tests existants restent verts **sans assertion changée**.
4. **AC4 (un seul dérivé par page)** : `canEnterManually` (`:17-20`) est **renommé `canWrite`** (même critère `role === 'Admin' || role === 'Comptable'`, celui de `require_comptable_role`) et sert aux trois gardes (chargement, zone de dépôt, lien de saisie) ; pas de helper partagé (`navigation/droits.ts` reste l'affaire de #2132).
5. **AC5 (aucune clé, aucune adresse)** : `git diff` des quatre `messages.ftl` vide ; aucun `i18nMsg(` neuf ; aucun fichier de route créé (la page `/bank-import` est la liste elle-même : pas de renvoi à poser). Les pages `bank-import/manual` (garde `+page.ts` déjà posée par la 108-4, renvoie vers `/bank-import`) et `bank-import/profiles` (108-3) ne sont pas touchées.
6. **AC6 (serveur inchangé)** : aucune route Rust ; preuve : place des routes (`lib.rs:1165-1185`, `:1769-1771`).

## Tâches

- [ ] **T0** — Relire les lignes citées à la tête de la branche d'epic rebasée ; tout écart se corrige au Dev Agent Record.
- [ ] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #2182`), **chaque test nomme sa mutation** :
  - [ ] `routes/(app)/bank-import/bank-import-page.test.ts` (mock de rôle **déjà modifiable**, `role = vi.hoisted`, `:34-41`) : Consultation et « aucun utilisateur » ⇒ `BankImportUpload` (déjà moqué ou par `data-testid="bank-import-upload"`) absent, `apiClient.get` **jamais appelé** avec `/api/v1/companies/current`, la liste est lue ; Admin et Comptable ⇒ présent et chargement de la société. **M1** : retirer la garde de la zone → cas Consultation rouge. **M2** : garde laissée sur la zone mais pas sur `loadCompany` → assertion « aucune requête société » rouge. **M3** : garde inversée → cas Comptable rouge. **M4** : garde posée aussi sur la liste → sonde « le Consultation garde la liste » rouge.
  - [ ] `bank-import-page-load-error.test.ts` : son mock fixe « Comptable » (`:42-48`) reste ; **aucun changement**.
  - [ ] `frontend/tests/e2e/consultation-import-bancaire.spec.ts` (neuf ; patron `consultation-regles-profils-comptes-rapprochement.spec.ts`) : Comptable : `bank-import-drop-zone` présent ; Consultation : absent, `bank-import-page-title` présent, pas de `bank-import-manual-link`. Contrôles par `data-testid` seulement.
- [ ] **T2 — Le code** (un seul fichier de production : `routes/(app)/bank-import/+page.svelte`) : renommer le dérivé en `canWrite` ; `onMount` : `if (canWrite) void loadCompany()` puis `void loadImports()` ; `{#if canWrite}` autour du bloc `{#if companyLoading}…{:else}<BankImportUpload/>` (`:101-114`) ; `canWrite` à la place de `canEnterManually` (`:117`). **Relu au code** : `currentUser` est posé avant le rendu de `(app)` (`routes/(app)/+layout.ts` redirige vers `/login` si `!authState.isAuthenticated`, `frontend/src/lib/app/stores/auth.svelte.ts:144-146` : `isAuthenticated` = `_currentUser !== null`) ; `canWrite` est donc connu au montage, aucune reprise de chargement différée à coder.
- [ ] **T3 — Propagation** : `grep -rn "BankImportUpload\|canEnterManually" frontend/src` (le composant n'est monté que par cette page et par le stub de test ; `canEnterManually` hors de la page et de ses tests) ; chaque site traité.
- [ ] **T4 — Recette visuelle** (hors dépôt, `kesh-gate-logs/e111/111-5/`, thème clair, base de démonstration jetable, jamais la base du NAS) : `/bank-import` en Comptable (zone de dépôt, lien de saisie, liste) et en Consultation (liste seule) ; ajouter l'état « liste vide » du Consultation.
- [ ] **T5 — Manuel** : voir ci-dessous.
- [ ] **T6 — Gates** : ciblé (`npm run check`, `npx vitest run "src/routes/(app)/bank-import" src/lib/features/bank-import`) ; complet au push, E2E complet au dernier commit de code ; gate Rust non exigé (aucun crate ne change).

## Manuel (T5)

`docs/manual/fr/chapitres/utilisateur/import-bancaire.tex`, « Règles et limites » de *Importer un relevé bancaire* : la puce R023 existe (`:40`, « Le rôle Consultation lit la liste et le détail des relevés. »). **La réécrire, non en ajouter une seconde** : « Le rôle Consultation lit la liste et le détail des imports ; il ne voit ni la zone de dépôt, ni le choix du compte. » (une fois ; les puces de suppression `:189` et de saisie `:381` disent déjà « ne voit pas le bouton / le lien » : ne pas les dupliquer, renvoyer par `\ref{sec:import-dans-kesh}` si un autre chapitre veut la règle). Conserver le marqueur `% R023`. Contrôle : PDF aplati, `Consultation`, `zone de dépôt`.

## Version, modules

Aucune migration ; contrat inchangé ; release `c`. **Modules** : un domaine du frontend (`routes/(app)/bank-import`, composant `features/bank-import` non modifié). Sous la borne de cinq.

## Notes de version

Import bancaire : le rôle Consultation ne voit plus la zone de dépôt d'un relevé ni le choix du compte, que Kesh lui refuse ; il garde la liste des imports précédents et leur détail.

- **2026-12-21 — Passe P3 ciblée (Haiku) sur f70acb1e4, remédiée par l'orchestrateur.** 1 LOW (V3-111-5-1) : citations recalées (`:117`, `:18`, `:101-114`, chemin complet du store). Aucun finding réfuté ; prémisses relues au code. Passe ciblée suivante (Sonnet) à suivre.

- **2026-12-21 — Passe P4 ciblée (Sonnet) sur 8ba5d35d0 : 0/0/0/3 (+1 de forme).** LOW de texte corrigés par l'orchestrateur, vérifiés par grep, sans passe de plus : V4-111-5-1 (citation `:117`). **Validation terminée** pour cette fiche (P1 Opus, P2 Sonnet, P3 ciblée Haiku, P4 ciblée Sonnet). Statut : ready-for-dev.

- **2026-12-21 — Revue P2 ciblée (Haiku) sur 53184ef6a..d8b1118d8 : 0/0/0/1.** R2-1 (connexion de la spec par le motif commun de la suite, hors `data-testid`) : angle mort assumé, motif partagé par toutes les specs, sans correction. **Boucle de revue close** (P1 Opus, P2 ciblée Haiku).

## Dev Agent Record / File List / Change Log

*Développé le 2026-12-21 (Sonnet 5.5).*

- **Étape 0** : sans objet, la branche contient déjà `origin/epic/111-corrections-bugs` (`ecf86f92b`). Lignes relues : `+page.svelte` portait bien `canEnterManually` (dérivé), `loadCompany()` inconditionnel au montage et `<BankImportUpload>` rendu pour tout rôle. Rien n'a bougé. Marqueur **R1777** libre (grep sur les trois branches 111-2, 111-4, 111-6).
- **Test rouge** (commit séparé) : `bank-import-page.test.ts`, 2 cas Consultation/aucun utilisateur rouges. Un test existant (« Consultation ⇒ aucun lien (M28) ») affirmait la présence de `bank-import-upload` ; il l'affirme désormais sur le titre (seul écart à AC3, imposé par AC1).
- **Mutations jouées** : M1 (`{#if true}` sur la zone) : 2 rouges ; M2 (`loadCompany` sans garde) : 2 rouges ; M3 (garde inversée en entier, `!(Admin || Comptable)`, rejouée après la revue P1) : **9 rouges sur 9** (les quatre cas Admin/Comptable/Consultation/aucun du nouveau `describe`, les quatre de lien de saisie, le test de chargement) ; M3b (« Comptable oublié », `role === 'Admin'` seul) : 3 rouges (chargement, lien Comptable, zone Comptable) ; une première version de M3, inversion du seul premier terme, avait été comptée à tort « 2 rouges sur Admin » ; M4 (garde aussi sur la liste) : d'abord vert (aucune assertion sur la section), assertion `bank-import-labels-list-title` ajoutée, puis 2 rouges. Fichier restauré, identique à la sauvegarde.
- **Code** : un seul fichier de production, `routes/(app)/bank-import/+page.svelte` (`canWrite`, garde du chargement, de la zone et du lien). T3 : `BankImportUpload` n'est monté que par cette page ; `canEnterManually` n'existe plus nulle part. AC5/AC6 : aucune clé, aucune route Rust.
- **Manuel** : puce R023 réécrite (`import-bancaire.tex:40`), marqueur `% R023 R1777`. PDF non régénéré ni commité ; contrôle du PDF aplati non rejoué (sera fait à la régénération de la release).
- **Ce qui a tourné** : `npx vitest run "src/routes/(app)/bank-import" src/lib/features/bank-import` (66 verts), `e2e-selecteurs-traduits.test.ts` vert, `npm run check` 0 erreur, `cargo build -p kesh-api` (pour la recette seulement), spec `consultation-import-bancaire.spec.ts` verte contre `kesh_111_5` (port 3455). Pas de gate complet ni E2E complet (à l'orchestrateur).
- **Recette visuelle** : `kesh-gate-logs/s111-5/avant-apres.html` (Consultation et Comptable, avant sur l'arbre `ecf86f92b`, après sur la tête ; liste non vide, un relevé saisi à la main par le Comptable dans la spec ; liste vide en plus pour le Comptable seulement). Processus arrêtés par PID.

- **2026-12-21 — Passe P2 (Sonnet), remédiée.** Décompte de la passe sur la fiche : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW (V2-111-5-1) ; sur l'epic : 0/0/1/8. **Aucun finding réfuté.** Prémisses relues au code : `auth.svelte.ts:144-146`, `routes/(app)/+layout.ts` (garde `isAuthenticated`). Corrigé : T2 tranche la question au lieu de la laisser en suspens, phrase fausse retirée.
- **2026-12-21 — Revue P1 (Opus) : 0/0/0/3, LOW corrigés en un lot.** R1-1 : M3 rejouée en entier (9/9 rouges) et M3b (3 rouges), fiche corrigée ; R1-2 : la spec E2E affirme `bank-import-list` visible, une ligne `bank-import-list-row` et son lien au Consultation ; R1-3 : la spec fait saisir un relevé à la main par le Comptable, recette reprise avant et après avec liste non vide. Ce qui a tourné : spec `consultation-import-bancaire.spec.ts` verte contre `kesh_111_5` (port 3455), vitest ciblé 19 fichiers / 267 verts (dont `e2e-selecteurs-traduits`), `npm run check` 0 erreur. Aucun code de production touché.
- **2026-12-21 — Clôture.** Gate complet sur le serveur d'exécution, run `111-5`, tête 1201513c3 : gate-ci 9560 passés, 0 échec, 37 ignorés ; frontend vert ; E2E 859 passés, 7 échecs, exactement les sept de la KF-029 (#97). Statut `done`.
