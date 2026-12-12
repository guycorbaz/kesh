# Correctif #2069 : les écrans de mot de passe appliquent la longueur réglée

Status: drafted

*Fiche rédigée le 2026-12-12, branche `fix/2069-longueur-mot-de-passe`, partie de `origin/main` à `550077842` (v0.26.1).
Correctif de comportement, **sans migration**, visé pour la v0.27.0 (milestone de l'issue #2069, bug, P3). Décision de Guy du
2026-12-12 : les écrans appliquent la longueur réglée ; le manuel (`R1013` de `configuration.tex`) reste tel quel.*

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
  est une borne **basse** dans une plage de 8 à 128, la même pour tous les comptes, et le serveur la dit déjà dans son
  message de refus à qui tente un mot de passe trop court (`password.rs:121`) ; il ne donne ni la politique de composition,
  ni une longueur réelle, ni un compte. Le minimum d'un mot de passe n'est pas un secret : le dire d'avance aide l'utilisateur
  et ne permet aucune attaque que la lecture du refus ne permette déjà. À faire figurer en revue (axe sécurité) et dans les
  angles morts.

### D2 — Un seul point d'entrée côté frontend

- **Store** : `featureFlags` (ou un module voisin de même patron) gagne `passwordMinLength` avec son setter
  `setPasswordMinLength(value: unknown)`, qui n'accepte qu'un **entier dans 8..128** et ignore le reste (payload non fiable,
  même doctrine que les deux setters existants). Le nom `featureFlags` ne dit pas « réglage » : au choix du développeur, un
  module `password-policy.svelte.ts` ; l'essentiel est **un seul** lieu.
- **Lecture** : les deux sites qui lisent `/health` (layout, `pollHealth`) appellent le setter, à côté des deux autres. Ils
  dupliquent déjà le décodage du corps ; **ne pas** refondre ce doublon ici (hors périmètre), mais ne pas le creuser : si le
  développeur voit un helper commun trivial (`applyHealthBody(body)`), il peut l'extraire dans le même geste (DRY) et les
  deux sites en profitent.
- **Calcul** : une fonction pure `isPasswordLongEnough(password, min)` (comptage en **points de code**, `[...password].length`),
  utilisée par les trois écrans. Elle remplace les trois `MIN_*` et le `.length` UTF-16 de la page des utilisateurs (P9).
  Placée dans `frontend/src/lib/shared/utils/` à côté du store.

### D3 — Les trois écrans

- `SetupForm` et `ResetPasswordForm` : `passwordValid = $derived(isPasswordLongEnough(password, min))` ; le texte d'aide devient
  `i18nMsg('setup-password-min', 'Au moins { $min } caractères.', { min })` (idem `auth-recovery-password-min`). Les deux
  catalogues de chaque locale passent à `… { $min } …` (fr : « Au moins { $min } caractères. », de : « Mindestens { $min }
  Zeichen. », it : « Almeno { $min } caratteri. », en : « At least { $min } characters. »). Le **repli** du code porte lui
  aussi `{ $min }` (P6 : c'est lui que l'écran affiche avant connexion).
- Page des utilisateurs : les deux messages (`:106`, `:240`) disent la longueur réglée ; le champ de création et celui de
  réinitialisation lisent le même store.
- Le message d'erreur du serveur (`VALIDATION_ERROR`) reste affiché tel quel là où il l'est déjà (`ResetPasswordForm`, `SetupForm`
  `:90`), il dit déjà la bonne longueur.

### D4 — Repli quand la lecture échoue ou n'a pas encore répondu

Le **serveur reste juge**. Tant que `passwordMinLength` n'est pas connu (réponse absente, 503 sans corps, valeur invalide, ou
`/health` pas encore revenu au moment où l'écran s'affiche), le store rend `null`. Deux comportements possibles, présentés à la
question Q1 ; **recommandation : client permissif**, c'est-à-dire qu'avec `null` l'écran n'exige que « non vide et non blanc »
(comme le premier contrôle de `password.rs:114`) et masque le nombre du texte d'aide, le serveur refusant au besoin avec son
message. Raison : un repli à 12 **bloque** un administrateur dont le serveur est réglé à 8 et dont `/health` a échoué (il ne
peut plus soumettre son mot de passe de 9 caractères), alors qu'un repli permissif coûte au pire un aller-retour refusé,
message à l'appui. La valeur affichée change quand `/health` répond (réactivité `$state`) : aucun test ne doit supposer
l'ordre d'arrivée.

