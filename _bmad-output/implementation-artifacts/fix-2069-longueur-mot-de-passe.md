# Correctif #2069 : les écrans de mot de passe appliquent la longueur réglée

Status: done

*Fiche rédigée le 2026-12-12, branche `fix/2069-longueur-mot-de-passe`, partie de `origin/main` à `550077842` (v0.26.1).
Correctif de comportement, **sans migration**, visé pour la v0.27.0 (milestone de l'issue #2069, bug, P3). Décision de Guy du
2026-12-12 : les écrans appliquent la longueur réglée ; R1013 de `configuration.tex` reçoit une demi-phrase (Q3).*

## Intention

Le serveur applique `KESH_PASSWORD_MIN_LENGTH` (8 à 128, défaut 12 ; `state.config.password_min_length`) à toute saisie d'un
mot de passe. Trois écrans imposent **12 en dur** :

- `/setup` : `frontend/src/lib/features/setup/SetupForm.svelte:39` ;
- création et réinitialisation d'un utilisateur : `frontend/src/routes/(app)/users/+page.svelte:17` ;
- récupération par e-mail : `frontend/src/lib/features/auth-recovery/ResetPasswordForm.svelte:29`.

Réglé à moins de 12, l'écran refuse un mot de passe que le serveur accepterait ; réglé à plus de 12, il laisse partir un
mot de passe que le serveur refuse ensuite. Sans effet sur les comptes. Après ce correctif, chaque écran accepte et refuse
**comme le serveur**, et dit la longueur réglée.

## Prémisses vérifiées au code (`550077842`)

| # | Prémisse | Preuve |
|---|---|---|
| P1 | Le serveur juge en code points Unicode, au défaut comme au réglage | `crates/kesh-api/src/auth/password.rs:113-126` : `password.chars().count() < min_length`, message `Le mot de passe doit contenir au moins {} caractères` ; vide ou blancs seuls refusés d'abord (`:114`) |
| P2 | Cinq sites serveur appellent `validate_password(…, state.config.password_min_length)` | `routes/setup.rs:108`, `routes/users.rs:197` (création), `routes/users.rs:462` (réinitialisation par un administrateur), `routes/auth.rs:659` (`PUT /api/v1/auth/password`, changement du sien), `routes/auth.rs:1259` (récupération par e-mail) |
| P3 | La config est bornée à 8..128, défaut 12, hors borne ou illisible → 12 avec avertissement | `crates/kesh-api/src/config.rs:858-872` |
| P4 | `GET /health` est public, rend 200 ou 503, et porte déjà deux réglages d'installation dans les **deux** branches | `routes/health.rs:25-60` (`forgotPasswordEnabled`, `smtpConfigured`) ; le manuel le dit : `monitoring-et-logs.tex` R019 « public », R015 « les cinq champs figurent dans les deux cas » |
| P5 | Le frontend lit `/health` à deux endroits, au boot et pendant l'état dégradé, et range les réglages dans le store `featureFlags` | `frontend/src/routes/+layout.svelte:76-92` ; `frontend/src/lib/shared/utils/api-health.svelte.ts:60-77` ; `frontend/src/lib/shared/utils/feature-flags.svelte.ts` (setters qui ignorent toute valeur de type inattendu, défaut sûr tant que `/health` n'a pas répondu) |
| P6 | Le layout racine ne charge `loadI18nMessages()` que **si l'utilisateur est connecté** (`+layout.svelte:68-70`) : sur `/setup` et `/reset-password`, `i18nMsg` rend donc toujours le **repli français** du code, même en DE, IT ou EN. Limitation connue, hors périmètre | `+layout.svelte:56-70` |
| P7 | `i18nMsg(key, fallback, args)` substitue `{ $x }` dans la valeur, catalogue ou repli (et consomme les marques FSI/PDI du backend) | `frontend/src/lib/shared/utils/i18n.svelte.ts:19-28` |
| P8 | Les deux textes d'aide sont des clés Fluent : `setup-password-min` et `auth-recovery-password-min`, « 12 » en dur, dans les quatre catalogues | `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` (fr : lignes 2806 et 2897 ; de, it, en : 2711 et 2802) |
| P9 | La page des utilisateurs n'utilise pas l'i18n : ses messages sont du français écrit dans le code (`:106`, `:240`) ; elle compare `.length` (unités UTF-16) alors que le serveur compte des points de code : un mot de passe d'émojis y passe à tort | `routes/(app)/users/+page.svelte:106,240` ; correction déjà faite à `/setup` (commentaire « CR Pass 1 ECH1-3 », `SetupForm.svelte:41-47`) et à la récupération (`ResetPasswordForm.svelte:43-44`) |
| P10 | Aucun écran n'appelle `PUT /api/v1/auth/password` (changement de son propre mot de passe) : pas de site frontend à corriger pour ce chemin | `grep` de `auth/password`, `change-password`, `changePassword` sous `frontend/src` : seuls `users/+page.svelte` (réinitialisation), `auth-recovery.api.ts` et ses types |
| P11 | Les tests figent « 12 » partout par construction du défaut ; aucun ne règle un autre minimum | voir § Inventaire |

## Conception

### D1 — Une seule source : `GET /health` porte `passwordMinLength`

Les trois écrans sont atteints avant toute connexion (`/setup`, `/reset-password`) ou depuis une page déjà servie ; seul
`/health` est public, déjà lu au boot par le layout racine, et déjà porteur de réglages d'installation (P4, P5). Pas de route
neuve.

- **Serveur** : `routes/health.rs` ajoute `"passwordMinLength": state.config.password_min_length` dans les **deux** branches
  (200 et 503), comme les deux champs voisins. Entier JSON, 8 à 128 (P3).
- **Contrat** : un champ ajouté à une réponse existante ne change rien pour un client qui l'ignore : **`c`**, sans
  avertissement ⚠️ (CLAUDE.md § *Versions de l'API*). `/health` n'est ni dans OpenAPI ni dans `docs/api-external.md`
  (vérifié : aucun `forgotPasswordEnabled` ni `smtpConfigured` dans ce guide) ; sa description est au manuel d'administration.
- **Divulgation** : `/health` est déjà public et `forgotPasswordEnabled` y dit déjà une politique d'installation. Le minimum
  est une borne **basse** dans une plage de 8 à 128, la même pour tous les comptes, et le serveur la dit déjà, sans authentification, dans son
  message de refus à qui tente un mot de passe trop court : `/setup` valide avant toute lecture de la base, sous limiteur de débit
  (`routes/setup.rs:100-111`, message de `password.rs:121`). Les autres routes exigent une session, et la récupération valide
  d'abord le jeton (`auth.rs:1242-1255`) ; il ne donne ni la politique de composition,
  ni une longueur réelle, ni un compte. Le minimum d'un mot de passe n'est pas un secret : le dire d'avance aide l'utilisateur
  et ne permet aucune attaque que la lecture du refus ne permette déjà. À faire figurer en revue (axe sécurité) et dans les
  angles morts.

### D2 — Un seul point d'entrée côté frontend

- **Store** : un module dédié `frontend/src/lib/shared/utils/password-policy.svelte.ts` (Q2, retenu par l'orchestrateur : le nom
  `featureFlags` ne dit pas un réglage numérique) porte `passwordMinLength` et son setter `setPasswordMinLength(value: unknown)`,
  qui n'accepte qu'un **entier dans 8..128** et ignore le reste (payload non fiable, même doctrine que les deux setters
  existants) : **une valeur invalide laisse le store inchangé**. Le store vaut **12 (le défaut du serveur)** tant qu'aucune
  valeur valide n'a été posée (D4) ; l'essentiel est **un seul** lieu.
- **Lecture** : les deux sites qui lisent `/health` (layout, `pollHealth`) appellent le setter, à côté des deux autres. Ils
  dupliquent déjà le décodage du corps ; **ne pas** refondre ce doublon ici (hors périmètre), mais ne pas le creuser : si le
  développeur voit un helper commun trivial (`applyHealthBody(body)`), il peut l'extraire dans le même geste (DRY) et les
  deux sites en profitent.
- **Calcul** : une fonction pure `isPasswordLongEnough(password, min)` (comptage en **points de code**, `[...password].length`),
  utilisée par les trois écrans, qui lui passent la valeur du store. Elle remplace les trois `MIN_*` et le `.length` UTF-16 de la page des utilisateurs (P9).
  Placée dans `frontend/src/lib/shared/utils/` à côté du store.

### D3 — Les trois écrans

- `SetupForm` et `ResetPasswordForm` : `passwordValid = $derived(isPasswordLongEnough(password, min))`, `min` étant la valeur
  du store (jamais `null`, D4) ; le texte d'aide devient
  `i18nMsg('setup-password-min', 'Au moins { $min } caractères.', { min })` (idem `auth-recovery-password-min`). Les deux
  catalogues de chaque locale passent à `… { $min } …` (fr : « Au moins { $min } caractères. », de : « Mindestens { $min }
  Zeichen. », it : « Almeno { $min } caratteri. », en : « At least { $min } characters. »). Le **repli** du code porte lui
  aussi `{ $min }` (P6 : c'est lui que l'écran affiche avant connexion). **Le repli d'erreur de `ResetPasswordForm.svelte:73`**
  (`i18nMsg('auth-recovery-password-min', 'Au moins 12 caractères.')`) devient `'Au moins { $min } caractères.'` avec `{ min }`,
  comme l'aide : même clé, même repli, une seule forme sous une clé (gardes `i18n-un-repli-par-cle` et
  `i18n-repli-divergent-actif`). Le type de `args` (`string | number`) suffit : `min` est toujours un nombre.
