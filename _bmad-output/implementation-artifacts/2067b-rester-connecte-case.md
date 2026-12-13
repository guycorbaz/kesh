# Story 2067b : « Rester connecté sur cet appareil », la case

Status: done

<!-- Fiche issue du découpage de la story 2067 (décision de Guy du 2026-12-12). Rédigée par remédiation de la validation P1 de la 2067 (0/1/11/9), Opus 5.5. Statut « drafted » jusqu'à la clôture de la boucle de validation (CLAUDE.md § Review Iteration Rule). Fiche sœur : `2067a-rester-connecte-serveur.md`. -->

- **Issue** : **#2073** (CR, `enhancement`), la case à l'écran de connexion ; milestone **v0.27.0** si elle tient la coupure du samedi 2026-12-19 à midi (décision de Guy, reportée du 2026-12-17), sinon **v0.27.1** (release `c`, sans migration). **#2067 est scindée** (décision de Guy du 2026-12-12) : **#2067 ne porte que la fiche 2067a** (le serveur, v0.27.0) ; cette fiche est la nouvelle issue **#2073**, qui peut glisser seule en v0.27.1. Chaque issue n'appartient ainsi qu'à une release, et aucune n'est résolue par morceaux. Tout `refs` de cette fiche (en-tête, notes de version, commits prévus) cite `refs #2073`, jamais `#2067`.
- **Décision du Project Lead du 2026-12-12** : une case « Rester connecté sur cet appareil » à l'écran de connexion ; cochée, la session de cet appareil échappe à la durée d'inactivité mais **expire dans tous les cas au bout d'une durée absolue configurable** — jamais de session sans fin ; non cochée, rien ne change. La fiche d'origine `2067-rester-connecte.md` est **superseded** : elle se découpe en `2067a-rester-connecte-serveur.md` (le serveur, le réglage de l'administrateur) et cette fiche (l'écran de connexion).
- **Hors epic** (story isolée), même branche `story/2067-rester-connecte` ou branche fille selon l'orchestrateur.
- **Migration** : **non**. Aucun bump de `kesh_version_min_required`. Release `c` possible.
- **Dépendance** : **2067a** (champs `rememberDevice` des réponses de `login`, `refresh`, `me` ; `rememberDeviceEnabled` de `/health` ; réglage de l'administrateur ; renommage du bouton de l'avertissement). **Cette fiche ne part pas sans 2067a** : sans elle, le serveur ignore `rememberDevice`.

## Story

En tant qu'**utilisateur de Kesh sur mon propre ordinateur**,
je veux **cocher « Rester connecté sur cet appareil » en me connectant**,
afin de **ne pas retaper mon nom et mon mot de passe à chaque reprise**, sachant que **la session finit tout de même au bout d'une durée fixe** et qu'**aucun autre appareil n'en profite**.

## Intention

Aujourd'hui, la session se ferme après la durée d'inactivité N réglée par l'administrateur (60 minutes par défaut). Sur son poste personnel, l'utilisateur se reconnecte donc plusieurs fois par jour. Depuis 2067a, le serveur sait ouvrir une **session longue, à échéance absolue** (`connexion + D`, D réglé par l'administrateur de 1 à 30 jours, 30 par défaut) quand le client envoie `rememberDevice: true`. Cette fiche donne à l'utilisateur du navigateur la **case** qui le demande, et fait cesser côté navigateur la fermeture pour inactivité d'une session marquée.

Non cochée, **rien ne change** : la case est décochée à chaque affichage de l'écran, et le comportement d'aujourd'hui est prouvé par les tests existants, inchangés.

## Décisions du Project Lead (Guy, 2026-12-12) — elles ne se rouvrent pas

- **Q1** — Durée maximale réglée par l'administrateur seul, 1 à 30 jours, 30 par défaut (2067a).
- **Q2** — L'administrateur peut couper la fonction ; la **case est alors absente** de l'écran de connexion. **La fonction marche aussi en HTTP** ; la mise en garde est au manuel d'administration (2067a).
- **Q3** — Le journal inscrit chaque connexion marquée et la coupure (2067a). Cette décision **remplace en partie** celle de Guy du 2026-11-06 (« les gestes de session ne se tracent pas ») : seules les connexions marquées et la coupure s'inscrivent ; rien à faire côté écran.
- **Q4** — Après tout changement ou réinitialisation du mot de passe, la session redevient ordinaire. **L'interface n'a pas d'écran de changement de mot de passe** : les chemins réels sont le mot de passe oublié (si l'envoi de courriels est configuré) et la réinitialisation par l'administrateur. Rien à faire côté navigateur : aucune fermeture ni changement de mot de passe n'émet de session marquée.
- **Libellés** — La case garde **« Rester connecté sur cet appareil »**. Le bouton de l'avertissement d'inactivité est renommé « Continuer ma session » par 2067a ; cette fiche s'en sert (le manuel utilisateur les distingue, R1284).

## Prémisses vérifiées au code (lecture seule, `origin/main` = v0.26.1)

