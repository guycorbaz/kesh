# Story 2067b : « Rester connecté sur cet appareil », la case

Status: drafted

<!-- Fiche issue du découpage de la story 2067 (décision de Guy du 2026-12-12). Rédigée par remédiation de la validation P1 de la 2067 (0/1/11/9), Opus 5.5. Statut « drafted » jusqu'à la clôture de la boucle de validation (CLAUDE.md § Review Iteration Rule). Fiche sœur : `2067a-rester-connecte-serveur.md`. -->

- **Issue** : #2067 (CR, `enhancement`), milestone **v0.27.0** si elle tient la coupure du 2026-12-17 à midi, sinon **v0.27.1** (release `c`, sans migration).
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
- **Q3** — Le journal inscrit chaque connexion marquée et la coupure (2067a).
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
| S22 | `auth.svelte.ts` (`login`, `hydrate`, diffusion `BroadcastChannel`) | **change** : champ `rememberDevice`, diffusé aux autres onglets (sinon un onglet ordinaire resté ouvert fermerait la session marquée après N minutes, R-3). |
| S23 | `api-client.ts:160-185` (relecture de `/me` après renouvellement) | **change** : propage `rememberDevice`. |
| S24 | `login/+page.svelte:43-80` | **change** : la case, envoyée en `rememberDevice`. |
| S25 | `SessionIdleWarning.svelte` | **ne change pas** (P-6) ; libellé renommé par 2067a. |
| S26 | `AdminRestorePanel.svelte:69-71` | **ne change pas** : `readingMs` vaut le défaut de 60 minutes pour une session marquée (P-5) ; acceptable, écrit ici, déjà au manuel. |
| S27 | `features/setup/setup.api.ts` | **ne change pas** (P-8). |
| S29 | `api-health.svelte.ts:73` (`pollHealth`) | **change** : lit `rememberDeviceEnabled` comme `forgotPasswordEnabled` et le range dans `featureFlags` ; test Vitest du `pollHealth` (voir § Tests). |
| S30 | `feature-flags.svelte.ts` | **change** : `rememberDeviceEnabled`, défaut `false`, `setRememberDeviceEnabled`. |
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
2. **Drapeau tenu à jour.** Le drapeau est lu au premier `/health` **et** par `pollHealth` : après un épisode dégradé au démarrage, puis le retour de la base, la case apparaît sans rechargement ; un drapeau repassé à faux la fait disparaître.
3. **Non cochée = inchangé.** Case décochée : le corps du `login` porte `rememberDevice: false` (ou l'omet) ; `sessionIdle` démarre et se comporte comme aujourd'hui. **Preuve** : `session-idle.svelte.test.ts`, `api-client.test.ts`, `session-idle-warning.spec.ts` et `auth.spec.ts` passent sans modification de leurs assertions, le diff ne touchant que des tests neufs (le libellé du bouton renommé par 2067a est son seul changement permis).
4. **Cochée.** Le corps du `login` porte `rememberDevice: true` ; la réponse porte `rememberDevice: true` ; `authState.rememberDevice` est vrai ; `sessionIdle` ne démarre pas : ni fermeture à N, ni avertissement, ni battement.
5. **Échappe à l'inactivité (E2E).** Connexion cochée, N réglé à 1 minute par l'API d'administration, 75 s sans geste : une navigation réussit et aucun avertissement n'est apparu.
6. **Onglets.** Connexion marquée dans un onglet ⇒ les autres onglets du même navigateur reçoivent `rememberDevice` et arrêtent `sessionIdle` (Vitest sur la diffusion) ; `rememberDevice` repassant à vrai dans l'onglet courant arrête le module (test du layout : `sessionIdle.stop()` appelé, mutation « `rememberDevice` lu sous `untrack` » tuée).
7. **Rechargement.** Après un rechargement de la page, `authState.rememberDevice` vient de `/me` (le module ne redémarre pas pour une session marquée).
8. **Restauration.** Pendant une session marquée, `AdminRestorePanel` garde sa fenêtre de lecture par défaut de 60 minutes (comportement vérifié, non modifié, S26).
9. **Manuel** : chaque règle visible de cette fiche figure au manuel utilisateur (tâche T5), PDF régénéré et vérifié aplati.

## Tâches

- [ ] **T0 — Préalables.** 2067a au moins fusionnée dans la branche de travail (ou son code présent) ; `git fetch`, puis les deux `git grep` de la Dev Note « Marqueurs » (R1280 à R1284 libres) ; relire `docs/testing.md` § *Prérequis Playwright local*.
- [ ] **T1 — Drapeaux et `/health`** (AC 1, 2) : `feature-flags.svelte.ts`, `+layout.svelte:84-90`, `api-health.svelte.ts:73` ; Vitest du `pollHealth`.
- [ ] **T2 — État d'authentification** (AC 4, 6, 7) : `auth.svelte.ts` (champ, diffusion), `api-client.ts` (relecture de `/me`), `+layout.svelte:33-42` (démarrage conditionnel, `rememberDevice` lu hors `untrack`).
- [ ] **T3 — Écran de connexion** (AC 1, 3, 4) : `login/+page.svelte` ; clés i18n dans les quatre catalogues (`npm run lint-i18n-ownership`, `sitesTotal` de `i18n-keys.test.ts` recompté) ; Vitest.
- [ ] **T4 — E2E Playwright** : `frontend/tests/e2e/remember-device.spec.ts` (neuf) : (1) case absente quand l'interrupteur est coupé, présente et décochée sinon ; (2) connexion cochée, N réglé à 1 minute par l'API d'administration, 75 s sans geste, puis une navigation réussit sans avertissement ; (3) connexion non cochée sous le même réglage : l'avertissement apparaît (témoin, reprend `session-idle-warning.spec.ts`). **La spec remet N à sa valeur d'origine à la fin** (`afterAll` / `finally`), sous peine de polluer les autres specs. Suite complète en local avant le push (CLAUDE.md § E2E) ; « vert » = échecs attendus seulement.
- [ ] **T5 — Manuel** : § Tâche « manuel ».
- [ ] **T6 — Recette visuelle** : captures sur une base de démonstration, thème clair, dans `kesh-gate-logs/2067b/` : écran de connexion case **décochée**, **cochée**, **absente** (fonction coupée) ; joint au Dev Agent Record et au prompt de revue.
- [ ] **T7 — Notes de version** (section ci-dessous) ; gates frontend complets (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`), base remise à zéro si un gate de backend tourne, E2E complet au dernier commit de code.

## Tâche « manuel »

Marqueurs `% R` réservés à cette fiche : **R1280 à R1284**. Réservation d'ensemble de la story 2067 : R1270 à R1284 (R1270 à R1279 à 2067a). **Recompte du 2026-12-12 après `git fetch`**, sur les 191 références de `git for-each-ref refs/remotes` : le plus haut marqueur `% R` employé sous `docs/manual` est **R1268** ; `origin/fix/2069-longueur-mot-de-passe` réserve **R1269 et R1285** dans sa fiche ; aucun autre `R1270` à `R1284` n'apparaît dans `docs/` ni `_bmad-output/` d'une branche autre que `story/2067-rester-connecte`. `premiers-pas.tex` a sa série locale R001-R019 : on y emploie le bloc réservé pour les règles neuves, pour ne recouvrir personne.

Règles visibles à écrire (une phrase chacune, langage clair, sans « depuis la version »), **manuel utilisateur, `premiers-pas.tex` § `sec:se-connecter` et sa liste `\keshregles`** :
- R1280 — La case *Rester connecté sur cet appareil* garde la session ouverte sans limite d'inactivité, jusqu'à la durée maximale réglée par l'administrateur (30 jours par défaut). Ensuite, Kesh redemande nom et mot de passe. Les étapes « Pour vous connecter » (`:19-24`) mentionnent la case.
- R1281 — La case est décochée à chaque connexion ; le choix vaut pour ce navigateur seulement, pas pour vos autres appareils.
- R1282 — Ne cochez jamais la case sur un ordinateur partagé ou public.
- R1283 — La session prend fin plus tôt si vous vous déconnectez, si votre mot de passe est réinitialisé (mot de passe oublié, ou réinitialisation par l'administrateur), si l'administrateur désactive votre compte ou la fonction, ou après une restauration de sauvegarde. **Appareil perdu ou volé** : utilisez « Mot de passe oublié » (si l'envoi de courriels est configuré), ou demandez à l'administrateur de réinitialiser votre mot de passe ou de couper la fonction. L'écran n'offre pas de changement de mot de passe.
- R1284 — Aucun avertissement ne précède l'échéance : ce qui n'était pas enregistré est perdu. La case n'apparaît pas si l'administrateur a coupé la fonction. **Ne confondez pas** la case (à la connexion) et le bouton *Continuer ma session* de l'avertissement d'inactivité (qui prolonge une session ordinaire).

**Phrases rendues fausses, à réécrire dans la même passe** : `premiers-pas.tex:36` (R001, « Kesh ferme la session après une durée d'inactivité » : sauf si la case a été cochée) et `:38` (R002) ; ces deux phrases gardent leurs marqueurs. **Manuel d'administration, `securite.tex` § `sec:rester-connecte`** (livré par 2067a) : une phrase ajoute que l'écran de connexion offre la case (complète R1270).

Annexe « Ce qui a changé, version par version » du manuel utilisateur : entrée de la release qui embarque cette fiche. PDF régénérés (`make fr`) pour la vérification, **non commités** dans `story/…`. Vérification aplatie : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | grep -c 'Rester connecté sur cet appareil'`. Traductions DE, IT, EN : plus tard (CLAUDE.md, 4-ter). `premiers-pas.tex` est touché par `origin/docs/77-3-premiers-pas-et-onboarding` : le second arrivé résout, en gardant les deux intentions.

## Analyse de sécurité

Les menaces serveur (vol du jeton, rejeu, CSRF, `Secure`, HTTP, API) sont traitées dans **2067a**, § Analyse de sécurité (R-1 à R-10) ; elles valent pour cette fiche. Propres à l'écran :

| # | Menace | Traitement |
|---|---|---|
| R-1 | **Poste partagé.** | Case jamais cochée par défaut, jamais mémorisée ; phrase sous la case ; règle R1282 au manuel ; l'administrateur peut couper la fonction (la case disparaît). |
| R-2 | **Case affichée alors que la fonction est coupée** (écran ouvert avant la coupure). | Le serveur ignore `rememberDevice` (2067a, C4) : session ordinaire, `rememberDevice: false` en réponse ; `authState` suit la réponse, non la case. |
| R-3 | **Onglet ordinaire resté ouvert** dans le même navigateur, qui ferme la session marquée par `sessionIdle` (déconnexion au serveur) après N minutes. | Diffusion de `rememberDevice` par `BroadcastChannel` (S22, AC 6) ; sans `BroadcastChannel`, l'onglet resté ouvert garde l'ancien état jusqu'à son prochain `/me` (angle mort A-2). |
| R-4 | **XSS** sur la page. | Voir 2067a R-1 : le jeton de renouvellement est aussi dans le corps JSON, `HttpOnly` ne le protège pas d'une XSS ; la case n'aggrave pas ce chemin (une session ordinaire se prolonge déjà par le battement). Retrait du jeton du corps : hors périmètre, issue à ouvrir par l'orchestrateur. |

## Tests et mutations prévus

Vitest : `session-idle` ne démarre pas sous `rememberDevice` ; **test du layout** (`+layout.svelte`) : `rememberDevice` passe à vrai ⇒ `sessionIdle.stop()` appelé (tue « lu sous `untrack` ») ; diffusion aux onglets ; case décochée à chaque montage ; case masquée sans drapeau, affichée avec ; `rememberDevice` envoyé au `login` ; **`pollHealth` range `rememberDeviceEnabled`** (premier `/health` en échec, puis succès : la case apparaît) ; clés i18n des quatre catalogues.

Mutations (chacune doit faire rougir au moins un test nommé ; résultat au Dev Agent Record) :

| M | Mutation | Test tueur attendu |
|---|---|---|
| M1 | Frontend : `sessionIdle.start` sans condition | Vitest du layout, E2E (2) |
| M2 | Frontend : case initialisée à `true` | Vitest de la page, E2E (1) |
| M3 | `rememberDevice` lu sous `untrack` dans le `$effect` du layout | Vitest du layout (`stop()` appelé) |
| M4 | `pollHealth` ne range pas `rememberDeviceEnabled` | Vitest de `pollHealth` |
| M5 | Diffusion de `rememberDevice` aux onglets retirée | Vitest de la diffusion |
| M6 | Corps du `login` sans `rememberDevice` | Vitest de la page, E2E (2) |

## Recette visuelle

Captures (§ T6), thème clair, données de démonstration : connexion case décochée ; cochée ; absente. Jointes au Dev Agent Record et au prompt de la revue de code. Les captures de `website/img/vitrine/` et de la brochure ne montrent pas l'écran de connexion (à vérifier à la release, audit de documentation, point 1).

## Notes de version

> **Ajouté** — Connexion : case « Rester connecté sur cet appareil ». Cochée, la session de cet appareil ne se ferme plus pour inactivité, mais prend fin dans tous les cas après une durée maximale (30 jours par défaut, de 1 à 30 jours), réglée par l'administrateur dans *Administration → Paramètres → Session*, qui peut aussi désactiver la fonction. La session se ferme plus tôt à la déconnexion, à la réinitialisation du mot de passe, à la désactivation du compte ou de la fonction. (#2067)

## Angles morts assumés

- **A-1** — Pas d'avertissement avant l'échéance absolue : une saisie non enregistrée à cet instant est perdue (au plus une fois tous les D jours ; écrit R1284). Si cela gêne à l'usage, une issue.
- **A-2** — Navigateur sans `BroadcastChannel` : un onglet ordinaire resté ouvert peut fermer la session marquée après N minutes (R-3).
- **A-3** — Le libellé de la case et sa phrase restent en français dans toutes les langues (P-2, comme le reste de `/login`).
- **A-4** — Pendant une session marquée, la fenêtre de lecture de la restauration vaut le défaut de 60 minutes (S26).

## Règle de splitting préventif

Modules dont le **code de production** change : le socle du frontend hors `features/` (`app/stores`, `shared/utils`, `routes/login`, `routes/+layout.svelte`), compté comme un module, et les catalogues `kesh-i18n` (quatre locales). Deux modules : la règle ne s'impose pas. Cette fiche est la **moitié écran de connexion** du découpage décidé par le Project Lead le 2026-12-12 ; la moitié serveur est `2067a-rester-connecte-serveur.md`.

## Estimation jusqu'à la coupure du 2026-12-17 à midi

| Étape | Durée |
|---|---|
| Validation de la fiche (une passe complète, puis ciblée) | 2 à 4 h |
| Frontend (T1-T3) | 4 à 6 h |
| E2E, manuel, recette visuelle (T4-T6) | 3 à 4 h |
| Revue de code (2 passes) et remédiations | 3 à 5 h |
| Gates frontend et E2E complet (file comprise) | 2 à 4 h |
| **Total** | **14 à 23 h** |

Elle ne démarre qu'avec 2067a (au moins son code). **Si elle manque la coupure du 2026-12-17** : elle part en **v0.27.1**, release `c` sans migration (CLAUDE.md § Cadence), 2067a seule étant dans la v0.27.0 ; la fonction reste alors invisible dans l'interface jusqu'à la v0.27.1 (voir 2067a, « Ce que livre cette fiche »).

## Dev Notes

### Ce qu'il faut préserver

- La **sémantique d'aujourd'hui de toute session non marquée** côté navigateur : démarrage de `sessionIdle`, battement, avertissement, fermeture à N, message `login-session-idle`. Aucune assertion des tests existants ne change (AC 3).
- Le `$effect` du layout reste abonné à l'identifiant de l'utilisateur ; il s'abonne en plus à `rememberDevice`.
- Les messages de `/login` restent en repli français (P-2).

### Fichiers à toucher (UPDATE sauf mention)

`frontend/src/routes/login/+page.svelte` (+ test) ; `frontend/src/routes/+layout.svelte` (+ son test, `root-layout-session.test.ts`) ; `frontend/src/lib/app/stores/auth.svelte.ts` ; `frontend/src/lib/app/stores/session-idle.svelte.ts` (au plus un commentaire) ; `frontend/src/lib/shared/utils/api-client.ts` ; `frontend/src/lib/shared/utils/feature-flags.svelte.ts` ; `frontend/src/lib/shared/utils/api-health.svelte.ts` (+ son test) ; `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` ; `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`) ; `frontend/tests/e2e/remember-device.spec.ts` (NEW) ; `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex` ; `docs/manual/fr/chapitres/administration/securite.tex` (une phrase) ; annexe.

### Recoupements et intégration

- **`fix/2069-longueur-mot-de-passe`** ajoute **`passwordMinLength`** au drapeau de `feature-flags.svelte.ts` et aux **mêmes deux sites de lecture de `/health`** (`+layout.svelte`, `api-health.svelte.ts`) que cette fiche. **Règle d'intégration** : la seconde fusionnée résout en **gardant les deux drapeaux** (`rememberDeviceEnabled` et `passwordMinLength`) aux deux sites, et recompte les champs de `/health` et les « N champs » du manuel (sept si les deux entrent).
- **2067a** : prérequis (§ Dépendance).
- **Manuels** : `premiers-pas.tex` touché par `origin/docs/77-3-premiers-pas-et-onboarding` : le second arrivé résout.

### Marqueurs (commandes de vérification, à rejouer à T0)

```sh
git fetch -q origin
for r in $(git for-each-ref --format='%(refname)' refs/remotes); do git grep -hoE '% R[0-9]+' $r -- docs/manual; done | grep -oE '[0-9]+' | sort -n | uniq | tail -1   # 1268 le 2026-12-12
for r in $(git for-each-ref --format='%(refname)' refs/remotes | grep -v 2067); do git grep -hoE 'R12(69|[7-9][0-9])' $r -- docs _bmad-output; done | sort -u   # R1269 et R1285 (fiche de la 2069) ; R1270 à R1284 seulement comme réservation de la 2067 dans la fiche de la 2069
```

### Gates

CLAUDE.md § Test Locally First, volet frontend et E2E ; `mem-guard` et verrou ; E2E complet au dernier commit de code.

### Références

- `frontend/src/lib/app/stores/session-idle.svelte.ts` ; `frontend/src/routes/+layout.svelte:33-42`, `:84-90` ; `frontend/src/lib/shared/utils/api-health.svelte.ts:60-80` ; `frontend/src/routes/login/+page.svelte` ; `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex:6-45` ; `2067a-rester-connecte-serveur.md` (conception C1 à C9).

## Dev Agent Record

### Agent Model Used

(à remplir)

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-12 — Fiche issue du découpage de la 2067 (décision de Guy du 2026-12-12), par remédiation de la validation P1 de la fiche d'origine (Opus 5.5 ; 0/1/11/9, rapport `kesh-gate-logs/s2067/validation-P1.md`). Décisions de Guy du 2026-12-12 inscrites (Q1 à Q4, bouton renommé, découpage ; voir 2067a). Reçoit de la fiche d'origine : la case, `sessionIdle` conditionnel, E2E, manuel utilisateur, recette visuelle de l'écran de connexion. **Traitement des constats portés ici** : M4 (R001 et R002 de `premiers-pas.tex`, étapes de connexion) ; M5 (nom de clé i18n distinct, phrase qui distingue la case du bouton « Continuer ma session », R1284) ; M6 (S29 : `api-health.svelte.ts:73`, test du `pollHealth`) ; M7 (recoupement avec la 2069 aux deux sites de `/health`, règle d'intégration) ; M10 (la case et le manuel utilisateur ne partent qu'avec le serveur et le réglage de l'administrateur de 2067a) ; M11 (plus de geste de changement de mot de passe dans le navigateur) ; L1 (S26, `AdminRestorePanel`, comportement écrit) ; L5 (test du layout : `rememberDevice` lu hors `untrack`, `stop()` appelé) ; L6 (la spec E2E remet N à sa valeur). Marqueurs : R1280 à R1284 (recompte du 2026-12-12 sur 191 références). Validation P2 complète (Sonnet) à lancer, contexte frais, après cette remédiation.