- Page des utilisateurs : les deux messages (`:106`, `:240`) deviennent `` `Le mot de passe doit contenir au moins ${min} caractères.` ``
  avec la valeur du store (toujours un nombre) ; le champ de création et celui de
  réinitialisation lisent le même store.
- Le message d'erreur du serveur (`VALIDATION_ERROR`) reste affiché tel quel là où il l'est déjà (`ResetPasswordForm`, `SetupForm`
  `:90`), il dit déjà la bonne longueur.

### D4 — Repli quand la lecture échoue ou n'a pas encore répondu : 12

**Décision de Guy du 2026-12-12 (Q1) : tant que l'écran n'a pas lu la longueur réglée, il applique 12, la valeur par défaut ;
le serveur reste juge.** Cette décision **remplace une première réponse** (repli permissif, donnée le même jour) fondée sur une
prémisse inexacte : la fiche supposait qu'un 503 sans corps laissait le store inconnu, alors que le layout lit le corps quel
que soit le code de statut (`res.json()` avant `if (!res.ok || …)`, `+layout.svelte`) et que le 503 de Kesh porte les mêmes
champs. La fenêtre « inconnu » réelle se réduit aux deux premières secondes qui précèdent la réponse, au délai dépassé et à
l'erreur réseau, cas où la soumission échouerait de toute façon. Seul `pollHealth` ignore le corps d'un 503
(`api-health.svelte.ts:59`, `if (!res.ok) return;`) : il ne pose rien et le store garde sa valeur.

- Le store vaut **12** à l'initialisation ; le setter ignore toute valeur invalide et ne remet jamais le store « à inconnu ».
  Les écrans n'ont donc **aucune variante « sans nombre »** : aucune clé neuve, aucun repli distinct, aucun `null` à brancher
  (types de `args` inchangés).