| # | Prémisse | Preuve |
|---|---|---|
| P-1 | Le module `session-idle` ferme la session côté navigateur à `max(lastActivity) + N` (clés `localStorage` partagées par les onglets), envoie le battement au plus toutes les 15 s, affiche l'avertissement une minute avant (#895). Il démarre pour tout utilisateur connecté. | `frontend/src/lib/app/stores/session-idle.svelte.ts:1-60` (en-tête), `:339-368` (`tick`), `:455-475` (`start`) ; `frontend/src/routes/+layout.svelte:33-42` (`$effect` abonné au seul `sessionUserId`, `untrack` autour de `start`) ; `SessionIdleWarning.svelte`. |
| P-2 | La page `/login` n'a **pas** ses messages i18n chargés (endpoint authentifié) : ses textes s'affichent en repli français, quelle que soit la langue. Elle lit `forgotPasswordEnabled` de `/health` (public), par `featureFlags`. | `frontend/src/routes/login/+page.svelte:20-24`, `:197` ; `frontend/src/routes/+layout.svelte:84-90` ; `crates/kesh-api/src/routes/health.rs:25-45` ; manuel `premiers-pas.tex:189`. |
| P-3 | **Deux sites** lisent `/health` pour les drapeaux : la racine `+layout.svelte:90` (premier appel) et `api-health.svelte.ts:73` (`pollHealth`, qui rafraîchit les drapeaux après un épisode dégradé : « le lien login se met à jour sans reload »). Si seul le premier est complété, la case reste masquée après le retour de la base. | `frontend/src/routes/+layout.svelte:84-90` ; `frontend/src/lib/shared/utils/api-health.svelte.ts:60-80`. |
| P-4 | Après un renouvellement, `api-client.ts` relit `/me` (état d'authentification) ; la réponse de `login` alimente `authState.login`. Le jeton de renouvellement est aussi renvoyé dans le corps (`api-client.ts:135`, « D1 Option A acté ») : inchangé par cette fiche. | `frontend/src/lib/shared/utils/api-client.ts:135`, `:160-185` ; `frontend/src/lib/app/stores/auth.svelte.ts` (`login`, `hydrate`, diffusion `BroadcastChannel`). |
| P-5 | `AdminRestorePanel.svelte:69-71` règle sa fenêtre de lecture (`readingMs`) sur `sessionIdle.minutes` ; pour une session marquée le module ne tourne pas, `minutes` reste nul : le maintien vaut le défaut de **60 minutes**. Le manuel le dit déjà (`sauvegarde-et-restauration.tex:866`, « soixante minutes si l'écran ne la connaît pas encore »). | `frontend/src/lib/features/admin-restore/AdminRestorePanel.svelte:69-71`. |
| P-6 | `SessionIdleWarning.svelte` : sans module démarré, `warningRemainingMs` reste nul, l'avertissement ne paraît pas. | `frontend/src/lib/shared/components/SessionIdleWarning.svelte`. |
| P-7 | `premiers-pas.tex` : R001 (`:36`) « Kesh ferme la session après une durée d'inactivité… » et R002 (`:38`) ; les étapes « Pour vous connecter » (`:19-24`) ; l'avertissement et son bouton (`:37`, `:39`, renommé par 2067a). | `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex`. |
| P-8 | `frontend/src/lib/features/setup/setup.api.ts:20-58` (assistant du premier Administrateur) n'offre pas la case ; sa session est ordinaire. | `setup.api.ts`. |

### Inventaire clos des sites du frontend qui touchent la case ou l'inactivité

Établi par `grep -rn "sessionIdle\|idleExpiresIn\|idleTimeoutMinutes\|forgotPasswordEnabled\|setForgotPasswordEnabled" frontend/src` (hors tests). Chaque site **change** ou **ne change pas, parce que**.

| # | Site | Verdict |
|---|---|---|
| S20 | `session-idle.svelte.ts` (`start`, `tick`, `concile`, `stayActive`) | **ne change pas** (au plus un commentaire) : c'est son **démarrage** qui change (S21). |
| S21 | `frontend/src/routes/+layout.svelte:33-42` | **change** : le `$effect` ne lance `sessionIdle.start` que si `authState.rememberDevice` est faux, l'arrête (`sessionIdle.stop()`) s'il devient vrai. **Il s'abonne aujourd'hui au seul identifiant de l'utilisateur** : `rememberDevice` doit y être lu **hors** `untrack` (sinon un basculement n'arrête rien), `untrack` ne gardant que l'appel de `start`. |
| S22 | `auth.svelte.ts` (`login`, `hydrate`, diffusion `BroadcastChannel`) | **change** : champ `rememberDevice`, **réactif (`$state`)** : les champs de transit voisins (`_idleTimeoutMinutes`, `_idleExpiresIn`, `auth.svelte.ts:62-63`) sont de simples `let` non réactifs, et un champ calqué sur eux **ne déclencherait jamais l'effet du layout** ; le modèle est `_expiresIn = $state(...)` (`:52`). `hydrate()` le lit de `/me`. **Ce que porte le canal** : `BroadcastChannel` n'envoie que `{ type: 'auth-change' }` ; ce sont les **récepteurs qui relisent `/me`** par `hydrate()` (« diffusé aux onglets » veut dire : le message provoque la relecture, qui porte `rememberDevice`). |
| S23 | `api-client.ts:160-185` (`doRefresh` : relecture de `/me`, puis `authState.login({ userId, username, role, expiresIn, idleTimeoutMinutes, idleExpiresIn }, { broadcast: false })`, `:174-182`) | **change** : propage `rememberDevice` **dans cet appel**. Si le développeur l'oublie, `login()` remet la marque à faux au premier renouvellement (au plus 15 minutes, `KESH_JWT_EXPIRY_MINUTES`), l'effet du layout démarre `sessionIdle`, et le navigateur ferme la session marquée après N minutes : la fonction est cassée en production (M1 de la validation P2 ; AC 7, tests T-FE-2 et T-FE-3, mutation M7). |
| S24 | `login/+page.svelte:43-80` | **change** : la case, envoyée en `rememberDevice`. |
| S25 | `SessionIdleWarning.svelte` | **ne change pas** (P-6) ; libellé renommé par 2067a. |
| S26 | `AdminRestorePanel.svelte:69-71` | **ne change pas** : `readingMs` vaut le défaut de 60 minutes pour une session marquée (P-5) ; acceptable, écrit ici, déjà au manuel. |
| S27 | `features/setup/setup.api.ts` | **ne change pas** (P-8). |
| S29 | `api-health.svelte.ts:73` (`pollHealth`) | **change** : lit `rememberDeviceEnabled` comme `forgotPasswordEnabled` et le range dans `featureFlags` ; test Vitest du `pollHealth` (voir § Tests). |
| S30 | `feature-flags.svelte.ts` | **change** : `rememberDeviceEnabled`, défaut `false`, `setRememberDeviceEnabled`. (La 2069 ne touche pas ce fichier, voir § Recoupements.) |
| S31 | `+layout.svelte:84-90` (lecture de `/health` à la racine) | **change** : range `rememberDeviceEnabled` dans `featureFlags`. |

## Conception

**C6 — Frontend.**

- Écran de connexion : une case **« Rester connecté sur cet appareil »**, décochée à chaque affichage, jamais mémorisée, affichée seulement si `/health` dit `rememberDeviceEnabled: true` (drapeau dans `feature-flags.svelte.ts`, défaut `false`, lu aux **deux** sites de `/health` : S29, S31). Sous la case, une ligne : « Seulement sur un appareil que vous êtes seul à utiliser. La session prend fin après la durée maximale réglée par l'administrateur. » **sans nombre** : `/health` n'expose pas la durée (une durée n'y est pas un drapeau), elle est au manuel. Repli français seulement (P-2), clés présentes dans les quatre catalogues. Nom de clé i18n **distinct** de ceux du bouton de l'avertissement (`login-remember-device`, `login-remember-device-hint`, jamais `session-idle-warning-*`).
- `authState.rememberDevice`, diffusé aux onglets ; `sessionIdle` ne démarre pas quand il est vrai, et s'arrête s'il le devient (S21).
- Le champ `rememberDevice` est envoyé au `login` ; `false` s'il n'est pas coché.
- À l'échéance absolue, la requête suivante rend 401, le renouvellement échoue, l'utilisateur arrive sur `/login?reason=session_expired` (message existant). Aucun avertissement préalable (angle mort A-1).
- **Piège** : ne jamais passer à `setTimeout` un délai calculé depuis l'échéance absolue (30 jours > 2³¹ − 1 ms ≈ 24,8 jours : le navigateur déclenche aussitôt). Le module ne planifie rien pour une session marquée.

## Critères d'acceptation

1. **Case.** L'écran de connexion affiche « Rester connecté sur cet appareil », **décochée** à chaque affichage (y compris après une connexion marquée puis une déconnexion), si et seulement si `/health` rend `rememberDeviceEnabled: true` ; absente sinon.
2. **Drapeau tenu à jour.** Le drapeau est lu au premier `/health` **et** par `pollHealth` : après un épisode dégradé au démarrage, puis le retour de la base, la case apparaît sans rechargement. **Limite de lecture, écrite** : hors d'un épisode dégradé, le drapeau reste figé à la valeur du démarrage (en-tête de `feature-flags.svelte.ts`), et `pollHealth` ne lit rien sur une réponse 503 (`api-health.svelte.ts:59`) ; un drapeau repassé à faux ne fait donc disparaître la case qu'**au prochain rechargement ou après un épisode dégradé** (A-5, R1284).
3. **Non cochée = inchangé.** Case décochée : le corps du `login` porte `rememberDevice: false` (ou l'omet) ; `sessionIdle` démarre et se comporte comme aujourd'hui. **Preuve** : `session-idle.svelte.test.ts`, `api-client.test.ts`, `routes/login/login-page.test.ts`, `routes/root-layout-session.test.ts`, `auth.svelte.test.ts`, `setup.api.test.ts`, `session-idle-warning.spec.ts` et `auth.spec.ts` passent sans modification de leurs assertions, le diff ne touchant que des tests neufs (le libellé du bouton renommé par 2067a est son seul changement permis). **Attention à `login-page.test.ts:105`** : `expect(loginMock).toHaveBeenCalledWith({ userId: '3', username: 'alice', role: 'Admin', expiresIn: 900, idleTimeoutMinutes: 60, idleExpiresIn: 3600 })` ignore une clé `undefined` mais non `false` ; la page passe donc à `authState.login` **`rememberDevice: data.rememberDevice` brut** (la réponse du serveur ; le getter d'`authState` coerce en booléen), faute de quoi cette assertion existante changerait, ce que le présent critère interdit.
4. **Cochée.** Le corps du `login` porte `rememberDevice: true` ; la réponse porte `rememberDevice: true` ; `authState.rememberDevice` est vrai ; `sessionIdle` ne démarre pas : ni fermeture à N, ni avertissement, ni battement.
5. **Échappe à l'inactivité (E2E).** Connexion cochée, N réglé à 1 minute par l'API d'administration, 75 s sans geste : une navigation réussit et aucun avertissement n'est apparu.
6. **Onglets.** Connexion marquée dans un onglet ⇒ le message du canal fait **relire `/me`** aux autres onglets du même navigateur (`hydrate()`), qui reçoivent `rememberDevice` et arrêtent `sessionIdle` (Vitest — T-FE-5 : message `auth-change` reçu, `/me` relu ; T-FE-1 : `sessionIdle.stop()` appelé quand `rememberDevice` passe à vrai) ; `rememberDevice` repassant à vrai dans l'onglet courant arrête le module (test du layout : `sessionIdle.stop()` appelé, mutation « `rememberDevice` lu sous `untrack` » tuée) ; **repassant à faux** (reconnexion ordinaire dans un autre onglet), le module **redémarre** (`sessionIdle.start` rappelé ; cas A-6 de 2067a).
7. **Maintien après renouvellement et rechargement.** (a) Après un **renouvellement** (`doRefresh`, `api-client.ts:174-182`), `authState.rememberDevice` reste vrai quand `/me` rend `rememberDevice: true` (et, par l'effet du layout, `sessionIdle.start` n'est pas rappelé : preuve de T-FE-1) ; (b) après un **rechargement** de la page, `hydrate()` lit `rememberDevice` de `/me` (le module ne redémarre pas pour une session marquée). **Tests Vitest nommés** : T-FE-2 (`api-client.test.ts`, renouvellement) et T-FE-3 (`auth.svelte.test.ts`, `hydrate`) ; l'E2E (2) ne traverse aucun renouvellement et ne prouve pas cet AC.
8. **Restauration.** Pendant une session marquée, `AdminRestorePanel` garde sa fenêtre de lecture par défaut de 60 minutes : **test Vitest T-FE-4** (module arrêté ⇒ `readingMs` vaut 60 minutes, `AdminRestorePanel.svelte:70`) ; le composant lui-même n'est pas modifié (S26).
9. **Manuel** : chaque règle visible de cette fiche figure au manuel utilisateur (tâche T5), PDF régénéré et vérifié aplati.

## Tâches

- [x] **T0 — Préalables.** 2067a au moins fusionnée dans la branche de travail (ou son code présent) ; `git fetch`, puis les deux `git grep` de la Dev Note « Marqueurs » (R1280 à R1284 libres) ; relire `docs/testing.md` § *Prérequis Playwright local*.
- [x] **T1 — Drapeaux et `/health`** (AC 1, 2) : `feature-flags.svelte.ts`, `+layout.svelte:84-90`, `api-health.svelte.ts:73` ; Vitest du `pollHealth`.
- [x] **T2 — État d'authentification** (AC 4, 6, 7) : `auth.svelte.ts` (champ `rememberDevice` **en `$state`**, sur le modèle de `_expiresIn` et non de `_idleExpiresIn` ; lecture par `hydrate()`), `api-client.ts` (`doRefresh` passe `rememberDevice` à `authState.login`, `:174-182`), `+layout.svelte:33-42` (démarrage conditionnel, `rememberDevice` lu hors `untrack` ; redémarrage de `sessionIdle` quand il repasse à faux).
- [x] **T3 — Écran de connexion** (AC 1, 3, 4) : `login/+page.svelte` ; clés i18n dans les quatre catalogues (`npm run lint-i18n-ownership`, `sitesTotal` de `i18n-keys.test.ts` recompté) ; Vitest.
- [x] **T4 — E2E Playwright** (spec écrite et verte en local ; suite complète : à l'orchestrateur, voir Dev Agent Record) : `frontend/tests/e2e/remember-device.spec.ts` (neuf) : (1) case absente quand l'interrupteur est coupé, présente et décochée sinon ; (2) connexion cochée, N réglé à 1 minute par l'API d'administration, 75 s sans geste, puis une navigation réussit sans avertissement ; (3) connexion non cochée sous le même réglage : l'avertissement apparaît (témoin, reprend `session-idle-warning.spec.ts`). **La spec rétablit à la fin (`afterAll` / `finally`) N, l'interrupteur et D** : le réglage vit dans `_kesh_installation_settings`, table système que ni la remise à zéro de `seedTestState` ni la sauvegarde ne rétablissent (`_kesh_installation_settings` est **exclue** de `TABLES_TO_TRUNCATE`, `backup.rs:30-40`, « jamais exportées ni vidées » ; `RESET_PRESERVED_TABLES`, `backup.rs:267`, liste d'autres tables) ; un échec en cours laisserait l'interrupteur coupé (case absente pour toutes les specs suivantes, sessions marquées fermées). Valeurs de remise : N d'origine, interrupteur **activé**, D = 30 ; le `beforeAll` s'assure d'abord que l'interrupteur est activé. Suite complète en local avant le push (CLAUDE.md § E2E) ; « vert » = échecs attendus seulement.
- [x] **T5 — Manuel** : § Tâche « manuel ».
- [x] **T6 — Recette visuelle** (déposées dans `kesh-gate-logs/s2067b/`, consigne de l'orchestrateur) : captures sur une base de démonstration, thème clair, dans `kesh-gate-logs/2067b/` : écran de connexion case **décochée**, **cochée**, **absente** (fonction coupée) ; joint au Dev Agent Record et au prompt de revue.
- [x] **T7 — Notes de version** (volet local seulement : contrôles ciblés ; gate complet, base remise à zéro et E2E complet sur idefix, à l'orchestrateur) (section ci-dessous) ; **gates complets, frontend ET Rust** : les `.ftl` de `kesh-i18n` changent et des tests Rust lisent les catalogues (`grep -rln "messages.ftl" crates/*/tests` : `crates/kesh-api/tests/textes_coherents.rs` et sept autres binaires, huit fichiers au relevé du 2026-12-12), donc le job `Backend (Rust)` est requis avant le push (CLAUDE.md § Test Locally First) : `cargo fmt --all -- --check`, `cargo build --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test` au moins sur `textes_coherents.rs` et les tests de `kesh-i18n` (le gate complet de la release couvre le reste), **base remise à zéro**, `scripts/mem-guard.sh` et verrou `.gate.lock` ; puis `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; E2E complet au dernier commit de code.
- [x] **T8 — Tests Vitest nommés** (AC 6, 7, 8) : T-FE-1 `layout_arrete_et_redemarre_sessionIdle_selon_rememberDevice` (`root-layout-session.test.ts` : vrai ⇒ `stop()`, faux de nouveau ⇒ `start` rappelé) ; **T-FE-2** `renouvellement_maintient_rememberDevice` (`api-client.test.ts` : `/me` rend `rememberDevice: true` ⇒ `authState.rememberDevice` vrai ; **pas d'assertion sur `sessionIdle.start`** : `doRefresh` ne l'appelle jamais, c'est l'effet du layout (S21), et `api-client.test.ts` ne mocke pas `session-idle`, l'assertion ne pourrait pas échouer ; la preuve que `start` n'est pas rappelé est celle de T-FE-1) ; **T-FE-3** `hydrate_lit_rememberDevice` (`auth.svelte.test.ts`) ; T-FE-4 `restauration_garde_60_minutes_sans_module` (`AdminRestorePanel`, module arrêté ⇒ `readingMs` = 60 minutes) ; T-FE-5 `message_du_canal_fait_relire_me` (récepteur du canal ; fichier `auth.svelte.test.ts`). **Montage de T-FE-5** : `auth.svelte.ts` crée le `BroadcastChannel` singleton **à l'import** (`:38-40`, gardé par `typeof BroadcastChannel !== 'undefined'`) et installe son écouteur `message` au chargement du module (`:441-448`) ; `auth.svelte.test.ts:285-293` n'est qu'un commentaire qui dit que jsdom ne le garantit pas, il n'existe **aucun stub de `BroadcastChannel`** à réutiliser dans les tests. On le pose donc, avant l'import du module : un faux canal (`class FakeChannel` dont le constructeur s'inscrit dans un tableau `fakes`, dont `addEventListener('message', l)` retient `l`, avec `postMessage` et `close` vides), `vi.stubGlobal('BroadcastChannel', FakeChannel)` (même outil que `root-layout-session.test.ts:49`), `vi.resetModules()`, **import dynamique** `const { authState } = await import('$lib/app/stores/auth.svelte')`, un `fetch` simulé qui rend `/me` ; puis `fakes[0]` reçoit `{ data: { type: 'auth-change' } }` et l'on vérifie qu'un appel à `/me` a eu lieu. **État initial prescrit** : amener d'abord le module à `_hydrated = true` (un `hydrate()` réussi) avant d'envoyer le message, sans quoi la suppression de `_hydrated = false` du récepteur (`auth.svelte.ts:443`) ne serait pas détectable sur un module neuf, où `_hydrated` vaut déjà faux. Variante la plus simple qui garde M5b détectable ; **si le montage résiste** (module à effets de bord non réinitialisable), retirer T-FE-5 **et** la mutation M5b, et écrire l'angle mort dans la fiche. Le stub se défait en `afterEach` (`vi.unstubAllGlobals()`).

## Tâche « manuel »

Marqueurs `% R` réservés à cette fiche : **R1280 à R1284**. Réservation d'ensemble de la story 2067 : R1270 à R1284 (R1270 à R1279 à 2067a). **Recompte du 2026-12-12 après `git fetch`**, sur les 191 références de `git for-each-ref refs/remotes` : le plus haut marqueur `% R` employé sous `docs/manual` sur `origin/main` est **R1268** ; `origin/fix/2069-longueur-mot-de-passe` **emploie** `% R1269` (`monitoring-et-logs.tex:89`) et `% R1285` (`configuration.tex:288`) ; `origin/fix/2071-suppression-niveau-rappel` réserve R1286 à R1299. **Aucun marqueur de manuel R1270 à R1284 n'est employé ailleurs** ; la fiche de la 2069 (R1270, R1283, R1284) et celle de la 2071 (R1270, liste des plages réservées) les citent seulement en réservation de la 2067. `premiers-pas.tex` a sa série locale R001-R019 : on y emploie le bloc réservé pour les règles neuves, pour ne recouvrir personne.

Règles visibles à écrire (une phrase chacune, langage clair, sans « depuis la version »), **manuel utilisateur, `premiers-pas.tex` § `sec:se-connecter` et sa liste `\keshregles`** :
- R1280 — La case *Rester connecté sur cet appareil* garde la session ouverte sans limite d'inactivité, jusqu'à la durée maximale réglée par l'administrateur (30 jours par défaut). Ensuite, Kesh redemande nom et mot de passe. **La durée maximale, l'utilisateur la connaît en la demandant à son administrateur** (l'écran ne l'affiche pas). Les étapes « Pour vous connecter » (`:19-24`) mentionnent la case.
- R1281 — La case est décochée à chaque connexion ; le choix vaut pour ce navigateur seulement, pas pour vos autres appareils.
- R1282 — Ne cochez jamais la case sur un ordinateur partagé ou public.
- R1283 — La session prend fin plus tôt si vous vous déconnectez, si votre mot de passe est réinitialisé (mot de passe oublié, ou réinitialisation par l'administrateur), si l'administrateur désactive votre compte ou la fonction, ou après une restauration de sauvegarde. **La fermeture n'est pas toujours immédiate** : l'accès déjà ouvert dure au plus 15 minutes par défaut (durée réglée par `KESH_JWT_EXPIRY_MINUTES`), comme le dit déjà `premiers-pas.tex` (R005) ; renvoi à cette règle, pour qu'un appareil perdu ne paraisse pas fermé aussitôt. **Appareil perdu ou volé** : utilisez « Mot de passe oublié » (si l'envoi de courriels est configuré), ou demandez à l'administrateur de réinitialiser votre mot de passe ou de couper la fonction. L'écran n'offre pas de changement de mot de passe.
- R1284 — Aucun avertissement ne précède l'échéance : ce qui n'était pas enregistré est perdu. La case n'apparaît pas si l'administrateur a coupé la fonction ; **si l'administrateur coupe ou active la fonction pendant qu'un écran de connexion est déjà ouvert, cet écran n'en tient compte qu'au rechargement, ou après un épisode dégradé (`pollHealth`, P-3)** : coupée, la case reste et la session obtenue est ordinaire, sans que rien le dise (A-5) ; activée, la case manque jusque-là. Le texte du manuel fait foi. **Ne confondez pas** la case (à la connexion) et le bouton *Continuer ma session* de l'avertissement d'inactivité (qui prolonge une session ordinaire).

**Phrases rendues fausses, à réécrire dans la même passe** : `premiers-pas.tex:36` (R001, « Kesh ferme la session après une durée d'inactivité » : sauf si la case a été cochée) et `:38` (R002) ; ces deux phrases gardent leurs marqueurs. **Manuel d'administration, `securite.tex` § `sec:rester-connecte`** (livré par 2067a) : 2067a (#2067) ne mentionne **pas** la case (aucune formule du genre « lorsque la version l'embarque », contraire à la règle « le corps des manuels décrit la dernière version, sans mention de version ») ; cette fiche **ajoute** une phrase qui décrit la case de l'écran de connexion (complète R1270), et ne **remplace** aucune formule de version, puisqu'il n'y en a pas.

Annexe « Ce qui a changé, version par version » du manuel utilisateur : entrée de la release qui embarque cette fiche. PDF régénérés (`make fr`) pour la vérification, **non commités** dans `story/…`. Vérification aplatie : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | grep -c 'Rester connecté sur cet appareil'`. Traductions DE, IT, EN : plus tard (CLAUDE.md, 4-ter). `premiers-pas.tex` est touché par `origin/docs/77-3-premiers-pas-et-onboarding` : le second arrivé résout, en gardant les deux intentions.

## Analyse de sécurité

Les menaces serveur (vol du jeton, rejeu, CSRF, `Secure`, HTTP, API) sont traitées dans **2067a**, § Analyse de sécurité (R-1 à R-10) ; elles valent pour cette fiche. Propres à l'écran :

| # | Menace | Traitement |
|---|---|---|
| R-1 | **Poste partagé.** | Case jamais cochée par défaut, jamais mémorisée ; phrase sous la case ; règle R1282 au manuel ; l'administrateur peut couper la fonction (la case disparaît). |
| R-2 | **Case affichée alors que la fonction est coupée** (écran ouvert avant la coupure). | Le serveur ignore `rememberDevice` (2067a, C4) : session ordinaire, `rememberDevice: false` en réponse ; `authState` suit la réponse, non la case. |
| R-3 | **Onglet ordinaire resté ouvert** dans le même navigateur, qui ferme la session marquée par `sessionIdle` (déconnexion au serveur) après N minutes. | Message `auth-change` par `BroadcastChannel`, dont les récepteurs relisent `/me` et reçoivent `rememberDevice` (S22, AC 6) ; sans `BroadcastChannel`, l'onglet resté ouvert garde l'ancien état jusqu'à son prochain `/me` (angle mort A-2). |
| R-4 | **XSS** sur la page. | Voir 2067a R-1 : le jeton de renouvellement est aussi dans le corps JSON, `HttpOnly` ne le protège pas d'une XSS ; la case n'aggrave pas ce chemin (une session ordinaire se prolonge déjà par le battement). Retrait du jeton du corps : hors périmètre, **tracé en #2070** (P3, `technical-debt`, « Plus tard ») ; écart de priorité signalé dans 2067a (R-1). |
| R-5 | **Case affichée après la coupure de la fonction** (le drapeau n'est lu qu'au démarrage et après un épisode dégradé : AC 2). | L'utilisateur coche, croit rester connecté, et sa session ordinaire se ferme après N minutes sans explication. Cas rare sans effet sur les comptes : écrit au manuel (R1284), angle mort A-5 ; l'échéance et la connexion forcées passent par `window.location.replace('/login?reason=session_expired')` (`api-client.ts:245`), donc rechargent `/health`, ce qui limite le cas. |

## Tests et mutations prévus

Vitest (T8) : `session-idle` ne démarre pas sous `rememberDevice` ; **test du layout** (`+layout.svelte`) : `rememberDevice` passe à vrai ⇒ `sessionIdle.stop()` appelé (tue « lu sous `untrack` »), repasse à faux ⇒ `start` rappelé (tue « champ non réactif ») ; **message du canal reçu ⇒ `hydrate()` relit `/me`** ; **renouvellement** (`/me` rend `rememberDevice: true`) ⇒ `authState.rememberDevice` reste vrai (T-FE-2 ; `start` non rappelé : T-FE-1) ; **`hydrate()` lit `rememberDevice` de `/me`** (T-FE-3) ; module arrêté ⇒ `AdminRestorePanel` garde 60 minutes (T-FE-4) ; case décochée à chaque montage ; case masquée sans drapeau, affichée avec ; `rememberDevice` envoyé au `login` ; **`pollHealth` range `rememberDeviceEnabled`** (premier `/health` en échec, puis succès : la case apparaît) ; clés i18n des quatre catalogues.

Mutations (chacune doit faire rougir au moins un test nommé ; résultat au Dev Agent Record) :

| M | Mutation | Test tueur attendu |
|---|---|---|
| M1 | Frontend : `sessionIdle.start` sans condition | Vitest du layout, E2E (2) |
| M2 | Frontend : case initialisée à `true` | Vitest de la page, E2E (1) |
| M3 | `rememberDevice` lu sous `untrack` dans le `$effect` du layout | Vitest du layout (`stop()` appelé) |
| M4 | `pollHealth` ne range pas `rememberDeviceEnabled` | Vitest de `pollHealth` |
| M5 | **`hydrate()` ne lit pas `rememberDevice` de `/me`** (le canal ne porte rien d'autre que `{ type: 'auth-change' }` : la diffusion se mutile en retirant la relecture, non en retirant un champ) | T-FE-3 (seul test qui la tue ; T-FE-5 ne vérifie que l'appel à `/me`) |
| M5b | Le récepteur du canal ne relit plus `/me` après `auth-change` | T-FE-5 |
| M6 | Corps du `login` sans `rememberDevice` | Vitest de la page, E2E (2) |
| **M7** | **`doRefresh` ne propage pas `rememberDevice` à `authState.login`** (`api-client.ts:174-182`) | **T-FE-2** (le seul test qui traverse un renouvellement) |
| M8 | Champ `rememberDevice` en simple `let` (non réactif) au lieu de `$state` | T-FE-1 (échoue : `start` n'est pas rappelé au retour à faux) |
| M9 | `AdminRestorePanel` : fenêtre dépendante d'un module arrêté (`sessionIdle.minutes` nul sans repli) | T-FE-4 |

## Recette visuelle

Captures (§ T6), thème clair, données de démonstration : connexion case décochée ; cochée ; absente. Jointes au Dev Agent Record et au prompt de la revue de code. Les captures de `website/img/vitrine/` et de la brochure ne montrent pas l'écran de connexion (à vérifier à la release, audit de documentation, point 1).

## Notes de version

> **Ajouté** — Connexion : case « Rester connecté sur cet appareil ». Cochée, la session de cet appareil ne se ferme plus pour inactivité, mais prend fin dans tous les cas après une durée maximale (30 jours par défaut, de 1 à 30 jours), réglée par l'administrateur dans *Administration → Paramètres → Session*, qui peut aussi désactiver la fonction. La session se ferme plus tôt à la déconnexion, à la réinitialisation du mot de passe, à la désactivation du compte ou de la fonction. (#2073)

## Angles morts assumés

- **A-1** — Pas d'avertissement avant l'échéance absolue : une saisie non enregistrée à cet instant est perdue (au plus une fois tous les D jours ; écrit R1284). Si cela gêne à l'usage, une issue.
- **A-2** — Navigateur sans `BroadcastChannel` : un onglet ordinaire resté ouvert peut fermer la session marquée après N minutes (R-3).
- **A-3** — Le libellé de la case et sa phrase restent en français dans toutes les langues (P-2, comme le reste de `/login`).
- **A-4** — Pendant une session marquée, la fenêtre de lecture de la restauration vaut le défaut de 60 minutes (S26), désormais couverte par T-FE-4.
- **A-5** — Le drapeau `rememberDeviceEnabled` n'est lu qu'au démarrage et après un épisode dégradé (AC 2) : l'administrateur coupe la fonction, un onglet de connexion ouvert avant garde la case jusqu'au rechargement. Cas rare, sans effet sur les comptes ; écrit R1284, R-5.

## Règle de splitting préventif

Modules dont le **code de production** change : le socle du frontend hors `features/` (`app/stores`, `shared/utils`, `routes/login`, `routes/+layout.svelte`), compté comme un module, et les catalogues `kesh-i18n` (quatre locales). Deux modules : la règle ne s'impose pas. Cette fiche est la **moitié écran de connexion** du découpage décidé par le Project Lead le 2026-12-12 ; la moitié serveur est `2067a-rester-connecte-serveur.md`.

## Estimation jusqu'à la coupure du samedi 2026-12-19 à midi

| Étape | Durée |
|---|---|
| Validation de la fiche (une passe complète, puis ciblée) | 2 à 4 h |
| Frontend (T1-T3) | 4 à 6 h |
| E2E, manuel, recette visuelle (T4-T6) | 3 à 4 h |
| Revue de code (2 passes) et remédiations | 3 à 5 h |
| Gates frontend, gate Rust ciblé sur les catalogues et E2E complet (file comprise) | 3 à 5 h |
| **Total** | **15 à 24 h** |

Elle ne démarre qu'avec 2067a (au moins son code). **Si elle manque la coupure du 2026-12-19** : elle part en **v0.27.1**, release `c` sans migration (CLAUDE.md § Cadence), 2067a seule (#2067) étant dans la v0.27.0 ; la fonction reste alors invisible dans l'interface jusqu'à la v0.27.1 (voir 2067a, « Ce que livre cette fiche »). La scission en deux issues (#2067, #2073) permet ce glissement sans qu'aucune issue ne soit livrée par morceaux.

## Dev Notes

### Ce qu'il faut préserver

- La **sémantique d'aujourd'hui de toute session non marquée** côté navigateur : démarrage de `sessionIdle`, battement, avertissement, fermeture à N, message `login-session-idle`. Aucune assertion des tests existants ne change (AC 3).
- Le `$effect` du layout reste abonné à l'identifiant de l'utilisateur ; il s'abonne en plus à `rememberDevice`.
- Les messages de `/login` restent en repli français (P-2).

### Fichiers à toucher (UPDATE sauf mention)

`frontend/src/routes/login/+page.svelte` (+ test, `login-page.test.ts`) ; `frontend/src/routes/+layout.svelte` (+ son test, `root-layout-session.test.ts`) ; `frontend/src/lib/app/stores/auth.svelte.ts` (+ `auth.svelte.test.ts`) ; `frontend/src/lib/shared/utils/api-client.test.ts` ; `frontend/src/lib/features/admin-restore/AdminRestorePanel.test.ts` (test seulement, T-FE-4) ; `frontend/src/lib/app/stores/session-idle.svelte.ts` (au plus un commentaire) ; `frontend/src/lib/shared/utils/api-client.ts` ; `frontend/src/lib/shared/utils/feature-flags.svelte.ts` ; `frontend/src/lib/shared/utils/api-health.svelte.ts` (+ son test) ; `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` ; `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`) ; `frontend/tests/e2e/remember-device.spec.ts` (NEW) ; `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex` ; `docs/manual/fr/chapitres/administration/securite.tex` (une phrase) ; annexe.

### Recoupements et intégration

- **`fix/2069-longueur-mot-de-passe`** porte `passwordMinLength` dans un **module dédié `frontend/src/lib/shared/utils/password-policy.svelte.ts`** (Q2 de sa fiche : elle **ne touche pas `feature-flags.svelte.ts`**, aucun conflit attendu dans ce fichier) et lit `/health` aux **mêmes deux sites** que cette fiche (`+layout.svelte:84-90`, `api-health.svelte.ts:63-73`) : **conflit probable** à ces deux endroits ; elle autorise l'extraction d'un helper `applyHealthBody(body)` (D2 de sa fiche) que la seconde fusionnée adopte. **Règle d'intégration** : la seconde fusionnée résout en **gardant les deux lectures** (`rememberDeviceEnabled` dans `featureFlags`, `passwordMinLength` dans `password-policy`) aux deux sites, et recompte les champs de `/health` et les « N champs » du manuel (sept si les deux entrent, clés dans l'ordre alphabétique).
- **2067a** : prérequis (§ Dépendance).
- **Assemblage du CHANGELOG** (décision de l'orchestrateur, hors des notes de version, qui restent au format Keep a Changelog) : la fonction n'a **qu'une puce** dans le CHANGELOG ; l'assembleur fusionne la note de la 2067a (#2067) et celle-ci (#2073) en une puce qui nomme le réglage de l'administrateur et la case. Si la case glisse en v0.27.1, la note de la 2067a reste seule en v0.27.0 et celle-ci entre en v0.27.1. Le titre de l'issue #2067 a été réécrit le 2026-12-12 (« … échéance absolue réglable par l'administrateur, coupure, journal (la case : #2073) ») : il ne promet plus la case.
- **Manuels** : `premiers-pas.tex` touché par `origin/docs/77-3-premiers-pas-et-onboarding` : le second arrivé résout.

### Marqueurs (commandes de vérification, à rejouer à T0)

```sh
git fetch -q origin
for r in $(git for-each-ref --format='%(refname)' refs/remotes); do git grep -hoE '% R[0-9]+' $r -- docs/manual; done | grep -oE '[0-9]+' | sort -n | uniq | tail -1   # 1268 le 2026-12-12
for r in $(git for-each-ref --format='%(refname)' refs/remotes | grep -v 2067); do git grep -hoE 'R12(69|[7-9][0-9])' $r -- docs _bmad-output; done | sort -u   # R1269 et R1285 (fiche de la 2069) ; R1270 à R1284 seulement comme réservation de la 2067 dans la fiche de la 2069
```

### Gates

CLAUDE.md § Test Locally First, volets **frontend, Rust et E2E** : les `.ftl` changent, donc le gate Rust (`fmt`, `build`, `clippy`, `test` dont `textes_coherents.rs`) est requis au push (T7) ; base remise à zéro, `mem-guard` et verrou ; E2E complet au dernier commit de code. L'estimation en tient compte.

### Références

- `frontend/src/lib/app/stores/session-idle.svelte.ts` ; `frontend/src/routes/+layout.svelte:33-42`, `:84-90` ; `frontend/src/lib/shared/utils/api-health.svelte.ts:60-80` ; `frontend/src/routes/login/+page.svelte` ; `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex:6-45` ; `2067a-rester-connecte-serveur.md` (conception C1 à C9).

## Dev Agent Record

### Agent Model Used

Claude Opus 5.5 (agent de développement, 2026-12-13), worktree `kesh-2067b`, branche `story/2067b-rester-connecte-case` (fille de `story/2067-rester-connecte` à `81e923028`).

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/s2067b/` : `vitest-rouge.log` (17 rouges), `vitest-vert.log`, `mut-*.log` (mutations), `fmt.log`, `clippy.log`, `nextest.log`, `build-api.log`, `check.log`, `test-unit.log`, `build-front.log`, `e2e-spec.log`, `e2e-M1.log`, `make-manuels.log`, `backend-*.log`.

### Completion Notes List

**T0.** Code de 2067a présent (branche mère). Marqueurs recomptés le 2026-12-13 après `git fetch` : aucun `% R1280` à `% R1284` sous `docs` dans une référence distante hors 2067 ; R1269, R1285 à R1299 employés ailleurs, comme la fiche le disait. Coupure corrigée dans la fiche : samedi 2026-12-19 à midi (décision de Guy, transmise par l'orchestrateur).

**Rouge puis vert.** Commit `57dbff85a` : 17 tests rouges sur 7 fichiers Vitest (lus dans `vitest-rouge.log`). T-FE-4 passait déjà : c'est une garde sans code de production (S26), que tue la mutation M9. Commit `4b74fda93` : les 17 au vert.

**Implémentation.**
- Drapeau `rememberDeviceEnabled` (`feature-flags.svelte.ts`, défaut `false`), rangé au premier `/health` (`+layout.svelte`, S31) et par `pollHealth` (S29). La lecture reste parallèle à celle de `forgotPasswordEnabled`, sans helper `applyHealthBody` : son extraction revient à la seconde fusionnée avec la 2069 (§ Recoupements).
- `authState.rememberDevice` en `$state`, lu par `login()` (coercé `=== true`), par `hydrate()` (`/me`) et remis à faux par `clearSession()` et `logout()`. `doRefresh` le propage (S23).
- Layout : `sessionRemembered = $derived(authState.rememberDevice)` lu hors `untrack`. L'effet sort sans démarrer quand la marque est vraie ; son nettoyage arrête le module. Un booléen inchangé ne relance pas l'effet, si bien qu'un renouvellement ne redémarre rien.
- Page `/login` : case `#remember-device` (`data-testid="login-remember-device"`) et sa phrase (`login-remember-device-hint`), sous `{#if featureFlags.rememberDeviceEnabled}`, décochée à chaque montage. Corps envoyé : `rememberDevice: rememberDevice && featureFlags.rememberDeviceEnabled`. `authState.login` reçoit `data.rememberDevice` brut (AC 3, `login-page.test.ts:105` inchangé).
- Clés i18n `login-remember-device` et `login-remember-device-hint` dans les quatre catalogues. `sitesTotal` passe de 4320 à 4322, relevé par la garde (`expected 4322 to be 4320`).

**Mutations** (chacune posée par Edit, restaurée par Edit puis `touch`, `git diff --stat` vide vérifié après chaque restauration). 12 jouées, 12 tuées :
- M1 (démarrage sans condition) : T-FE-1 et « connexion marquée dès le départ » ; **E2E (2) aussi**, rejouée sur un build muté (`e2e-M1.log` : (2) rouge, (1) et (3) verts).
- M2 (case initialisée à vrai) : 5 tests de la page.
- M3 (marque lue sous `untrack`) : T-FE-1.
- M4 (`pollHealth` sans le drapeau) : `(f)`. M4b (premier `/health` sans le drapeau, S31, ajoutée) : test du layout.
- M5 (`hydrate()` sans la marque) : T-FE-3, et T-FE-5, qui vérifie aussi la marque relue.
- M5b (récepteur sans `hydrate()`) : T-FE-5. M5b' (récepteur sans `_hydrated = false`, ajoutée) : T-FE-5.
- M6 (corps sans `rememberDevice`) : 3 tests de la page.
- M7 (`doRefresh` sans la marque) : T-FE-2.
- M8 (`let` au lieu de `$state`) : T-FE-1.
- M9 (`?? 0` au lieu de `?? 60`) : T-FE-4 et 4 tests de la 36-5.

M2 et M6 n'ont pas été rejouées en E2E (la Vitest les tue).

**Contrôles ciblés exécutés** (le gate complet ne l'a pas été) :
- Rust : `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert ; `cargo nextest run -p kesh-i18n -p kesh-api -E 'package(kesh-i18n) | binary(textes_coherents) | binary(audit_label_registry) | binary(configuration_transmise)'` : 141 passés sur 141, base jetable `kesh_s2067b` ; `cargo build -p kesh-api` vert.
- Frontend : `npm run check` sans erreur (30 avertissements, aucun dans un fichier touché) ; `lint-i18n-ownership` PASS ; `npm run test:unit` : 425 fichiers, 7472 tests passés ; `npm run build` vert.
- E2E contre un backend jetable (port 3267, base `kesh_e2e_s2067b`, recette de `docs/testing.md`) : `remember-device`, `session-settings-remember` et `session-idle-warning`, 9 passés sur 9.
- **Non exécutés ici, à l'orchestrateur** : gate complet sur base remise à zéro, `cargo build --workspace --all-targets`, `cargo test` complet, et E2E complet.

**Recette visuelle** (thème clair, base jetable seedée `with-company`, données synthétiques) : `kesh-gate-logs/s2067b/login-case-decochee.png`, `login-case-cochee.png`, `login-case-absente.png` (fonction coupée par SQL sur la base jetable, puis remise).

**Manuel.**
- `premiers-pas.tex` : nouvelle étape de connexion ; R001 et R002 réécrites, marqueurs gardés ; R1280 à R1284.
- `securite.tex` : une phrase sur la case (`% R1280 R1284`).
- Annexe 0.27.0 du manuel utilisateur : la phrase de 2067a « la case de l'écran de connexion n'est pas encore offerte » serait devenue fausse ; elle décrit désormais la case. **Si la 2067b glisse en v0.27.1**, l'intégration rétablit la phrase de 2067a dans l'entrée 0.27.0 et ouvre une entrée 0.27.1.
- Fiches techniques FR et EN : « côté API » devient la case, ou la demande par l'API.
- PDF régénérés pour la vérification puis remis à l'état du dépôt, aucun commité. Vérification aplatie : 4 occurrences de « Rester connecté sur cet appareil » dans `user-manual.pdf`, 1 dans `admin-manual.pdf`, 1 dans chaque fiche technique ; « pas encore offerte » : 0.

**Écart relevé, cas rare écrit et non codé** : `sessionIdle.stop()` ne remet pas `minutes` à nul. Un onglet dont le module a tourné, puis qui passe en session marquée (connexion marquée dans un autre onglet), garde N comme fenêtre de lecture de la restauration, et non 60 minutes. Ce cas n'a aucun effet sur les comptes. T-FE-4 couvre le cas ordinaire : onglet ouvert sur une session marquée, module jamais démarré.
- **À contrôler à l'assemblage de la release** (L4 de la revue P1) : la case dépend de la présence de la 2067b dans l'image ; si elle glisse en 0.27.1, ces sites deviennent faux et se retirent ou se déplacent : l'annexe 0.27.0 du manuel utilisateur (`annexes.tex:85`), les fiches techniques FR (`docs/manual/fr/datasheet.tex`) et EN (`docs/manual/en/datasheet.tex`), et `docs/manual/fr/chapitres/administration/securite.tex:68`. Contrôle : `grep -rn "Rester connecté sur cet appareil" docs/manual` contre le contenu réel de l'image.
- **LOW de la revue P1 corrigés en un lot** : L1 conjunct `&& featureFlags.rememberDeviceEnabled` retiré de `login/+page.svelte` (le serveur décide) ; L2 `_rememberDevice = false` dans les quatre branches de `hydrate()` (page de fermeture, forme malformée, 401 sans renouvellement, 423), test `hydrate() relancé par le canal…` rouge sans le code ; L3 phrase R1284 (fonction activée, case absente jusqu'au rechargement, conforme à `+layout.svelte`, qui ne lit `/health` qu'au montage, et à `pollHealth` (P-3), qui relit le drapeau après un épisode dégradé (phrase bornée en conséquence à la revue P2)) ; L5 fiche EN : « a checkbox on the sign-in screen » ; L6 catalogue italien au voi ; L7 captures `kesh-gate-logs/s2067b/`.

### File List

- `_bmad-output/implementation-artifacts/2067b-rester-connecte-case.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `docs/manual/en/datasheet.tex`
- `docs/manual/fr/chapitres/administration/securite.tex`
- `docs/manual/fr/chapitres/utilisateur/annexes.tex`
- `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex`
- `docs/manual/fr/datasheet.tex`
- `frontend/src/lib/app/stores/auth.svelte.ts` (+ `auth.svelte.test.ts`)
- `frontend/src/lib/features/admin-restore/AdminRestorePanel.test.ts` (test seul)
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/src/lib/shared/utils/api-client.ts` (+ `api-client.test.ts`)
- `frontend/src/lib/shared/utils/api-health.svelte.ts` (+ `api-health.svelte.test.ts`)
- `frontend/src/lib/shared/utils/feature-flags.svelte.ts` (+ `feature-flags.svelte.test.ts`)
- `frontend/src/routes/+layout.svelte` (+ `root-layout-session.test.ts`)
- `frontend/src/routes/login/+page.svelte` (+ `login-page.test.ts`)
- `frontend/tests/e2e/remember-device.spec.ts` (NEW)

`session-idle.svelte.ts` est inchangé (S20).

## Change Log

- 2026-12-12 — Fiche issue du découpage de la 2067 (décision de Guy du 2026-12-12), par remédiation de la validation P1 de la fiche d'origine (Opus 5.5 ; 0/1/11/9, rapport `kesh-gate-logs/s2067/validation-P1.md`). Décisions de Guy du 2026-12-12 inscrites (Q1 à Q4, bouton renommé, découpage ; voir 2067a). Reçoit de la fiche d'origine : la case, `sessionIdle` conditionnel, E2E, manuel utilisateur, recette visuelle de l'écran de connexion. **Traitement des constats portés ici** : M4 (R001 et R002 de `premiers-pas.tex`, étapes de connexion) ; M5 (nom de clé i18n distinct, phrase qui distingue la case du bouton « Continuer ma session », R1284) ; M6 (S29 : `api-health.svelte.ts:73`, test du `pollHealth`) ; M7 (recoupement avec la 2069 aux deux sites de `/health`, règle d'intégration) ; M10 (la case et le manuel utilisateur ne partent qu'avec le serveur et le réglage de l'administrateur de 2067a) ; M11 (plus de geste de changement de mot de passe dans le navigateur) ; L1 (S26, `AdminRestorePanel`, comportement écrit) ; L5 (test du layout : `rememberDevice` lu hors `untrack`, `stop()` appelé) ; L6 (la spec E2E remet N à sa valeur). Marqueurs : R1280 à R1284 (recompte du 2026-12-12 sur 191 références). Validation P2 complète (Sonnet) à lancer, contexte frais, après cette remédiation.
- 2026-12-12 — **Remédiation de la validation P2** (Sonnet 5.5, rapport `kesh-gate-logs/s2067/validation-2067b-P2.md`, 0/0/3/9 selon son tableau, 3 MEDIUM et 9 LOW listés), par Opus 5.5 ; tendance P1 → P2 : 0/1/11/9 → 0/0/3/9. **Décisions de Guy du 2026-12-12 inscrites** : #2067 est scindée, cette fiche est la nouvelle issue **#2073** (CR, v0.27.0, peut glisser seule en v0.27.1) et cite `refs #2073` en en-tête, notes de version et commits prévus, #2067 restant à la 2067a ; la décision Q3 remplace en partie celle du 2026-11-06. **Traitement** : M1 (maintien de `rememberDevice` après `doRefresh` et `hydrate()` : AC 7 réécrit, tests T-FE-2, T-FE-3, T-FE-5 ; mutation M5 reposée sur ce que le canal porte réellement, soit le seul message `auth-change` et la relecture de `/me`, M5b ; mutations M7 `doRefresh`, M8 champ non réactif, M9 restauration) ; M2 (gate Rust requis, `textes_coherents.rs` et tests de `kesh-i18n` : T7, § Gates, estimation) ; M3 (réglé par la scission : #2067 pour la 2067a, #2073 pour cette fiche ; notes de version : une seule puce à l'assemblage) ; L1 (`$state` pour `authState.rememberDevice`, retour à faux couvert : T2, AC 6, M8) ; L2 (`login-page.test.ts:105` et trois autres fichiers à l'AC 3 ; `rememberDevice: data.rememberDevice` brut) ; L3 (la spec E2E rétablit interrupteur, D et N) ; L4 (AC 7 et 8 : T-FE-3, T-FE-4, mutation M9) ; L5 (la 2069 ne touche pas `feature-flags.svelte.ts` mais `password-policy.svelte.ts` ; conflit probable dans `+layout.svelte` et `api-health.svelte.ts`, helper `applyHealthBody`) ; L6 (#2070 cité à R-4) ; L7 (limite de lecture du drapeau : AC 2, R-5, R1284, A-5) ; L8 (R1283 renvoie au délai de 15 minutes, R1280 renvoie à l'administrateur pour la durée, formule « lorsque la version l'embarque » : absente de 2067a, la phrase de cette fiche s'**ajoute**, rien n'est remplacé) ; L9 (notes de version : une seule puce à l'assemblage). **Écriture** : le premier lot de modifications de cette remédiation (en-tête, S22, S23, S30) a été appliqué par un script au lieu de l'outil Edit, contrairement à la consigne ; contenu relu et conforme. Aucun code, `.tex` ni migration. Passe ciblée (modèle différent de Sonnet) sur ce commit de remédiation à lancer.
- 2026-12-12 — **Remédiation de la validation P3** (Haiku, passe ciblée sur le commit `b9ea4a6f9`, rapport `kesh-gate-logs/s2067/validation-2067b-P3.md`, 0/0/2/6 ; tendance P1 → P2 → P3 : 0/1/11/9 → 0/0/3/9 → 0/0/2/6), par Opus 5.5. **Annotation datée (F7)** : le tableau du rapport P2 donnait 3 MEDIUM et 8 LOW, son corps en listait 9 ; **le corps fait foi, 0/0/3/9**, comme l'entrée ci-dessus l'écrivait déjà ; aucune entrée passée n'est réécrite. **Traitement** : F1 (T-FE-5 : montage prescrit, faux `BroadcastChannel` posé par `vi.stubGlobal` avant un import dynamique après `vi.resetModules()` ; le « motif existant » de `auth.svelte.test.ts:285-293` lu au code n'est qu'un commentaire, aucun stub n'existe, `root-layout-session.test.ts:49` fournit seulement l'outil `stubGlobal` ; repli prévu : retirer T-FE-5 et M5b et écrire l'angle mort) ; F2 (titre de #2067 réécrit par l'orchestrateur, tenu pour fait, noté aux Dev Notes) ; F3 (« sept autres binaires », huit fichiers) ; F4 (phrase des marqueurs corrigée : R1269 et R1285 sont **employés** par la 2069, R1270 à R1284 seulement cités en réservation par les fiches 2069 et 2071, R1286-R1299 réservés par la 2071) ; F5 (`_kesh_installation_settings` exclue de `TABLES_TO_TRUNCATE`, `backup.rs:30-40`) ; F6 (assertion inerte sur `sessionIdle.start` retirée de T-FE-2, AC 7 et du plan de tests, la preuve restant à T-FE-1) ; F8 (consigne d'assemblage sortie de la note de version, qui n'a plus qu'un `(#2073)`, vers les Dev Notes). Aucun code, `.tex` ni migration. Passe ciblée suivante : modèle différent de Haiku (Sonnet), lentille « tests et mutations frontend + manuel », sur le seul commit de cette remédiation.
- 2026-12-12 — **Validation terminée en 4 passes** (rapport P4 `kesh-gate-logs/s2067/validation-2067b-P4.md`). Tendance : P1 Opus 0/1/11/9 (fiche d'origine 2067) → P2 Sonnet 0/0/3/9 → P3 Haiku ciblée 0/0/2/6 → P4 Sonnet ciblée 0/0/0/4 ; modèles Opus, Sonnet, Haiku, Sonnet. Les quatre LOW de la P4, de texte seul, sont corrigés sans passe de plus (règle des LOW) : L1 (M5 ne cite plus T-FE-5), L2 (AC 6 : T-FE-5 pour la relecture de `/me`, T-FE-1 pour `stop()`), L3 (fichier de T-FE-5 nommé ; état initial `_hydrated = true` prescrit pour rendre détectable la suppression de `_hydrated = false`), L4 (libellé de M8). Aucun reclassement. Statut `ready-for-dev`.
- 2026-12-13 — **Développement** (Opus 5.5). Coupure reportée au samedi 2026-12-19 à midi (décision de Guy). Commits `ff619a5ec` (début), `57dbff85a` (17 rouges), `4b74fda93` (vert), `0c47e6251` (E2E et manuel), puis le présent Dev Agent Record. T0 à T8 faites ; 12 mutations jouées, 12 tuées (M1 aussi par l'E2E (2)) ; contrôles ciblés Rust et frontend verts ; trois specs E2E vertes (9 sur 9) contre un backend jetable ; captures dans `kesh-gate-logs/s2067b/`. Gate complet et E2E complet : à l'orchestrateur, sur idefix. L'annexe 0.27.0 du manuel utilisateur est réécrite (la phrase de 2067a « pas encore offerte ») ; si la case glisse en v0.27.1, l'intégration la rétablit. Statut `review`.
- 2026-12-13 — Revue de code P1 Sonnet : 0/0/0/7, corrigés en un lot ; passe ciblée à suivre.
- 2026-12-13 — **Revue de code P2** (Haiku 5.5, ciblée sur `10ef09f35`) : 0/0/1/4. L1, L2, L5 et L6 sont corrects. **M-1** est un recyclage, né du correctif de L3 : la phrase ajoutée à R1284 disait « seulement après le rechargement », alors que `pollHealth` relit le drapeau après une indisponibilité du serveur. L'orchestrateur l'a corrigée au texte, sans choix de produit, en une seule phrase bornée qui couvre la coupure comme l'activation ; il la signale au Project Lead. **L-a** : la justification du Dev Agent Record nomme les deux lectures du drapeau. **L-b** : le brouillon de R1284 est aligné et renvoie au manuel. **L-c** : le test attend directement `rememberDevice`. **L-d** : le rouge du test de L2 n'a pas de journal, et le rapport de l'agent le constate (« 1 failed | 33 passed »). Il est réputé rouge par ce rapport et par raisonnement, sans journal versé. Passe ciblée P3 à suivre.
- 2026-12-13 — **Revue de code P3** (Sonnet 5.5, ciblée sur `0e2c449f3`) : 0/0/0/1. R1284 est exacte au code et le test est discriminant. Le seul LOW est la mention « ou après une indisponibilité du serveur » : exacte, mais rarement atteinte sur un écran de connexion laissé seul. Elle est gardée comme angle mort assumé, sans correction ; le geste « rechargez la page » suffit. **Revue terminée en 3 passes** : P1 Sonnet 0/0/0/7, P2 Haiku ciblée 0/0/1/4 (M-1 recyclage de L3, corrigé au texte), P3 Sonnet ciblée 0/0/0/1. Le gate complet reste à faire sur la tête finale.
- 2026-12-13 — **Gate complet sur `09ce3d6bd`** (idefix, run 20261213-070753) : frontend vert. E2E : 692 passés, 8 échecs, soit les sept de la KF-029 plus `fx-entries.spec.ts:457`, étranger à la story, à juger au gate suivant. gate-ci : 1 échec, le garde `seuls_deux_fichiers_lisent_le_journal_en_production`, hérité de la 2067a (lecture d'existence de `auth.rs`). Il est corrigé sur la branche de la 2067a (`49095edc2`) et repris ici par fusion (`64fb46d26`). Le gate complet est à rejouer sur la tête qui suit.
- 2026-12-13 — **Reprise de la 2067a**, qui a elle-même repris `main` (`e1d7c5172`, fix-1374 comprise), par l'orchestrateur. Quatre conflits, tous résolus en gardant les deux côtés :
  - `api-health.svelte.ts`, `+layout.svelte` et le test `api-health` : `/health` lit `rememberDeviceEnabled` (2067b) et `passwordMinLength` (#2069) ;
  - `i18n-keys.test.ts` : `sitesTotal` 4322 + 2 = **4324**.

  Contrôles : `npm run check` 0 erreur, `lint-i18n-ownership`, vitest `i18n-keys`, `api-health` et `login` (36/36). Le gate complet est à rejouer sur la tête.
- 2026-12-13 — **Gate complet vert sur `0a715f25f`** (idefix, run 20261213-150303 ; tête qui inclut la 2067a et `main` à `e1d7c5172`) : gate-ci 7675 passés, 0 échec ; frontend vert ; E2E 694 passés, et seulement les sept échecs de la KF-029. **Story close.** Sa PR s'empile sur celle de la 2067a et part avec elle (fusion : décision de Guy).