## Critères d'acceptation

Chaque critère se prouve par un test nommé à la tâche correspondante. « Réglé à N » signifie `passwordMinLength = N` dans le
store (tests unitaires) ou `KESH_PASSWORD_MIN_LENGTH=N` au démarrage (E2E, test d'intégration serveur).

- **AC-1 — `/health` expose le réglage.** `GET /health` rend `passwordMinLength` = la valeur de `config.password_min_length`,
  en 200 **et** en 503 ; au défaut, 12 ; réglé à 8, 8 ; réglé à 16, 16.
- **AC-2 — Réglé à 8**, chaque écran (`/setup`, création d'un utilisateur, réinitialisation d'un utilisateur, récupération par
  e-mail) **accepte** 8 caractères, **refuse** 7, et son texte d'aide dit « 8 ».
- **AC-3 — Réglé à 16**, chaque écran **accepte** 16, **refuse** 15 (dont 12, 13, 14), et son texte d'aide dit « 16 ».
- **AC-4 — Défaut 12 inchangé** : 12 accepté, 11 refusé, aide « 12 », message de la page des utilisateurs identique à
  l'actuel (« Le mot de passe doit contenir au moins 12 caractères. »).
- **AC-5 — Points de code, pas unités UTF-16**, sur les trois écrans : réglé à 12, onze émojis refusés, douze acceptés (la page
  des utilisateurs rejoint les deux autres).
- **AC-6 — La lecture échoue** (pas de champ, valeur non entière, 7, 129, chaîne, `null`) : le store reste inconnu ; l'écran se
  comporte selon la décision de Q1 (recommandée : permissif, aide sans nombre) ; le serveur refuse ce qui est trop court et son
  message est montré.
- **AC-7 — Une seule source** : plus aucune constante de longueur minimale de mot de passe dans le frontend (`grep` de
  `MIN_PASSWORD` et `MIN_PASSWORD_LENGTH` vide hors tests) ; les trois écrans passent par la même fonction.
- **AC-8 — Les quatre catalogues** portent `{ $min }` pour `setup-password-min` et `auth-recovery-password-min`, aucun « 12 »
  restant dans ces deux valeurs ; les gardes i18n (`npm run lint-i18n-ownership`, `i18n-keys.test.ts`) passent.
- **AC-9 — Serveur inchangé hors `/health`** : les cinq sites de P2 ne changent pas ; `cargo test` des routes d'authentification
  et d'utilisateurs reste vert sans modification.

## Tâches (tests d'abord)

- [ ] **T1 — Test serveur rouge** (`crates/kesh-api/tests/health_endpoint.rs`) : `passwordMinLength` présent en 200 et en 503,
  égal à la config ; un second cas avec une config réglée (`Config::from_fields_for_test`, `password_min_length` 8 puis 16,
  `config.rs:479-534`). Rouge avant T2.
- [ ] **T2 — Serveur** : ajouter le champ aux deux branches de `routes/health.rs` ; mettre à jour le commentaire de tête du
  fichier (un champ de plus dans le contrat).
- [ ] **T3 — Tests unitaires rouges de la fonction pure et du store** (`password-policy` ou `feature-flags.svelte.test.ts`) :
  `isPasswordLongEnough` (8, 12, 16, émojis, blanc seul, inconnu), setter qui accepte 8..128 entier et ignore 7, 129, `12.5`,
  `'12'`, `null`, `undefined`.
- [ ] **T4 — Tests de composants rouges, un fichier par écran** : `SetupForm.test.ts`, `ResetPasswordForm.test.ts`, et un test
  neuf pour la page des utilisateurs (créer, réinitialiser) ; chacun joue AC-2, AC-3, AC-4, AC-5, AC-6 en posant le store avant
  le rendu. Les cas existants (« < 12 chars », `valid-12-chars-pw` de 17 caractères) restent verts sans retouche.
- [ ] **T5 — Frontend** : store et fonction pure (D2) ; lecture dans `+layout.svelte` et `api-health.svelte.ts` ; trois écrans
  (D3), repli (D4) ; supprimer les trois constantes et leurs commentaires « limitation, v0.2 fix » (`SetupForm.svelte:35-39`,
  `ResetPasswordForm.svelte:26-29`) ; corriger la doc de `auth-recovery.api.ts:35` (« ≥ 12 chars » → « ≥ longueur réglée »).
- [ ] **T6 — Catalogues** : les deux clés, quatre locales (P8) ; recompter `sitesTotal` de `i18n-keys.test.ts` s'il bouge
  (aucune clé n'est ajoutée ni retirée : il ne devrait pas).
- [ ] **T7 — E2E** (`frontend/tests/e2e/users.spec.ts:97`, `setup.spec.ts`, `password-recovery.spec.ts`) : au défaut, rien ne
  change (12 ; mots de passe de 15 à 23 caractères). Un E2E d'un réglage ≠ 12 exigerait un serveur relancé à une autre valeur ;
  **non demandé** (le smoke de la CI ne couvre pas non plus), les AC-2 et AC-3 se prouvent aux tests de composants. Le dire au
  Dev Agent Record. La suite complète tourne en local avant le push (CLAUDE.md § *E2E*).
- [ ] **T8 — Manuel** (voir ci-dessous).
- [ ] **T9 — Recette visuelle** : captures de l'aide et du refus aux trois écrans, thème clair, base de démonstration, au défaut
  puis, serveur relancé sur une base jetable, à 8 et à 16 ; dans `kesh-gate-logs/`, jointes au Dev Agent Record.
- [ ] **T10 — Gates** : ciblé en cours de route (`cargo nextest run -E 'binary(health_endpoint)'`, `npm run test:unit` des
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
| `locales/{fr,de,it,en}-CH/messages.ftl` : `setup-password-min`, `auth-recovery-password-min` (8 lignes) | **change** (`{ $min }`) |
| `crates/kesh-api/src/routes/setup.rs:11` (commentaire de module « (12) ») | **change** (texte : « longueur réglée ») |
| `routes/health.rs` | **change** (champ ajouté) |
| `config.rs:228,479-534,858-872`, `routes/{setup,users,auth}.rs` (appels de `validate_password`), `auth/password.rs:113-126` | **ne change pas** : c'est la source de vérité, déjà correcte |
| `config.rs` tests (`:1957`, `:2020`, `:2155`, `:2893-2938`), `password.rs` tests (`validate_password("…", 12)`) | **ne change pas** : ils testent le réglage et le défaut côté serveur |
| `SetupForm.test.ts:44` (« < 12 chars »), `:66-140` (`valid-12-chars-pw`), `ResetPasswordForm.test.ts:26,62`, `auth-recovery.api.test.ts:88` | **ne change pas** : valides au défaut, mots de passe longs ; les nouveaux cas s'ajoutent à côté |
| `frontend/tests/e2e/users.spec.ts:97` (« au moins 12 caractères ») | **ne change pas** : serveur E2E au défaut, message conservé (AC-4) |
| `frontend/tests/e2e/setup.spec.ts:36,81`, `password-recovery.spec.ts` | **ne change pas** : mots de passe de 15 à 23 caractères |
| `docs/manual/fr/.../configuration.tex` R915 (variable) et R1013 (portée) | **ne change pas** : deviennent vrais (T8) |
| `docs/manual/fr/.../monitoring-et-logs.tex` (tableau et phrases « cinq champs ») et `installation.tex:207` (exemple de réponse) | **change** (T8) : `/health` gagne un champ |
| Autres manuels (`de`, `it`, `en`), brochure, fiche technique, site, README | à contrôler par `grep` de `smtpConfigured` et de la longueur ; les traductions des manuels « viendront plus tard » (CLAUDE.md § 4-ter) : ne pas les toucher, le dire |
| `.env.example`, `docs/testing.md` | **ne change pas** : citent `smtpConfigured`, non le champ neuf ; `.env.example` à relire pour la ligne de `KESH_PASSWORD_MIN_LENGTH` |
| Écrans sans saisie de mot de passe neuf (page de connexion) | **ne change pas** : le login ne vérifie aucune longueur, il compare au hachage |
| `PUT /api/v1/auth/password` | **ne change pas** : serveur seul, aucun écran (P10) |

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
7. Repli : remplacer « permissif » par « 12 » (ou l'inverse selon Q1) → AC-6 rouge.
8. Catalogue : remettre un « 12 » dans une locale → AC-8 rouge.

## Tâche « manuel » (décision du 2026-12-01 : toute règle visible s'écrit au manuel)

- **R1013** (`configuration.tex:287`, « La longueur minimale s'applique à la création d'un utilisateur, au changement de mot
  de passe, à sa réinitialisation et à l'écran `/setup` ») : **ne pas toucher**, décision de Guy. Vérifier qu'il devient **vrai** :
  création, réinitialisation, `/setup` (écrans corrigés), changement du sien (route serveur, sans écran, P10). Il **omet** la
  récupération par e-mail, que le serveur (`auth.rs:1259`) et l'écran appliquent : constater l'omission, la signaler à Q3, ne
  pas la corriger sans accord.
- **Obligatoire, parce que le contrat de `/health` bouge** : le manuel décrit ce corps avec un décompte
  (`monitoring-et-logs.tex` : exemple de réponse `:69`, « La réponse porte cinq champs » `:75`, ligne par champ R010 à R014,
  « Les cinq champs figurent dans les deux cas » R015) et `installation.tex:207` en cite un autre exemple. Ajouter une ligne
  `passwordMinLength` (« La longueur minimale d'un mot de passe réglée sur ce serveur »), passer à « six champs » aux deux
  endroits, mettre à jour les deux exemples JSON. **Marqueurs** : les lignes existantes gardent les leurs ; la ligne neuve
  prend un marqueur **neuf**. Le maximum constaté sur toutes les branches distantes au 2026-12-12 est **R1268** ; prendre à
  partir de **R1269** **après avoir recompté** : `for b in $(git for-each-ref --format='%(refname)' refs/remotes/origin);
  do git grep -hoE '% R[0-9]{4,5}\b' $b -- docs/manual; done | sed 's/% R//' | sort -n | tail -1`. Les marqueurs `R010` à `R020`
  se référencent peut-être dans un fichier de contrôle : chercher `R015` hors `.tex` avant de renuméroter quoi que ce soit.
- Vérifier au PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) que la prose ne dit plus « cinq champs » ; les PDF ne se
  commitent pas sur `fix/…` (CLAUDE.md § *Fusions et fichiers communs* : seul le `.tex` change, les PDF se régénèrent à la release).
- Le manuel de l'utilisateur dit-il « au moins 12 caractères » quelque part ? `grep` de `12 caract` sur `docs/manual/fr` : à
  relever à la validation ; une valeur de défaut citée comme règle devient « la longueur réglée (12 par défaut) ».

## Notes de version (v0.27.0, sans migration)

- **Corrigé** : les écrans qui demandent un mot de passe (installation, création et réinitialisation d'un utilisateur,
  récupération par e-mail) appliquent la longueur minimale réglée par `KESH_PASSWORD_MIN_LENGTH`, au lieu de 12 en dur, et
  l'affichent (#2069).
- **API** : `GET /health` ajoute le champ `passwordMinLength` (entier, 8 à 128). Ajout sans effet pour un client qui l'ignore.
- Aucune migration. Aucune action de l'administrateur : au défaut (12), rien ne change.

## Angles morts assumés

- **Réglage modifié à chaud** : la valeur se lit au boot et à chaque épisode dégradé ; un administrateur qui change la variable
  doit de toute façon **relancer** le serveur, et un onglet ouvert depuis avant garde l'ancienne valeur jusqu'au rechargement.
  Le serveur juge. Cas rare sans effet sur les données : une phrase au manuel, pas de code (CLAUDE.md § *Les cas rares
  s'écrivent*).
- **Écran avant la réponse de `/health`** : voir D4 ; le serveur juge.
- **Divulgation** : le minimum est lisible par quiconque atteint `/health` ; il l'est déjà dans le refus du serveur (D1).
- **Textes avant connexion toujours en français** (P6) : limitation existante et distincte ; les clés 4 locales servent après
  connexion et à l'avenir ; aucune issue à ouvrir ici sans vérifier qu'elle n'existe pas (`gh issue list --state all`, mots
  « i18n public »).
- **Doublon de décodage de `/health`** (layout et `pollHealth`) : conservé, hors périmètre.
- **Tests E2E à un réglage ≠ 12** : non écrits (T7).

## Questions au Project Lead (sans trancher)

- **Q1 — Repli quand `/health` n'a pas répondu ou est illisible.** (a) *Permissif* : l'écran n'exige que « non vide », masque le
  nombre, le serveur refuse au besoin ; (b) *12* : l'écran se comporte comme aujourd'hui. **Recommandation : (a)** : ne bloque
  jamais un mot de passe valable au serveur ; le coût d'un aller-retour refusé est faible et son message est exact.
- **Q2 — Où range-t-on la valeur ?** (a) dans `featureFlags` (un setter de plus, patron connu) ; (b) un module
  `password-policy.svelte.ts`. **Recommandation : (b)**, le nom `featureFlags` ne dit pas un réglage numérique ; mais (a) tient
  aussi, la différence est de nom. Décision laissée au développeur si Guy n'a pas d'avis.
- **Q3 — R1013 omet la récupération par e-mail**, qui applique pourtant la longueur réglée. Décision du 2026-12-12 : R1013 reste
  tel quel. **Recommandation** : l'allonger d'une demi-phrase (« … et à la récupération par e-mail ») dans cette même PR, par
  honnêteté du manuel (CLAUDE.md : une règle visible s'écrit) ; sinon, le laisser et le dire. Attend l'accord de Guy.
- **Q4 — Un E2E à un réglage ≠ 12** (serveur relancé à 8 ou 16). **Recommandation : non** pour cette fiche ; les tests de
  composants et d'intégration tiennent AC-2 et AC-3, et l'E2E complet coûte un montage de plus.

## Dev Notes

- **Nature** : correctif de comportement, une issue, une fiche (CLAUDE.md § *Cadence*). Modules touchés : `kesh-api` (une
  ligne de `/health`), frontend (store, trois écrans, deux lecteurs de `/health`), `kesh-i18n` (deux clés ×4) : trois
  modules, sous la borne de cinq du splitting préventif.
- **Branche** : `fix/2069-longueur-mot-de-passe` ; commits à chaque étape (test rouge, correctif, manuel), poussés sur cette
  branche seule. Messages `refs #2069`, **aucun mot-clé de fermeture**, contrôle avant la PR :
  `git log origin/main..HEAD --format=%B | grep -niE '\b(close[sd]?|fix(e[sd])?|resolve[sd]?) #[0-9]'`.
- **Fichiers touchés attendus** : `crates/kesh-api/src/routes/health.rs`, `crates/kesh-api/src/routes/setup.rs` (commentaire),
  `crates/kesh-api/tests/health_endpoint.rs`, `frontend/src/routes/+layout.svelte`,
  `frontend/src/lib/shared/utils/api-health.svelte.ts`, le store et la fonction pure (nouveaux ou `feature-flags.svelte.ts`),
  `SetupForm.svelte`, `ResetPasswordForm.svelte`, `routes/(app)/users/+page.svelte`, `auth-recovery.api.ts`, les quatre
  `messages.ftl`, les tests de composants, `monitoring-et-logs.tex`, `installation.tex`.
- **Piège** : le store est un `$state` de module, sûr seulement en CSR (`ssr = false`) ; les tests doivent le **réinitialiser**
  entre deux cas (l'état persiste d'un `it` à l'autre : voir `feature-flags.svelte.test.ts`, dont le premier test dépend de
  l'ordre).
- **Piège** : `i18nMsg` ne substitue qu'avec le motif `{ $min }` (espaces et `$` compris, `i18n.svelte.ts:27`) ; un catalogue
  écrit `{$min}` ne fait pas une faute, mais le repli du code doit reprendre exactement la forme du catalogue.
- **Revue** : prompt de passe versionné à côté de la fiche, axes à déclarer exercés ou non ; il **nomme le manuel**
  (`docs/manual/`, PDF aplati compris) et l'axe sécurité (D1).
- **Hors périmètre** : refonte du décodage de `/health`, i18n avant connexion, politique de composition du mot de passe,
  changement de la longueur par l'interface (la variable reste une variable d'environnement).

## Change Log

- 2026-12-12 : fiche rédigée (création), prémisses relues au code à `550077842`. Validation à lancer (Review Iteration Rule :
  contexte frais, modèle alterné ; première passe jamais ciblée).