- **Angle mort écrit au manuel, non codé** (cas rare, ni comptes ni données faussés : CLAUDE.md § *Les cas rares s'écrivent*) :
  sur une installation réglée à **moins de 12**, un mot de passe de 8 à 11 caractères saisi dans les deux premières secondes,
  avant la réponse de `/health`, est refusé par l'écran ; on attend la réponse et l'on resaisit (T8).
- La valeur affichée change quand `/health` répond (réactivité `$state`) : aucun test ne suppose l'ordre d'arrivée.

## Critères d'acceptation

Chaque critère se prouve par un test nommé à la tâche correspondante. « Réglé à N » signifie `passwordMinLength = N` dans le
store (tests unitaires) ou `KESH_PASSWORD_MIN_LENGTH=N` au démarrage (E2E, test d'intégration serveur).

- **AC-1 — `/health` expose le réglage.** `GET /health` rend `passwordMinLength` = la valeur de `config.password_min_length`,
  en 200 **et** en 503 ; au défaut, 12 ; réglé à 8, 8 ; réglé à 16, 16.
- **AC-2 — Réglé à 8**, chaque écran (`/setup`, création d'un utilisateur, réinitialisation d'un utilisateur, récupération par
  e-mail) **accepte** 8 caractères, **refuse** 7, et son texte d'aide dit « 8 » (la page des utilisateurs n'a pas d'aide
  permanente : c'est son message de refus qui dit « 8 » ; écart amendé à la revue P1, L3).
- **AC-3 — Réglé à 16**, chaque écran **accepte** 16, **refuse** 15 (dont 12, 13, 14), et son texte d'aide dit « 16 » (page des
  utilisateurs : son message de refus, comme à l'AC-2).
- **AC-11 (ajouté à la revue P1, décision de portée « mêmes fichiers »)** — Un mot de passe fait seulement d'espaces est refusé
  par les trois écrans comme par le serveur (`validate_password`), quelle que soit sa longueur ; la page des utilisateurs dit
  « Le mot de passe ne peut pas être vide. » ; son message de longueur passe par une clé i18n `{ $min }` (quatre locales).
- **AC-4 — Défaut 12 inchangé** : 12 accepté, 11 refusé, aide « 12 », message de la page des utilisateurs identique à
  l'actuel (« Le mot de passe doit contenir au moins 12 caractères. »).
- **AC-5 — Points de code, pas unités UTF-16**, sur les trois écrans : réglé à 12, onze émojis refusés, douze acceptés (la page
  des utilisateurs rejoint les deux autres).
- **AC-6 — La lecture échoue** (pas de champ, valeur non entière, 7, 129, chaîne, `null`) : **le store reste inchangé** (12 s'il
  n'a jamais reçu de valeur valide, la valeur précédente sinon) ; l'écran applique cette valeur (décision de Guy du 2026-12-12,
  D4) : 12 accepté, 11 refusé, aide « 12 » ; le serveur reste juge et son message est montré.
- **AC-7 — Une seule source** : plus aucune constante de longueur minimale de mot de passe dans le frontend (`grep` de
  `MIN_PASSWORD` et `MIN_PASSWORD_LENGTH` vide hors tests) ; les trois écrans passent par la même fonction.
- **AC-8 — Les quatre catalogues** portent `{ $min }` pour `setup-password-min` et `auth-recovery-password-min`, aucun « 12 »
  restant dans ces deux valeurs ; **aucune clé neuve** ; les gardes i18n (`npm run lint-i18n-ownership`, `i18n-keys.test.ts`,
  `i18n-un-repli-par-cle`, `i18n-repli-divergent-actif`, `frontend/src/lib/shared/i18n-entrees-a-variables.test.ts`) passent, et
  les deux clés entrent dans la liste `cas` de « aucun placeholder ne survit au rendu » (`{ min: 12 }`).
- **AC-9 — Serveur inchangé hors `/health`** : les cinq sites de P2 ne changent pas ; `cargo test` des routes d'authentification
  et d'utilisateurs reste vert sans modification.
- **AC-10 — `/health` alimente le store, aux deux lecteurs.** Un test du layout racine avec `fetch` simulé (corps
  `{ …, "passwordMinLength": 8 }`, en 200 puis en 503) montre le store à 8 ; un test de `pollHealth` fait de même en 200. Retirer
  l'appel du setter dans `+layout.svelte` (ou dans `api-health.svelte.ts`) fait rougir ce test (mutation 9).

## Tâches (tests d'abord)

- [x] **T1 — Test serveur rouge** (`crates/kesh-api/tests/health_endpoint.rs`) : `passwordMinLength` présent en 200 et en 503,
  égal à la config ; un second cas avec une config réglée (`Config::from_fields_for_test`, `password_min_length` 8 puis 16,
  `config.rs:479-534`). Rouge avant T2.
- [x] **T2 — Serveur** : ajouter le champ aux deux branches de `routes/health.rs` ; mettre à jour le commentaire de tête du
  fichier (un champ de plus dans le contrat) ; commentaire de `routes/setup.rs:11` (« (12) » devient « longueur réglée »).
- [x] **T3 — Tests unitaires rouges de la fonction pure et du store** (`password-policy.svelte.test.ts`) :
  `isPasswordLongEnough` (8, 12, 16, émojis, blanc seul), store initial à 12 (**ce test s'isole** : il est le premier du fichier
  ou dans un `describe` à part rechargé par `vi.resetModules()` + import dynamique, car l'état du module persiste d'un `it` à
  l'autre, motif de `i18n.svelte.test.ts:93-96` ; une valeur remise à 12 par le setter ne prouve pas « jamais reçu de
  valeur » ; pas de fonction de réinitialisation exportée pour les seuls tests), setter qui accepte 8..128 entier et **laisse le
  store inchangé** pour 7, 129, `12.5`, `'12'`, `null`, `undefined` (AC-6, y compris après une première valeur valide).
- [x] **T4 — Tests de composants rouges, un fichier par écran** : `SetupForm.test.ts`, `ResetPasswordForm.test.ts`, et un test
  neuf pour la page des utilisateurs (créer, réinitialiser) ; chacun joue AC-2, AC-3, AC-4, AC-5, AC-6 en posant le store avant
  le rendu (et le **réinitialise à 12** entre deux cas, voir Piège). **Les cas existants restent verts sans retouche, parce que
  le store vaut 12 à l'initialisation** (D4) : `SetupForm.test.ts:44` (« submit is disabled when password < 12 chars »,
  `short-10ch`, 10 caractères, bouton désactivé : vrai à 12) et `ResetPasswordForm.test.ts:47` (`court`, 5 caractères, bouton
  désactivé : vrai à 12) ne posent pas le store ; `valid-12-chars-pw` (17 caractères) reste valide. Le développeur le
  **vérifie en les rejouant avant tout autre changement de test**.
- [x] **T4-bis — Test du branchement de `/health` (M3)** : test du layout racine (`+layout.svelte`, `fetch` simulé, corps avec
  `passwordMinLength: 8`, en 200 et en 503) et de `pollHealth` (200) : le store vaut 8. **S'appuyer sur le simulacre existant** de
  `frontend/src/routes/root-layout-session.test.ts` (il simule déjà `fetch` avec `{ ok: true, json: () => … { db: true } }` et
  `i18n.svelte`) : étendre ce fichier ou reprendre son montage, sans le dupliquer (DRY). Rouge si l'appel du setter manque
  (mutation 9). Aucun test unitaire ne couvre aujourd'hui ce câblage pour les flags voisins (`grep` de
  `forgotPasswordEnabled` sous `*.test.ts` vide) : ce test est neuf, et il ne dépend pas d'un E2E.
- [x] **T5 — Frontend** : module `password-policy.svelte.ts` (store à 12, setter, fonction pure, D2) ; lecture dans `+layout.svelte` et `api-health.svelte.ts` ; trois écrans
  (D3), repli (D4) ; supprimer les trois constantes et leurs commentaires « limitation, v0.2 fix » (`SetupForm.svelte:35-39`,
  `ResetPasswordForm.svelte:26-29`) ; corriger la doc de `auth-recovery.api.ts:35` (« ≥ 12 chars » → « ≥ longueur réglée »).
- [x] **T6 — Catalogues** : les deux clés, quatre locales (P8) ; ajouter `setup-password-min` et
  `auth-recovery-password-min` (`{ min: 12 }`) à la liste `cas` de `i18n-entrees-a-variables.test.ts` (« aucun placeholder ne
  survit au rendu ») ; recompter `sitesTotal` de `i18n-keys.test.ts` s'il bouge (aucune clé ni site neuf : il ne devrait pas).
- [ ] **T7 — E2E** *(non joué par le développeur : l'E2E complet tourne sur le serveur d'exécution, mandat de l'orchestrateur)* (`frontend/tests/e2e/users.spec.ts:97`, `setup.spec.ts`, `password-recovery.spec.ts`) : au défaut, rien ne
  change (12 ; mots de passe de 15 à 23 caractères). Un E2E d'un réglage ≠ 12 exigerait un serveur relancé à une autre valeur ;
  **non demandé** (le smoke de la CI ne couvre pas non plus), les AC-2 et AC-3 se prouvent aux tests de composants. Le dire au
  Dev Agent Record. La suite complète tourne en local avant le push (CLAUDE.md § *E2E*).
- [x] **T8 — Manuel** (voir ci-dessous).
- [x] **T9 — Recette visuelle** : captures de l'aide et du refus aux trois écrans, thème clair, base de démonstration, au défaut
  puis, serveur relancé sur une base jetable, à 8 et à 16 ; dans `kesh-gate-logs/`, jointes au Dev Agent Record.
- [ ] **T10 — Gates** *(ciblés et frontend faits, voir Dev Agent Record ; gate complet `scripts/test-fast.sh` : serveur d'exécution, mandat de l'orchestrateur)* : ciblé en cours de route (`cargo nextest run -E 'binary(health_endpoint)'`, `npm run test:unit` des
  fichiers touchés) ; complet au push (`scripts/test-fast.sh`, `npm run check`, `npm run lint-i18n-ownership`,
  `npm run test:unit`, `npm run build`), base remise à zéro avant.

## Inventaire clos des sites qui codent une longueur minimale de mot de passe

Relevé par `grep -rniE "MIN_PASSWORD|minlength|min_length|passwordMin|PASSWORD_MIN"` sur `frontend/src`, `frontend/tests`,
`crates`, `docs/api-external.md`, puis `\b12\b` voisin de « caractères », « chars », « Zeichen », « caratteri » ; à **recompter**
par le développeur avant la remédiation (CLAUDE.md § *Recompter*). Aucun `minlength` HTML dans le frontend (relevé vide).

| Site | Verdict |
|---|---|
| `SetupForm.svelte:35-39` constante, `:47` validation, `:177` aide | **change** (D3) |
| `ResetPasswordForm.svelte:26-29`, `:44`, `:73` (repli d'erreur), `:200` | **change** (D3) ; le repli `:73` suit la clé |
| `users/+page.svelte:17`, `:106`, `:240` | **change** (D3 ; passe aux points de code) |
| `auth-recovery.api.ts:35` (commentaire « ≥ 12 chars ») | **change** (texte) |
| `config.rs:702` (`admin_password_len < 12`, mot de passe de `KESH_ADMIN_PASSWORD`), `.env.example:177-178` (« Distinct du KESH_ADMIN_PASSWORD 12 chars »), manuel `configuration.tex:153` R986, `:175` R985, `:242` R907 R1007 (« 12 caractères au moins »), `installation.tex:248` R024, `premier-demarrage.tex:379`, `docs/testing.md:378` | **ne change pas** : règle **distincte**, longueur **fixe de 12** du mot de passe d'amorçage `KESH_ADMIN_PASSWORD`, indépendante de `KESH_PASSWORD_MIN_LENGTH` ; ne **pas** la « corriger » ; ses phrases du manuel restent vraies |
| `crates/kesh-api/README.md:136` (`POST /auth/change-password`, « ≥ 12 caractères », manqué par le premier grep faute de la forme « ≥ 12 »), `docs/kesh-specifications.txt:150` et `:152` (« 12 caractères minimum ») | **change** (texte : longueur réglée, 12 par défaut) ; relevé refait sur la valeur (revue P2, L2) : `≥ ?12`, `12 caract`, `au moins 12`, `12 chars` sur tout le dépôt hors `node_modules`, `target`, `_bmad-output`, PDF |
| `frontend/docs/E2E_TESTING_BEST_PRACTICES.md:312` (exemple d'assertion « au moins 12 caractères ») | **ne change pas** : exemple au réglage par défaut |
| `mise-a-jour-de-kesh.tex:718` (« trois écrans gardent 12 en dur ») | **ne change pas** : historique de la 0.13.0, daté ; il sort de l'annexe par la règle des 15 versions |
| `locales/{fr,de,it,en}-CH/messages.ftl` : `setup-password-min`, `auth-recovery-password-min` (8 lignes) | **change** (`{ $min }`) |
| `crates/kesh-api/src/routes/setup.rs:11` (commentaire de module « (12) ») | **change** (texte : « longueur réglée ») |
| `routes/health.rs` | **change** (champ ajouté) |
| `config.rs:228,479-534,858-872`, `routes/{setup,users,auth}.rs` (appels de `validate_password`), `auth/password.rs:113-126` | **ne change pas** : c'est la source de vérité, déjà correcte |
| `config.rs` tests (`:1957`, `:2020`, `:2155`, `:2893-2938`), `password.rs` tests (`validate_password("…", 12)`) | **ne change pas** : ils testent le réglage et le défaut côté serveur |
| `SetupForm.test.ts:44` (« < 12 chars »), `:66-140` (`valid-12-chars-pw`), `ResetPasswordForm.test.ts:26,62`, `auth-recovery.api.test.ts:88` | **ne change pas** : valides au défaut, mots de passe longs ; les nouveaux cas s'ajoutent à côté |
| `frontend/tests/e2e/users.spec.ts:97` (« au moins 12 caractères ») | **ne change pas** : serveur E2E au défaut, message conservé (AC-4) |
| `frontend/tests/e2e/setup.spec.ts:36,81`, `password-recovery.spec.ts` | **ne change pas** : mots de passe de 15 à 23 caractères |
| `docs/manual/fr/.../configuration.tex` R915 (variable) | **ne change pas** : devient vrai (T8) |
| `configuration.tex:287` R1013 (portée) | **change** (Q3, décidée) : demi-phrase sur la récupération par e-mail (T8) |
| `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex:69` (« Un mot de passe compte 12 caractères au moins. Si la personne qui a installé Kesh a fixé un minimum plus élevé… »), `docs/manual/fr/chapitres/administration/premier-demarrage.tex:15` (« mot de passe fort (≥ 12 caractères) ») | **change** (T8) : promesses fausses une fois le correctif livré (réglage à 8 : l'écran accepte 8) ; à écrire « la longueur réglée (12 par défaut) », avec « plus élevé **ou plus bas** » en `premiers-pas.tex:69` |
| `docs/user-guide/fr/getting-started.md:18` (« mot de passe robuste (≥ 12 caractères) ») | **change** (T8) : même promesse, « la longueur réglée (12 par défaut) » |
| `docs/manual/fr/.../monitoring-et-logs.tex` (tableau et phrases « cinq champs ») et `installation.tex:207` (exemple de réponse) | **change** (T8) : `/health` gagne un champ |
| Manuels DE, IT, EN (`docs/manual/{de,it}/README.md` seuls ; `docs/manual/en/` : brochure et fiche technique) | **ne change pas** : `grep` de « 12 caractères », « ≥ 12 », « 12 Zeichen », « 12 caratteri », « 12 characters », « at least 12 » : vide ; aucun corps de manuel traduit, `smtpConfigured` absent (traductions « plus tard », CLAUDE.md § 4-ter) |
| Brochure et fiche technique (`docs/manual/{fr,en}/marketing-brochure.tex`, `datasheet.tex`), `website/` (FR et `en/`), `README.md` | **ne change pas** : même relevé, vide ; aucune phrase ne cite la longueur d'un mot de passe |
| `crates/kesh-api/README.md:153-157` (section `GET /health`) | **change** (texte) : elle décrit `{ "status": "ok", "database": "connected" }` et `{ "status": "degraded", "database": "disconnected" }`, forme déjà fausse (le champ est `db`, booléen, depuis la story 10.3, et trois champs manquent) ; le contrat de `/health` bouge dans cette PR : la corriger aux champs réels (`status`, `db`, `version`, `forgotPasswordEnabled`, `passwordMinLength`, `smtpConfigured`, dans les deux branches 200 et 503), relus à `health.rs` (promesse fausse : CLAUDE.md § *Qualité du code*, sans issue) |
| `.env.example`, `docs/testing.md` | **ne change pas** : citent `smtpConfigured`, non le champ neuf ; `.env.example:177-178` : voir la ligne `config.rs:702` ci-dessus, la ligne `KESH_PASSWORD_MIN_LENGTH=12` reste vraie |
| Écrans sans saisie de mot de passe neuf (page de connexion) | **ne change pas** : le login ne vérifie aucune longueur, il compare au hachage |
| `PUT /api/v1/auth/password` | **ne change pas** : serveur seul, aucun écran (P10) |

## Recoupement avec la story 2067 (`story/2067-rester-connecte`, même v0.27.0)

Les deux stories touchent les mêmes lieux. Fiche de la 2067 : `git show origin/story/2067-rester-connecte:_bmad-output/implementation-artifacts/2067-rester-connecte.md`.

| Lieu | 2069 | 2067 (« le champ de la story 2067 ») |
|---|---|---|
| `crates/kesh-api/src/routes/health.rs` (les **deux** `json!`, 200 et 503) | ajoute `passwordMinLength` | ajoute son champ dans les deux branches |
| `frontend/src/routes/+layout.svelte` (lecture de `/health`, même bloc `try`) | appelle `setPasswordMinLength` | lit son champ |
| `frontend/src/lib/shared/utils/api-health.svelte.ts` (`pollHealth`) | appelle le setter | à vérifier à l'intégration s'il y touche aussi |
| `monitoring-et-logs.tex` (tableau, « cinq champs » R015, exemple JSON) et `installation.tex:207` | ligne R1269, décompte, exemples | ligne de son champ (marqueur pris dans sa plage), décompte, exemples |

**Règle d'intégration** (CLAUDE.md § *Fusions et fichiers communs* : le second arrivé résout dans sa branche, jamais dans `main`) :
la seconde story fusionnée résout en **gardant les deux champs** ; elle **recompte les champs** de `/health` d'après ce que
`main` porte déjà (« six » si seule l'une des deux y est, « sept » si les deux) ; elle remet l'**ordre alphabétique** des clés dans
les exemples JSON et dans le tableau (`passwordMinLength` précède `smtpConfigured` ; le champ de la 2067 se place selon son nom) ;
elle recompte aussi le texte « Les … champs figurent dans les deux cas ». Aucun nom du champ de la 2067 ne se présume ici :
la règle vaut pour tout champ qu'elle ajoute. La 2069 ne touche pas `feature-flags.svelte.ts` (module dédié, Q2) ; si la 2067
le touche, aucun recoupement de ce côté. **Marqueurs** : 2069 prend R1269 et R1285, recontrôlés libres au développement sur
toutes les branches distantes, **fiche de la 2067 comprise** (sa plage, réservée sur sa branche, ne se recoupe pas avec eux).
L'orchestrateur signale ce recoupement à la 2067, dont la fiche doit écrire la même règle.

## Tests et mutations

Mutations à jouer, chacune devant rougir au moins un test, puis être annulée avec `touch` du fichier restauré (binaire périmé
sinon) :

1. `health.rs` : retirer le champ de la branche 503 seule → T1 rouge.
2. `health.rs` : mettre `12` en dur à la place de la config → le cas « réglé à 16 » rougit.
3. Setter : accepter 7 ou 129 → T3 rouge.
4. `isPasswordLongEnough` : `password.length` au lieu de `[...password].length` → AC-5 rouge, **sur les trois écrans**.
5. Chaque écran, tour à tour : remettre `12` en dur → ses cas AC-2 et AC-3 rougissent (un écran restant vert prouve un test
   qui ne l'atteint pas).
6. Page des utilisateurs : remettre l'ancien `.length` seul → AC-5 rouge.
7. Store : l'initialiser à une autre valeur que 12, ou laisser le setter le remettre à « inconnu » sur une valeur invalide →
   AC-6 rouge, et AC-4 ou les deux tests existants (`SetupForm.test.ts:44`, `ResetPasswordForm.test.ts:47`) rouges.
8. Catalogue : remettre un « 12 » dans une locale → AC-8 rouge.
9. **Câblage de `/health`** : retirer l'appel de `setPasswordMinLength` dans `+layout.svelte`, puis dans
   `api-health.svelte.ts`, tour à tour → le test de T4-bis (AC-10) rougit ; sans lui tout reste vert et les écrans restent à 12
   en production.

## Tâche « manuel » (décision du 2026-12-01 : toute règle visible s'écrit au manuel)

- **R1013** (`configuration.tex:287`, « La longueur minimale s'applique à la création d'un utilisateur, au changement de mot
  de passe, à sa réinitialisation et à l'écran `/setup` ») : devient **vrai** (création, réinitialisation, `/setup` : écrans
  corrigés ; changement du sien : route serveur, sans écran, P10). Il **omettait** la récupération par e-mail, que le serveur
  (`auth.rs:1259`) et l'écran appliquent : **Q3, décidée par Guy le 2026-12-12**, l'allonge d'une demi-phrase (« … et à la
  récupération du mot de passe par e-mail »). Garder le marqueur `R1013`.
- **Phrases de longueur devenues fausses (M4)** : `premiers-pas.tex:69` et `premier-demarrage.tex:15` (voir l'inventaire) se
  réécrivent « la longueur réglée (12 par défaut) » ; idem `docs/user-guide/fr/getting-started.md:18`. Ne pas toucher les
  phrases de `KESH_ADMIN_PASSWORD` (12 fixe, règle distincte) ni l'historique `mise-a-jour-de-kesh.tex:718`.
- **Angle mort au manuel** (D4), en une phrase, près de R1013 ou de `premiers-pas.tex:69` : sur une installation réglée à moins
  de 12, un mot de passe plus court que 12 saisi dans les deux premières secondes après l'ouverture de l'écran est refusé tant
  que Kesh n'a pas lu la longueur réglée ; on attend un instant et l'on resaisit.
- **Obligatoire, parce que le contrat de `/health` bouge** : le manuel décrit ce corps avec un décompte
  (`monitoring-et-logs.tex` : exemple de réponse `:69`, « La réponse porte cinq champs » `:75`, ligne par champ R010 à R014,
  « Les cinq champs figurent dans les deux cas » R015) et `installation.tex:207` en cite un autre exemple. Ajouter une ligne
  `passwordMinLength` (« La longueur minimale d'un mot de passe réglée sur ce serveur »), passer à « six champs » aux deux
  endroits (**« sept » si le champ de la story 2067 est déjà dans `main` : voir § Recoupement avec la story 2067**), mettre à
  jour les deux exemples JSON : **l'ordre des clés est alphabétique** (`serde_json` sans la fonction `preserve_order` :
  `indexmap` figure dans `Cargo.lock` pour d'autres crates, mais `serde_json::Map` reste un `BTreeMap`), donc `passwordMinLength` s'insère **entre `forgotPasswordEnabled` et `smtpConfigured`** dans
  `monitoring-et-logs.tex:69` et `installation.tex:207`. **Marqueurs** : les lignes existantes gardent les leurs (la série locale R010 à R020 de
  `monitoring-et-logs.tex` et les R1xxx coexistent déjà dans les chapitres) ; **la ligne neuve du tableau prend R1269** (marqueur
  global, comme R1013 de `configuration.tex` ; deux séries dans un tableau sont acceptées) ; **l'angle mort de D4** (règle visible
  neuve : refus de l'écran dans les deux premières secondes) **prend son propre marqueur, R1285**, hors du bloc R1270-R1284 que
  réserve la 2067. Les deux numéros se **revérifient au développement** sur toutes les branches distantes (commande ci-dessous) ;
  s'ils sont pris, prendre les suivants libres, hors du bloc de la 2067. Le plus haut marqueur **employé** sur toutes les branches distantes au 2026-12-12 est **R1268** (la 77-19 réserve en plus la plage R1300-R1549, la 2067 R1270-R1284), **marqueurs
  secondaires compris** (recompté sur 181 références distantes : l'ancien motif `'% R[0-9]{4,5}\b'` ne voyait que le premier
  marqueur d'une ligne, par exemple `% R907 R1007`) ; **R1269 est libre**. Prendre à partir de R1269 **après avoir recompté**
  avec tous les marqueurs d'une ligne : `for b in $(git for-each-ref --format='%(refname)' refs/remotes/origin); do git grep -h
  '%[^%]*R[0-9]' $b -- docs/manual | grep -oE 'R[0-9]{3,5}\b'; done | sed 's/R//' | sort -n | tail -1`. Les marqueurs `R010` à `R020`
  se référencent peut-être dans un fichier de contrôle : chercher `R015` hors `.tex` avant de renuméroter quoi que ce soit.
- **Contrôle du `.tex`, non du PDF** : sur `fix/…`, seul le `.tex` change et les PDF ne se commitent pas ; ils se régénèrent à
  la release (CLAUDE.md § *Fusions et fichiers communs*, 4-bis). Le développeur contrôle donc la source (`grep -nE "cinq
  champs|cinq" monitoring-et-logs.tex` ne laisse rien de périmé). Le PDF du dépôt dit encore « cinq champs » (version 0.26.1) : c'est
  attendu jusqu'à la release, dont la régénération (`make fr`) et le contrôle au PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr
  -s ' '`) sont la garde contre un PDF resté périmé. La revue peut compiler `make fr` en local, sans commiter le résultat.
- Contrôle de clôture : `grep -rnE "12 caract|≥ 12|12 chars" docs/manual/fr docs/user-guide` ne laisse que les phrases de
  `KESH_ADMIN_PASSWORD` (R986, R985, R907/R1007, R024, `premier-demarrage.tex:379`) et l'historique de `mise-a-jour-de-kesh.tex`.

## Notes de version (v0.27.0, sans migration)

- **Corrigé** : les écrans qui demandent un mot de passe (installation, création et réinitialisation d'un utilisateur,
  récupération par e-mail) appliquent la longueur minimale réglée par `KESH_PASSWORD_MIN_LENGTH`, au lieu de 12 en dur, et
  l'affichent (#2069).
- **API** : `GET /health` ajoute le champ `passwordMinLength` (entier, 8 à 128). Ajout sans effet pour un client qui l'ignore.
- Aucune migration. Aucune action de l'administrateur : au défaut (12), rien ne change.

## Angles morts assumés

- **Mot de passe fait seulement d'espaces sur `/setup` et l'écran de récupération** (revue P3, N1) : ces deux écrans le refusent en désactivant le bouton et en marquant le champ, sans message « vide » propre ; l'aide « Au moins N caractères » reste affichée. La page des utilisateurs, elle, dit « Le mot de passe ne peut pas être vide. ». Le serveur refuse de toute façon (`password.rs:114`). Cas rare, sans effet sur les données : écrit ici, non codé (CLAUDE.md § *Les cas rares s'écrivent*).
- **Réglage modifié à chaud** : la valeur se lit au boot et à chaque épisode dégradé ; un administrateur qui change la variable
  doit de toute façon **relancer** le serveur, et un onglet ouvert depuis avant garde l'ancienne valeur jusqu'au rechargement.
  Le serveur juge. Cas rare sans effet sur les données : une phrase au manuel, pas de code (CLAUDE.md § *Les cas rares
  s'écrivent*).
- **Écran avant la réponse de `/health`** : l'écran applique 12 (D4, décision de Guy du 2026-12-12) ; sur une installation réglée
  à moins de 12, un mot de passe de 8 à 11 caractères saisi dans les deux premières secondes est refusé par l'écran. Écrit au
  manuel (T8), non codé.
- **Réglé au-dessus de 12, saisie avant la lecture** (revue P1, L5) : un mot de passe de 12 à N-1 caractères saisi avant la
  réponse de `/health` passe l'écran puis le serveur le refuse avec son message ; écrit au manuel (R1285), non codé.
- **`pollHealth` ne lit pas le corps d'un 503** (revue P1, L7, `api-health.svelte.ts`, `if (!res.ok) return;`) : si le premier
  `/health` du layout a expiré, la longueur réglée n'arrive qu'au retour de la base. Impact nul (base injoignable : aucun mot de
  passe ne s'enregistre), conforme à D4 ; non codé.
- **Blancs où JS et Rust divergent** (`\s` JS contre `char::is_whitespace`), dans les deux sens (revue P2, L1) : l'écran refuse
  U+FEFF, que le serveur accepte ; il laisse passer U+0085, que le serveur refuse (400). Cas pathologique sans effet sur les
  données, écrit et non codé.
- **`KESH_ADMIN_PASSWORD`** : longueur fixe de 12 (`config.rs:702`), règle distincte, hors périmètre (inventaire).
- **Divulgation** : le minimum est lisible par quiconque atteint `/health` ; il l'est déjà dans le refus du serveur, sans authentification à `/setup` (D1, `setup.rs:100-111`).
- **Textes avant connexion toujours en français** (P6) : limitation existante et distincte ; les clés 4 locales servent après
  connexion et à l'avenir ; aucune issue à ouvrir ici sans vérifier qu'elle n'existe pas (`gh issue list --state all`, mots
  « i18n public »).
- **Doublon de décodage de `/health`** (layout et `pollHealth`) : conservé, hors périmètre.
- **Tests E2E à un réglage ≠ 12** : non écrits (T7).

## Questions au Project Lead (décidées le 2026-12-12)

- **Q1 — Repli quand `/health` n'a pas répondu ou est illisible : 12.** Décision de Guy du 2026-12-12 : tant que l'écran n'a pas
  lu la longueur réglée, il applique **12, la valeur par défaut** ; le serveur reste juge. Elle **remplace une première réponse**
  (repli permissif) donnée sur une prémisse inexacte, que la passe P1 a corrigée : le layout lit les champs de `/health` même
  sur un 503, la fenêtre « inconnu » se réduit aux deux premières secondes, au délai dépassé et à l'erreur réseau. Le cas d'une
  installation réglée à moins de 12, avec saisie dans les deux premières secondes, est un angle mort écrit au manuel, non codé.
- **Q2 — Où range-t-on la valeur ? Module dédié `password-policy.svelte.ts`.** Retenu par l'orchestrateur (question technique ;
  le nom `featureFlags` ne dit pas un réglage numérique).
- **Q3 — R1013 nomme aussi la récupération par e-mail.** Décision de Guy du 2026-12-12 : demi-phrase « … et à la récupération du
  mot de passe par e-mail » dans cette PR.
- **Q4 — Pas d'E2E à un réglage ≠ 12.** Retenu par l'orchestrateur (question technique) : AC-2 et AC-3 se prouvent aux tests de
  composants, le branchement de `/health` au test de T4-bis, le serveur au test d'intégration de T1.

## Dev Notes

- **Nature** : correctif de comportement, une issue, une fiche (CLAUDE.md § *Cadence*). Modules touchés : `kesh-api` (une
  ligne de `/health`), frontend (store, trois écrans, deux lecteurs de `/health`), `kesh-i18n` (deux clés ×4) : trois
  modules, sous la borne de cinq du splitting préventif.
- **Branche** : `fix/2069-longueur-mot-de-passe` ; commits à chaque étape (test rouge, correctif, manuel), poussés sur cette
  branche seule. Messages `refs #2069`, **aucun mot-clé de fermeture**, contrôle avant la PR :
  `git log origin/main..HEAD --format=%B | grep -niE '\b(close[sd]?|fix(e[sd])?|resolve[sd]?) #[0-9]'`.
- **Fichiers touchés attendus** : `crates/kesh-api/src/routes/health.rs`, `crates/kesh-api/src/routes/setup.rs` (commentaire),
  `crates/kesh-api/tests/health_endpoint.rs` (son `test_config()` est aujourd'hui fixe à 12 : à paramétrer pour T1),
  `crates/kesh-api/README.md` (section `/health`), `frontend/src/routes/+layout.svelte`,
  `frontend/src/lib/shared/utils/api-health.svelte.ts`, le store et la fonction pure (module neuf `password-policy.svelte.ts`, Q2 ; `feature-flags.svelte.ts` n'est pas touché),
  `SetupForm.svelte`, `ResetPasswordForm.svelte`, `routes/(app)/users/+page.svelte`, `auth-recovery.api.ts`, les quatre
  `messages.ftl`, les tests de composants, `monitoring-et-logs.tex`, `installation.tex`.
- **Piège** : le store est un `$state` de module, sûr seulement en CSR (`ssr = false`) ; les tests doivent le **réinitialiser**
  entre deux cas (l'état persiste d'un `it` à l'autre : voir le commentaire de `i18n.svelte.test.ts:93-96`).
- **Piège** : `i18nMsg` ne substitue qu'avec le motif `{ $min }` (espaces et `$` compris, `i18n.svelte.ts:27`) ; un catalogue
  écrit `{$min}` ne fait pas une faute, mais le repli du code doit reprendre exactement la forme du catalogue.
- **Revue** : prompt de passe versionné à côté de la fiche, axes à déclarer exercés ou non ; il **nomme le manuel**
  (`docs/manual/`, PDF aplati compris) et l'axe sécurité (D1).
- **Fusions et fichiers communs** : recoupement avec la story 2067 sur `/health` (§ Recoupement avec la story 2067) ; le second
  arrivé résout dans sa branche, garde les deux champs et recompte.
- **Hors périmètre** : refonte du décodage de `/health`, i18n avant connexion, politique de composition du mot de passe,
  changement de la longueur par l'interface (la variable reste une variable d'environnement).

## Change Log

- 2026-12-12 : fiche rédigée (création), prémisses relues au code à `550077842`. Validation à lancer (Review Iteration Rule :
  contexte frais, modèle alterné ; première passe jamais ciblée).
- 2026-12-12 : **validation, passe P1** (complète, Opus, contexte frais ; rapport `kesh-gate-logs/fix2069/validation-P1.md`) :
  0 CRITICAL, 0 HIGH, 4 MEDIUM, 6 LOW. Décisions de Guy du 2026-12-12 : Q1 = repli à 12 (remplace une première réponse, repli
  permissif, donnée sur une prémisse inexacte : le layout lit les champs de `/health` même sur un 503) ; Q3 = demi-phrase sur
  R1013 ; Q2 (module `password-policy`) et Q4 (pas d'E2E ≠ 12) retenus par l'orchestrateur. **Remédiation** : M1 (plus de texte
  sans nombre, aucune clé neuve, `:73` et la page des utilisateurs suivent `min`, gardes nommées, deux clés ajoutées à la liste
  `cas`) ; M2 (`SetupForm.test.ts:44` et `ResetPasswordForm.test.ts:47` restent verts, store initialisé à 12) ; M3 (AC-10,
  T4-bis, mutation 9) ; M4 (`premiers-pas.tex:69` et `premier-demarrage.tex:15` à l'inventaire et à T8, plus
  `docs/user-guide/fr/getting-started.md:18`, trouvé au grep ; relevé DE/IT/EN, brochure, fiche technique, site, README : vide) ;
  L1 (`KESH_ADMIN_PASSWORD`, `config.rs:702`, R1007 et autres : règle distincte, « ne change pas ») ; L2 (ordre alphabétique
  des exemples JSON) ; L3 (`setup.rs:100-111` cité) ; L4 (AC-6 : « store inchangé ») ; L5 (prémisse de Q1 corrigée, D4) ;
  L6 (recomptage des marqueurs secondaires : maximum R1268, R1269 libre). Passe P2 complète (Sonnet) à lancer.
- 2026-12-12 : **validation, passe P2** (complète, Sonnet, contexte frais ; rapport `kesh-gate-logs/fix2069/validation-P2.md`) :
  0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW (+ L5 sans conséquence). **Remédiation** : M1 (section « Recoupement avec la story 2067 »
  et règle d'intégration : garder les deux champs, recompter « six » ou « sept », ordre alphabétique ; point aux Dev Notes) ;
  L1 (`crates/kesh-api/README.md:153-157` à l'inventaire, « change », décrit faux) ; L2 (R1269 pour la ligne du tableau, R1285
  pour l'angle mort de D4, à revérifier ; R1269 et R1285 libres au 2026-12-12 sur toutes les branches distantes, plus haut marqueur employé R1268, plages réservées de la 2067 et de la 77-19 exclues) ;
  L3 (T8 contrôle le `.tex`, le PDF se régénère à la release) ; L4 (test « store initial à 12 » isolé) ; L5 (T4-bis s'appuie sur
  `root-layout-session.test.ts`). Passe ciblée sur ce commit à lancer (modèle différent de Sonnet).
- 2026-12-12 — Validation P3 **ciblée** (Haiku, contexte frais, diff `356adf9ae..70d6ac7db` ; 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 3 LOW ; rapport `kesh-gate-logs/fix2069/validation-P3.md`). Prémisses relues au code par l'orchestrateur
  (`i18n.svelte.test.ts:93-96` porte le motif `vi.resetModules()` ; `Cargo.lock` : `indexmap` présent, mais `serde_json`
  1.0.157 n'en dépend pas et aucun `Cargo.toml` n'active `preserve_order`). Remédiation de l'orchestrateur, texte seul :
  M-1 (le recoupement présumait du contenu de la fiche 2067 — marqueur R1283, champ conditionné à des décisions désormais
  prises) : règle d'intégration rendue générale, sans numéro ni nom tiré de la 2067 ; L-1 référence du motif corrigée
  (`i18n.svelte.test.ts`) ; L-2 prémisse `indexmap` corrigée, conclusion inchangée ; L-3 fichiers touchés alignés sur Q2
  (module neuf `password-policy.svelte.ts`, `feature-flags.svelte.ts` non touché). Passe ciblée P4 (Sonnet) à suivre.
- 2026-12-12 — Validation P4 **ciblée** (Sonnet, contexte frais, diff `70d6ac7db..a398c698c` ; 0 CRITICAL, 0 HIGH,
  0 MEDIUM, 1 LOW ; rapport `kesh-gate-logs/fix2069/validation-P4.md`) : aucune affirmation fausse. Le LOW (« maximum
  R1268 » à lire comme le plus haut marqueur employé, hors plages réservées) est du texte : corrigé par l'orchestrateur,
  vérifié par grep, sans passe de plus. **Validation terminée.** Tendance : P1 Opus 0/0/4/6 → P2 Sonnet 0/0/1/5 → P3
  Haiku ciblée 0/0/1/3 → P4 Sonnet ciblée 0/0/0/1. Statut `ready-for-dev`.
- 2026-12-12 : **développement** (`bmad-dev-story`, Opus 5.5) : T1 à T6, T8, T9 faits ; T7 (E2E) et le gate complet de T10 restent
  à l'orchestrateur (serveur d'exécution). Statut `review`. Détail au Dev Agent Record.
- 2026-12-12 : **revue de code, passe P1** (Opus, contexte frais ; rapport `kesh-gate-logs/fix2069/review-P1.md`) : 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 7 LOW ; 2 constats reportés, 6 écartés. **Remédiation** (un lot) : M1 phrase « plus long sur l'écran de
  récupération » retirée de R1285, écart du Dev Agent Record réaligné, pas d'issue ; L1 commentaire de `ResetPasswordForm.test.ts`
  ; L2 deux cas ajoutés en réinitialisation (16 : 12/13/14 refusés ; valeur invalide) ; **L3 écart porté à l'AC-2 et à l'AC-3**
  (la page des utilisateurs dit la longueur par son message de refus, sans aide permanente) ; L4 remise à 12 en `afterEach`
  (`api-health.svelte.test.ts`, `root-layout-session.test.ts`) ; L5 phrase au manuel (R1285, réglage au-dessus de 12) ; L6 `~;` ;
  L7 angle mort écrit. **Reportés, traités dans les fichiers de la story** : (a) message de longueur de la page des
  utilisateurs passé par la clé `users-password-too-short` (`{ $min }`, quatre locales, repli Svelte) et message « vide »
  `users-password-blank` ; (b) mot de passe fait d'espaces refusé par les trois écrans (`isPasswordBlank`,
  `isPasswordAcceptable`), règle écrite à R1013 (AC-11 ajouté), tests et mutation. Contenu neuf non demandé par Guy, en
  remédiation d'un constat de la revue ; passe ciblée à suivre (le patch touche du code de production : `frontend`, locales).
- 2026-12-12 : **revue de code, passe P2** (Sonnet, contexte frais, lecture directe ; rapport `kesh-gate-logs/fix2069/review-P2.md`) :
  0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW ; tous les constats P1 fermés ; 3 écartés. Tendance P1 → P2 : 0/0/1/7 → 0/0/1/3.
  **Remédiation** (un lot, aucun code de production : commentaire et texte) : M1 six captures des états ajoutés par la remédiation
  P1 (`kesh-gate-logs/fix2069/captures-r2/`, voir la recette visuelle) ; L1 commentaire de `isPasswordBlank` et angle mort
  réécrits dans les deux sens (U+FEFF refusé par l'écran, accepté par le serveur ; U+0085 passé par l'écran, refusé par le
  serveur), cas rare écrit, non codé ; L2 `crates/kesh-api/README.md:136` aligné sur `KESH_PASSWORD_MIN_LENGTH`, et relevé refait
  sur la valeur (`≥ ?12`, `12 caract`, `au moins 12`, `12 chars`) : `docs/kesh-specifications.txt:150` et `:152` traités, le
  reste est `KESH_ADMIN_PASSWORD` (distinct), un exemple de test au défaut ou de l'historique ; les deux sites sont à l'inventaire ;
  L3 décompte de M10 aligné sur le journal (9). Reste : passe ciblée sur ce seul commit (modèle différent de Sonnet).

## Dev Agent Record

### Implémentation

- **Serveur** : `routes/health.rs` ajoute `passwordMinLength` (= `state.config.password_min_length`) aux deux `json!` (200 et 503) ;
  commentaires de tête de `health.rs` et de `setup.rs:11` mis à jour ; `crates/kesh-api/README.md` (section `/health`) corrigée
  aux champs réels. Les cinq sites `validate_password` ne sont pas touchés (AC-9).
- **Frontend** : module neuf `password-policy.svelte.ts` (store `passwordPolicy`, 12 à l'initialisation, setter qui n'accepte
  qu'un entier de 8 à 128 et laisse le store inchangé sinon ; fonction pure `isPasswordLongEnough` en points de code) ; lecture
  de `passwordMinLength` dans `+layout.svelte` et `pollHealth` (une ligne chacun, le doublon de décodage est conservé,
  hors périmètre) ; `SetupForm`, `ResetPasswordForm` et la page des utilisateurs passent par la même fonction ; aide et repli
  d'erreur `Au moins { $min } caractères.` ; plus aucune constante `MIN_PASSWORD*` (AC-7 : `grep -rnE "MIN_PASSWORD(_LENGTH)?\b"
  frontend/src frontend/tests` hors tests : vide) ; commentaire de `auth-recovery.api.ts` corrigé.
- **Catalogues** : `setup-password-min` et `auth-recovery-password-min` en `{ $min }` dans les quatre locales ; aucune clé neuve ;
  les deux clés ajoutées à la liste `cas` de `i18n-entrees-a-variables.test.ts`. (Revue P1 : deux clés neuves,
  `users-password-too-short` et `users-password-blank`, dans les quatre locales, pour la page des utilisateurs.)
- **Manuel** (`.tex` seulement, aucun PDF) : R1013 allongé (récupération par e-mail) ; **R1269** (ligne `passwordMinLength` du
  tableau de `/health`) et **R1285** (instant avant la lecture de `/health`) posés après recontrôle sur toutes les branches
  distantes (`git fetch` puis la commande de la fiche : plus haut marqueur employé R1268, R1269 et R1285 libres) ; « six champs »
  (deux endroits) ; exemples JSON de `monitoring-et-logs.tex` et `installation.tex` en ordre alphabétique ; `premiers-pas.tex`,
  `premier-demarrage.tex` et `docs/user-guide/fr/getting-started.md` réécrits « longueur réglée (12 par défaut) ». Contrôle de
  clôture : `grep -rnE "12 caract|≥ 12|12 chars" docs/manual/fr docs/user-guide` ne laisse que les phrases de `KESH_ADMIN_PASSWORD`
  (R986, R985, R907/R1007, R024, `premier-demarrage.tex:379`) ; `grep -n cinq monitoring-et-logs.tex` ne laisse que R009 et R016
  (sans rapport avec `/health`).

### Ce qui a tourné (commande, résultat)

- Rouge serveur : `cargo nextest run -p kesh-api --test health_endpoint` avant `health.rs` : 2 passed, 2 failed
  (`kesh-gate-logs/fix2069/health-rouge.log`) ; vert après : 4 passed (`health-vert.log`).
- Rouge frontend : `npx vitest run` des quatre fichiers de composants et du store avant le correctif : 14 échecs
  (`vitest-rouge.log`, relevé sur un arbre où les tests étaient déjà écrits et le correctif en cours de pose : les échecs
  attendus y figurent ; le fichier est la preuve du rouge). Vert : `npx vitest run src/lib/shared src/lib/features/setup
  src/lib/features/auth-recovery "src/routes/(app)/users" src/routes/root-layout-session.test.ts` : 747 passed, 1 timeout de 5 s
  (`i18n-entrees-a-variables`, machine saturée), rejoué seul : 8 passed (`vitest-vert-1.log`).
- `npm run test:unit` complet : **427 fichiers, 7490 tests, tous passés** (`test-unit.log`).
- `npm run check` : 0 erreur, 30 warnings préexistants (`npm-check.log`, après correction du typage de mes tests) ;
  `npm run lint-i18n-ownership` : PASS ; `npm run build` : exit 0 (`npm-build.log`).
- `cargo fmt --all -- --check` : propre ; `cargo clippy --workspace --all-targets -- -D warnings` : exit 0 (`clippy.log`).
- `cargo nextest run -p kesh-i18n -p kesh-api --test textes_coherents` : 50 passed ; `--test mcp_matrice_manuel` : 2 passed.
- **Pas joué** : le gate complet (`scripts/test-fast.sh` / `gate-ci.sh`) et l'E2E Playwright (mandat de l'orchestrateur). L'E2E à un
  réglage différent de 12 n'est pas écrit (Q4).

### Mutations (journal `kesh-gate-logs/fix2069/mutations.log`)

Revue P1 : **M10** (`isPasswordBlank` toujours faux, AC-11) : rouge, 9 tests en échec (journal `mutations.log`, lot de fichiers de `run-mut.sh` ; fonction pure, `SetupForm`,
`ResetPasswordForm`, page des utilisateurs), restaurée par `git checkout` puis `touch`. Contrôles de la remédiation : vitest
ciblé 762/762 ; `npm run test:unit` complet 427 fichiers, 7504/7504 ; `npm run check` 0 erreur ; `lint-i18n-ownership` PASS ;
`npm run build` OK ; `nextest -p kesh-i18n` 43/43 ; `nextest -p kesh-api --test textes_coherents` 50/50.

13 rejeux pour les 9 mutations de la fiche, **toutes rouges**, chacune restaurée par `git checkout` puis `touch` : M1 (champ
retiré de la branche 503 : 1 échec, le cas 503) ; M2 (12 en dur dans `health.rs` : 2 échecs) ; M3 (setter accepte 7 et 129 : 3
échecs) ; M4 (`password.length` : 5 échecs, un par écran plus la fonction pure) ; M5a, M5b, M5c (12 en dur dans chacun des trois
écrans : 3, 4 et 5 échecs) ; M6 (`.length` seul sur la page des utilisateurs : 2 échecs) ; M7a (store initialisé à 8 : 3 échecs
dont `SetupForm.test.ts` « submit is disabled when password < 12 chars », cas existant) ; M7b (setter qui remet à 8 : 8 échecs) ;
M8 (« 12 » remis dans `en-CH` : rouge à `i18n-entrees-a-variables`, « les quatre locales déclarent le même jeu de variables ») ;
M9a (appel retiré du layout : 2 échecs, 200 et 503) ; M9b (appel retiré de `pollHealth` : 1 échec).

### Recette visuelle (T9)

Montage : binaire `target/debug/kesh-api` construit à l'état final, frontend `npm run build`, base jetable `kesh_fix2069`
recréée pour chaque réglage, port 3071, `KESH_TEST_MODE=true` (la page des utilisateurs passe par le préréglage `post-onboarding`),
Chrome headless, thème clair. Réglages **12, 8 et 16** (`KESH_PASSWORD_MIN_LENGTH`), six captures chacun dans
`kesh-gate-logs/fix2069/captures/` (`min<N>-1-setup-refuse` à `-6-recuperation-accepte`, journaux `capture-<N>.log`, scripts
`capture.sh` et `capture.mjs`) : `/setup` (N-1 refusé, N accepté, aide à jour), création et réinitialisation d'un utilisateur
(message « au moins N caractères »), récupération par e-mail (N-1 refusé, N accepté). `/health` rend `passwordMinLength` = N à chaque
réglage. L'écran de l'utilisateur ne porte pas d'aide permanente : le message de longueur est celui du refus.

**Seconde recette (revue P2, M1)**, états ajoutés par la remédiation de la revue P1, au réglage 12, même montage (frontend
construit à 14:38, après la remédiation), six captures dans `kesh-gate-logs/fix2069/captures-r2/`
(`min12-r2-1-setup-espaces` à `-6-recuperation-espaces`, journal `capture-r2-12.log`, scripts `capture-r2.sh` et `capture-r2.mjs`) :
`/setup` et récupération, mot de passe de 12 espaces (champs en erreur, bouton désactivé, aide « Au moins 12 caractères ») ;
création d'un utilisateur (12 espaces : « Le mot de passe ne peut pas être vide. » ; « court » : « Le mot de passe doit contenir au
moins 12 caractères. », clé `users-password-too-short`) ; réinitialisation (mêmes deux messages). Chaque PNG a été ouvert.

### Écarts à la fiche, constats

- **Délai de lecture de `/health` sur `/reset-password`** : **non reproduit dans la recette finale** (0,3 à 0,5 s : 338, 545 et
  346 ms aux trois réglages, comme sur `/setup`). Les 3 à 11 s mesurés plus tôt venaient d'une machine chargée (artefact de
  mesure, revue P1, M1) ; l'hypothèse du `replaceState` n'est pas établie. La phrase « plus long sur l'écran de récupération »
  est retirée de R1285 ; aucune issue.
- **Écriture par heredoc** : les blocs de tests ajoutés en fin de `health_endpoint.rs` et de `SetupForm.test.ts` ont été ajoutés
  par un `cat >>` (le reste du code, par Edit) ; contenu relu, sans effet sur le résultat.
- Le mock `i18nMsg` de `SetupForm.test.ts` et `ResetPasswordForm.test.ts` substitue désormais `{ $x }` (nécessaire pour dire
  l'aide) ; les cas existants n'ont pas été retouchés et passent.
- `nextest -E 'binary(health_endpoint)'` seul compile tout le workspace (plus de 30 min sur cette machine saturée) : joué en
  `-p kesh-api --test health_endpoint`, même cible.

### File List

`crates/kesh-api/src/routes/health.rs`, `crates/kesh-api/src/routes/setup.rs`, `crates/kesh-api/tests/health_endpoint.rs`,
`crates/kesh-api/README.md`, `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`,
`frontend/src/lib/shared/utils/password-policy.svelte.ts` (neuf), `…/password-policy.svelte.test.ts` (neuf),
`frontend/src/lib/shared/utils/api-health.svelte.ts`, `…/api-health.svelte.test.ts`, `frontend/src/routes/+layout.svelte`,
`frontend/src/routes/root-layout-session.test.ts`, `frontend/src/lib/features/setup/SetupForm.svelte` et `.test.ts`,
`frontend/src/lib/features/auth-recovery/ResetPasswordForm.svelte`, `.test.ts`, `auth-recovery.api.ts`,
`frontend/src/routes/(app)/users/+page.svelte`, `…/users-password-length-page.test.ts` (neuf),
`frontend/src/lib/shared/i18n-entrees-a-variables.test.ts`,
`docs/manual/fr/chapitres/administration/{configuration,installation,monitoring-et-logs,premier-demarrage}.tex`,
`docs/manual/fr/chapitres/utilisateur/premiers-pas.tex`, `docs/user-guide/fr/getting-started.md`,
`_bmad-output/implementation-artifacts/{fix-2069-longueur-mot-de-passe.md,sprint-status.yaml}`.
- 2026-12-12 — **Revue de code terminée en 3 passes** (Change Log final). Tendance : P1 Opus complète 0/0/1/7 (+ 2 reportés, traités dans la story) → P2 Sonnet complète 0/0/1/3 → **P3 Haiku ciblée** sur la seule remédiation `60a6664a4` (prompt `fix-2069-review-prompt-p3-ciblee.md`, rapport `kesh-gate-logs/fix2069/review-P3.md`) **0/0/0/1**. Le LOW N1 de la P3 (pas de message « vide » sur `/setup` et la récupération) est un cas rare sans effet sur les données : écrit aux angles morts par l'orchestrateur, sans code ni passe de plus. Aucun recyclage. Reste : gate complet et E2E sur la tête finale (les catalogues ont changé depuis le gate lancé sur `2234af1e6`).
- 2026-12-12 — **Gate complet vert, story close.** Sur `91f567744` (run idefix `20261212-151607`) : gate-ci 7586 passés, 0 échoué ; frontend `check` 0 erreur, lint i18n PASS, `test:unit` 7504 passés, `build` OK ; E2E 689 passés, 7 échecs = exactement KF-029 (`mode-expert.spec.ts:26,:41`, `onboarding-path-b.spec.ts:65,:92`, `onboarding.spec.ts:57,:77,:150`). Fusion de `origin/main` (`5b12bdd7f`) : conflit dans `premier-demarrage.tex` résolu par la version de `main` (chapitre réécrit par la 77-19a, qui renvoie déjà à la longueur réglable) ; gate-ci (7586/0) et frontend rejoués verts sur `5b12bdd7f` (runs `20261212-182334`, `20261212-192546`) ; l'E2E n'est pas rejoué, `main` n'apportant qu'un texte d'aide (#2066) et le manuel. Statut `done`.
