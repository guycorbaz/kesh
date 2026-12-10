# Story 102.3 : le refus de réinitialiser une démonstration nomme le réglage du serveur qui manque (#1961)

Status: done

*Epic 102 (correctifs v0.26.1), troisième story ; issue [#1961](https://github.com/guycorbaz/kesh/issues/1961), **P3**, milestone v0.26.1. Fiche rédigée le 2026-12-10 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/102-3-reinitialisation-demo-message`, partie de `origin/epic/102-correctifs-0261` (= `origin/main`, `9eba79416`, v0.26.0). **Aucune migration.** Validation à lancer par l'orchestrateur.*

## Story

En tant qu'administrateur d'une installation de démonstration qui clique sur « Réinitialiser pour la production »,
je veux que le refus me dise que c'est un réglage du serveur qui manque, et lequel,
afin de ne pas chercher un problème de droits que je n'ai pas.

## Le défaut, au code (lu à `9eba79416`)

1. **Un seul message pour tout 403.** `frontend/src/lib/shared/components/DemoBanner.svelte` `handleReset` (l. 24-42) : `const forbidden = isApiError(e) && e.status === 403` (l. 32) → toast `demo-reset-forbidden` (« Seul un administrateur peut réinitialiser cette instance », catalogues `crates/kesh-i18n/locales/{fr,en,de,it}-CH/messages.ftl`, **l. 118 dans chacun**) ; tout autre échec → `demo-reset-error`.
2. **Le serveur refuse en 403 pour deux causes distinctes, avec deux codes.** (a) Le rôle : la route est dans `admin_routes` (`crates/kesh-api/src/lib.rs`, `/api/v1/onboarding/reset`, l. ~576-600 : « Story 25-1a (#377) ») ; un non-administrateur reçoit `403 FORBIDDEN` (`AppError::Forbidden`, `errors.rs:2958-2962`). (b) La politique de l'installation : `onboarding::reset` (`crates/kesh-api/src/routes/onboarding.rs:319-345`) lit `env_flag_enabled("KESH_PRODUCTION_RESET")` (l. 82-89 : « 1 », « true », « yes », « on », sans casse ; vide ou absente = refusé) et `kesh_seed::reset_demo` rend `SeedError::ResetForbidden` → `AppError::OnboardingResetForbidden` → **`403 ONBOARDING_RESET_FORBIDDEN`** (`errors.rs:3069-3076`, `error-onboarding-reset-forbidden` : « Le reset de l'onboarding n'est pas autorisé sur cette instance. »), pour une démonstration au-delà de l'étape 2 sans le drapeau, ou une installation de production au-delà de l'étape 2.
3. **Le bouton n'est montré qu'aux administrateurs, dans une démonstration.** `DemoBanner.svelte:15-19` et `:49-53` (`isAdmin`, le bouton ; `:54-58` n'est que la fermeture du `div` et l'ouverture du dialogue, revue P1, L4), monté seulement si `onboardingState.isDemo` (`routes/(app)/+layout.svelte:394-395`). Le 403 que reçoit un administrateur depuis ce bouton est donc, **dans le cas courant, `ONBOARDING_RESET_FORBIDDEN` par le drapeau absent** ; le message actuel l'accuse d'un défaut de rôle. (Le cas « rôle » reste atteignable par un rôle rétrogradé en cours de session ; il garde son message.)
4. **Le manuel écrit déjà ce mensonge.** `docs/manual/fr/chapitres/utilisateur/onboarding.tex:75` : « Sans la variable, Kesh refuse, même à un administrateur. Il affiche alors « Seul un administrateur peut réinitialiser cette instance ». » : à réécrire avec le code.
5. **Rien d'autre dans le frontend ne lit ce 403** (`git grep -n "demo-reset-forbidden\|resetDemo"` : `onboarding.svelte.ts:81-84` et les tests de l'assistant ; `i18n-keys.test.ts:201` l'annote).

## Décision de conception

**Distinguer par le code d'erreur, non par le statut.** Dans `handleReset` : `ONBOARDING_RESET_FORBIDDEN` → message neuf `demo-reset-not-enabled` ; autre 403 → `demo-reset-forbidden` inchangé ; le reste → `demo-reset-error` inchangé. **Aucun changement serveur** : le code existe, il est stable (testé : `onboarding_e2e.rs:552-553`, `onboarding_audit_e2e.rs:2835-2836`) et documenté.

**Texte retenu (fr-CH)**, court (validation P4 ciblée, M2, L1 et L2 : variante la plus simple, choisie par l'orchestrateur le 2026-12-10) : « La réinitialisation n'est pas activée sur ce serveur (réglage KESH_PRODUCTION_RESET). Demandez à la personne qui gère le serveur ; voir le manuel d'administration, Premier démarrage. » Deux phrases : le constat avec le nom exact du réglage, puis à qui s'adresser et le renvoi au manuel ; la marche à suivre (poser la variable à true, relancer, la retirer) reste au manuel, qui la donne déjà. Pas d'accents graves ni de Markdown dans un texte de catalogue : Fluent ne les rend pas, un toast les afficherait tels quels (revue P1, L2). **Affichage** : par `notifyError` (`frontend/src/lib/shared/utils/notify.ts:58-60`, durée des erreurs du projet), et non par `toast.error` sans durée (`DemoBanner.svelte:33`, défaut de 4 s) ; le texte est capturé à la recette T6.

**Traductions** (les deux phrases, en toutes lettres ; ton relu contre les catalogues voisins). Le manuel n'existe qu'en français : le renvoi le dit, selon la convention des catalogues voisins (modèles : `de-CH/messages.ftl:278` « Benutzerhandbuch (auf Französisch), § «…» », `it-CH/messages.ftl:278` « manuale utente (in francese), § «…» », `en-CH/messages.ftl:278` « user manual (in French), § “…” »). Le titre de section reste français, comme dans ces clés.

- de-CH : « Die Zurücksetzung ist auf diesem Server nicht aktiviert (Einstellung KESH_PRODUCTION_RESET). Wenden Sie sich an die Person, die den Server verwaltet; siehe Administrationshandbuch (auf Französisch), § «Premier démarrage». »
- it-CH : « La reimpostazione non è attivata su questo server (impostazione KESH_PRODUCTION_RESET). Rivolgiti alla persona che gestisce il server; vedi il manuale di amministrazione (in francese), § «Premier démarrage». » (« reimpostazione » : terme des clés sœurs, `it-CH/messages.ftl:117-118` ; « ripristino » désigne la restauration d'une sauvegarde ; registre au tu (« Rivolgiti », « vedi ») comme la clé voisine de la bannière, `it-CH/messages.ftl:114`, « Vuoi continuare ? », et `it-CH:2794`, « Contatta il tuo amministratore » ; non le voi des l. 397-403.)
- en-CH : « Reset is not enabled on this server (setting KESH_PRODUCTION_RESET). Ask the person who manages the server; see the administration manual (in French), § “Premier démarrage”. »

Le nom de la variable ne se traduit pas. **Ponctuation** : le réglage est entre parenthèses dans les quatre langues (pas de deux-points à traiter) ; les guillemets suivent ceux des catalogues voisins (« » en de et it, “ ” en en).

**Variante écartée** : afficher le message du serveur (`error-onboarding-reset-forbidden`) tel quel : il ne nomme pas le réglage, et il sert aussi aux clés d'API et aux clients externes.

## Critères d'acceptation

1. **Drapeau absent → message du réglage.** Réinitialisation refusée par `403 ONBOARDING_RESET_FORBIDDEN` : le toast dit que la réinitialisation n'est pas activée sur ce serveur, nomme `KESH_PRODUCTION_RESET`, dit de s'adresser à la personne qui gère le serveur et renvoie au manuel d'administration (Premier démarrage) ; il **n'accuse pas** le rôle ; il s'affiche par `notifyError` (durée des erreurs du projet).
2. **Rôle → message du rôle, inchangé.** Un 403 d'un autre code (`FORBIDDEN`) garde « Seul un administrateur peut réinitialiser cette instance » ; tout autre échec, « Erreur lors de la réinitialisation ».
3. **Quatre locales** pour la clé neuve `demo-reset-not-enabled` ; le repli du frontend égale le fr-CH ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** (un site de plus, à confirmer par la garde lancée, valeur posée à zéro puis lue).
4. **Rien d'autre ne change** (exception assumée, déclarée à la revue P1 : `notifyError` porte la durée des deux messages inchangés, rôle et échec générique, de la valeur par défaut à 6 s, comme tout avis d'erreur du projet) : l'endpoint, ses codes, la visibilité du bouton, la confirmation, la navigation après la réinitialisation (#1199, #534 : autres défauts, hors story).
5. **Manuel** (T4) : la règle est écrite avec les deux messages.

## Tâches

- [x] **T0 — Recontrôles** : relire les lignes citées sur la tête de la branche ; `git grep -n "demo-reset-forbidden"` sur tout le dépôt (catalogues, replis, tests, manuels, **PDF aplatis** : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; dire au Dev Agent Record si les Epics 99 ou 100 (qui touchent `onboarding.tex` et `i18n-keys.test.ts`, lus au `git diff` du 2026-12-10, sans toucher à ces lignes) ont changé la donne.
- [x] **T1 — Test rouge d'abord** (commit « test rouge », `refs #1961`) : un test Vitest de composant, `frontend/src/lib/shared/components/DemoBanner.test.ts` (aucun n'existe aujourd'hui ; patron `AppBrand.test.ts` pour `render` de `@testing-library/svelte`) : l'état d'authentification est un administrateur, `onboardingState.resetDemo` est simulé en rejet `{ code: 'ONBOARDING_RESET_FORBIDDEN', status: 403, message: '…' }`, le module `$lib/shared/utils/notify` est simulé et **le test asserte que le refus passe par `notifyError`** avec le texte attendu (ou, si `svelte-sonner` est simulé à la place, que `toast.error` reçoit la durée 6000 ms, écrite en littéral : `ERROR_DURATION`, `notify.ts:25`, n'est pas exporté) ; **simuler aussi** (revue P1, L5 ; revue P6, L4) : `i18nMsg`, par un mock du module qui le réexporte, `onboarding.svelte` (`DemoBanner.svelte:6` l'importe de là, réexport `onboarding.svelte.ts:13`) : ce mock fournit `i18nMsg` et `onboardingState.resetDemo`, faute de quoi `msg()` casse ; `isApiError`, que `DemoBanner.svelte:7` importe d'`$lib/shared/utils/api-client` (réexport d'`api-error.ts`, dont `:1-8` avertit que les fabriques de simulation d'`api-client` ne le fournissent presque jamais : importer le vrai `isApiError`, qui n'exige que `code` chaîne et `status` nombre), `goto` de `$app/navigation`, et `authState` (rôle `Admin`) pour que le bouton paraisse, faute de quoi le test rougit à faux ; **rouge aujourd'hui** : le toast reçoit « Seul un administrateur… ». Trois cas : drapeau absent (code `ONBOARDING_RESET_FORBIDDEN`) → `demo-reset-not-enabled` ; 403 `FORBIDDEN` → `demo-reset-forbidden` ; 500 → `demo-reset-error`. Les deux derniers sont verts aujourd'hui et le restent (non-régression).
- [x] **T2 — Correctif** : `handleReset` lit `isApiError(e) && e.code === 'ONBOARDING_RESET_FORBIDDEN'` d'abord ; les trois messages dans un `if` explicite (lisible), non une cascade de ternaires ; **l'appel d'affichage de `DemoBanner.svelte:33` passe de `toast.error(...)` à `notifyError(...)`**, importé de `$lib/shared/utils/notify` (`notify.ts:58-60`), et l'import de `toast` s'il ne sert plus ailleurs dans le fichier est retiré. Clé neuve dans les quatre catalogues (fin du bloc `demo-reset-*`, l. 113-118), repli français aligné.
- [x] **T3 — Mutations** : **M1** tester `e.status === 403` à la place du code → le cas 403 `FORBIDDEN` rougit (il prendrait le message du réglage) ; **M2** inverser les deux messages → rouge ; **M3** retirer la branche → rouge (AC 1) ; **M5** revenir à `toast.error(...)` sans durée → le test d'affichage de T1 rougit (AC 1) ; **M4** décaler le repli du texte d'un mot → le test qui tient les replis rouge **si** un tel test existe pour cette clé (sinon le dire, et asserter le repli dans `DemoBanner.test.ts`). Restauration `git checkout -- <fichier>` puis `touch`.
- [x] **T4 — Manuel** (« toute règle visible s'écrit au manuel ») : (1) `docs/manual/fr/chapitres/utilisateur/onboarding.tex:75` : réécrire la ligne — sans la variable, Kesh refuse et le dit : la réinitialisation n'est pas activée sur ce serveur, avec le nom de la variable ; « Seul un administrateur… » ne paraît plus que pour un rôle autre qu'Administrateur. Les marqueurs `% R` viennent du bloc **R1200 à R1219** réservé à l'Epic 102 (décision de l'orchestrateur) : R1210 à R1219 pour la 102-3 (102-1 de R1200, 102-2 de R1205). (1-bis) la même ligne nomme aussi la personne : « l'exploitant, la personne qui gère le serveur » (le toast dit « la personne qui gère le serveur » et n'est pas touché ; le manuel dit « l'exploitant » : les deux termes se rejoignent, revue P5 L1) ; même mot ajouté à `premier-demarrage.tex:467`. (2) **`docs/manual/fr/chapitres/administration/premier-demarrage.tex:467` est à réécrire aussi** (revue P1, M1) : il dit « Sans elle, le bouton est refusé (403), même à l'administrateur, avec un message qui accuse à tort le rôle (\#534) », ce que le correctif rend faux (et il cite #534 au lieu de #1961) ; la phrase devient : sans la variable, le bouton est refusé (403) et le message dit que la réinitialisation n'est pas activée sur ce serveur, en nommant `KESH_PRODUCTION_RESET` (renvoi à #1961). Ce fichier dit déjà `docker compose up -d` et non `restart` ; le message de T2 s'y renvoie. **Pour l'orchestrateur** : `premier-demarrage.tex` est déclaré aux fichiers touchés du fichier d'epic (revue P2, L4a ; `epic/70` et `epic/80` n'y touchent que les l. 520-521, `epic/99` et `epic/100` n'ajoutent que la l. 30 à `onboarding.tex`, hors des lignes de cette fiche : pas de conflit de texte). PDF non commités (le PDF `admin-manual.pdf` publié porte l'ancienne phrase jusqu'à sa régénération à la release) ; manuel vérifié **PDF compris**, aplati, sur `onboarding` et `premier-demarrage` : `grep` de la valeur « accuse à tort » et « Seul un administrateur » après réécriture.
- [x] **T5 — Gate ciblé** : `npm run check`, `npm run lint-i18n-ownership` (la clé neuve a son propriétaire : lire la règle avant de la placer), `npm run test:unit -- DemoBanner` puis `test:unit` complet (voie frontend, sous `mem-guard`) ; `cargo nextest run -E 'binary(textes_coherents) | binary(i18n_e2e)'` (les catalogues sont lus par des gardes Rust : G-clés présentes dans les quatre locales) ; `cargo fmt --all -- --check`. Gate complet et E2E complet à l'orchestrateur (voie rapide de la v0.26.1).
- [x] **T6 — Recette visuelle** : captures hors dépôt (`kesh-gate-logs/e102/`), thème clair, **installation de démonstration jetable** (jamais le NAS) : (1) drapeau absent → le toast neuf ; (2) un rôle non administrateur n'a pas le bouton (rien à capturer : dire que l'état est inchangé) ; (3) le 403 « rôle » : rétrograder l'administrateur dans une seconde session puis cliquer avec la première (si trop coûteux, le dire : couvert par le test de composant T1).

## Version, migration, contrat de l'API

- **Migration : aucune.** Release `c`. **Contrat de l'API : inchangé** (aucun code, aucun statut ne change) ; seul un texte du frontend et son catalogue changent.

## Modules (règle de splitting)

Frontend (`shared/components`) et `kesh-i18n` (catalogues) : deux modules ; manuel et test hors compte. Règle non atteinte.

## Dev Notes

- **Le défaut voisin** : la page de réinitialisation affiche aussi la confirmation (#534, texte du dialogue) et la navigation après coup (#1199) : autres issues, hors story.
- Le cas « production configurée, au-delà de l'étape 2 » rend lui aussi `ONBOARDING_RESET_FORBIDDEN`, mais la bannière ne se montre que pour `isDemo` : il n'est pas atteignable depuis le bouton **sauf concurrence** (voir ci-dessous). Un client d'API qui l'appelle lit le message du serveur, inchangé.

- **Angle mort assumé (revue P5, M3)** : le toast dure 6 s (`ERROR_DURATION`, `notify.ts:25`), durée de toutes les erreurs du projet, pour un texte de 182 caractères, plus long qu'une lecture posée en 6 s ; la durée n'est pas changée dans cette story. La charte d'interface, en cours de décision, traite la durée des erreurs pour tout l'écran ; le texte reste au manuel, qui donne la marche à suivre.
- **Angle mort assumé (revue P2, L1)** : `env_flag_enabled` (`onboarding.rs:82-89`) n'accepte que `1`, `true`, `yes`, `on` (sans casse) ; une valeur non reconnue (`oui`, `y`, `enabled`) refuse comme une variable absente, d'où « n'est pas posée à true » et non « n'est pas posée » ; cas rare, sans effet sur comptes ni données : écrit, non codé.
- **Angle mort assumé (revue P1, L1)** : si une autre session a déjà fait passer l'installation en production, la bannière (montée sur un `isDemo` client périmé) reçoit `ONBOARDING_RESET_FORBIDDEN` par la garde `!is_demo && step > 2` (`kesh-seed/src/lib.rs:592-593`) et affiche le message neuf « variable non posée » même si elle l'est. Cas rare, qui ne fausse ni comptes ni données ; écrit, non codé.

## Notes de version

*Corrigé* : le refus de réinitialiser une démonstration, quand la variable `KESH_PRODUCTION_RESET` n'est pas posée sur le serveur, le dit au lieu d'affirmer que seul un administrateur le peut. *(refs #1961)*

## Dev Agent Record

### Agent Model Used

Opus 5.5 (workflow `bmad-dev-story`).

### Debug Log References

`kesh-gate-logs/e102/102-3/` : `mutations.log`, `gate-front.log`, `gate-rust.log`, `sites.log`, `captures/`, `backend.log`.

### Completion Notes List

- **T0** : `git grep demo-reset-forbidden` : catalogues (4), `DemoBanner.svelte`, annotation de `i18n-keys.test.ts`, fiches anciennes. Les PDF aplatis (`pdftotext`) portent encore l'ancienne phrase (`user-manual.pdf`, `admin-manual.pdf`) : attendu, régénérés à la release. Les diffs des Epics 99 et 100 ne sont pas relus ici (lignes de la fiche inchangées sur la branche après `git pull`).
- **T1** : `DemoBanner.test.ts` (3 cas). Rouge sur le composant de `origin/main` : les 3 tests rougissent (les deux cas de non-régression aussi, le composant d'origine n'appelant pas `notifyError`) ; verts après correctif.
- **T2** : `handleReset` en `if` explicite (code `ONBOARDING_RESET_FORBIDDEN`, puis statut 403, puis le reste), tout par `notifyError` ; `toast` retiré ; clé `demo-reset-not-enabled` dans les 4 catalogues ; repli français égal au fr-CH.
- **T3** : M1, M2, M3, M5 et M4 jouées (`mutations.log`) : chacune rougit un test ; fichier restauré par `git checkout`, touché, `git diff` vide. M4 : aucun test de repli distinct n'existait pour cette clé ; le repli est asserté dans `DemoBanner.test.ts` (`i18nMsg` simulé rend `clé::repli`).
- **T4** : `onboarding.tex` (R1210) et `premier-demarrage.tex` (R1211) réécrits, avec « l'exploitant, la personne qui gère le serveur ». R1212 à R1219 non utilisés. PDF ni régénérés ni commités. `sitesTotal` 4314 -> 4315 (posé à 0, lu 4315).
- **T5** : `npm run check` 0 erreur ; `lint-i18n-ownership` PASS ; `test:unit` 425 fichiers, 7444 tests verts ; `build` OK ; `cargo fmt --all -- --check` OK ; `cargo nextest` `textes_coherents` + `i18n_e2e` : 55 sur 55 verts. Gate complet et E2E complet non joués (orchestrateur). Le verrou `.gate.lock` n'a servi qu'au gate Rust ; les passes frontend sont passées par `mem-guard` seul (verrou occupé par d'autres gates).
- **T6** : base jetable `kesh_1023`, backend du worktree sur le port 3023 sans `KESH_PRODUCTION_RESET`, démonstration par l'assistant, Réinitialiser puis Confirmer : le toast neuf s'affiche (`captures/3-toast-reglage-absent.png`, `1-banniere.png`, `2-dialogue.png`), thème clair. Le dialogue reste ouvert après le refus : comportement inchangé. Cas (2) : bouton masqué hors Admin, inchangé, rien à capturer. Cas (3) (403 de rôle) non rejoué en recette, couvert par le test de composant.

- **Durée des avis** (revue P1, L2) : `notifyError` (`notify.ts`, `ERROR_DURATION` = 6000 ms) remplace `toast.error` sans durée pour les trois messages ; les deux messages inchangés (`demo-reset-forbidden`, `demo-reset-error`) passent donc à 6 s. Changement assumé, par cohérence avec les autres avis d'erreur ; aucun code.

### File List

`frontend/src/lib/shared/components/DemoBanner.svelte`, `DemoBanner.test.ts` (neuf), `frontend/src/lib/shared/i18n-keys.test.ts`, `crates/kesh-i18n/locales/{fr,en,de,it}-CH/messages.ftl`, `docs/manual/fr/chapitres/utilisateur/onboarding.tex`, `docs/manual/fr/chapitres/administration/premier-demarrage.tex`, cette fiche.

## Change Log

- 2026-12-10 — Fiche rédigée (Sonnet 5.5) ; statut `ready-for-dev` ; validation à lancer par l'orchestrateur.
- 2026-12-10 — validation P1 (Opus) 0/0/1/5 ; remédiée : M1 (T4 réécrit aussi `premier-demarrage.tex:467`, fichier à déclarer à l'epic par l'orchestrateur), L1 à L5.
- 2026-12-10 — validation P2 (Sonnet) 0/0/0/4 ; remédiée : L1 (« posée à true », angle mort des valeurs non reconnues écrit), L2 (ponctuation de de/it/en), L3 (cible du toast : deux phrases, capture T6), L4 (fichiers déclarés à l'epic, marqueurs `% R` du bloc R1210-R1219).
- 2026-12-10 — validation P3, passe ciblée (Haiku) 0/0/1/2 ; remédiée, passe ciblée à suivre.
- 2026-12-10 — validation P4, passe ciblée (Sonnet) 0/0/2/2 ; remédiée par l'orchestrateur, variante la plus simple : texte court (constat avec le nom du réglage, à qui s'adresser, renvoi au manuel ; la marche à suivre reste au manuel), affichage par `notifyError` (M2), « reimpostazione » en italien (M1), AC 1 aligné (L1, L2). Passe ciblée à suivre.
- 2026-12-10 — validation P5, passe ciblée (Haiku) 0/0/3/1 ; remédiée : M1 (traductions des deux phrases en toutes lettres, renvoi « en français »), M2 (T1 asserte `notifyError`, mutation M5, T2 nomme le changement), M3 (durée de 6 s : angle mort assumé, charte d'interface), L1 (T4 : « l'exploitant, la personne qui gère le serveur »).
- 2026-12-10 — validation P6, passe ciblée (Sonnet) 0/0/0/4, LOW de texte corrigés par un agent, vérifiés par grep, sans passe de plus. **Validation close** : P1 Opus 0/0/1/5, P2 Sonnet 0/0/0/4, P3 ciblée Haiku 0/0/1/2, P4 ciblée Sonnet 0/0/2/2 (variante courte du message), P5 ciblée Haiku 0/0/3/1, P6 ciblée Sonnet 0/0/0/4.
- 2026-12-10 — développement (Opus 5.5) : test rouge, correctif, mutations, manuel, gate ciblé, recette T6 ; statut `review`.
- 2026-12-10 — revue de code P1 (Opus) 0/0/1/3 ; remédiée (marqueur R1211, phrase du bouton, durée des avis déclarée, sprint-status)
- 2026-12-10 — revue de code P2, passe ciblée (Sonnet, commit `c29cb02f7`) : 0/0/0/2, LOW de texte (phrase R1210 sur la session renouvelée, commentaire de sprint-status) corrigés par l'orchestrateur et vérifiés par grep, sans passe de plus. **Boucle de revue close** : P1 Opus 0/0/1/3 ; P2 ciblée Sonnet 0/0/0/2. Gate complet et E2E complet lancés sur idefix.
- 2026-12-10 — **story close** : gate complet vert sur idefix (gate-ci 7579 passés, 0 échoué ; E2E 689 passés, 23 ignorés, 7 échecs, tous de la KF-029 #97 au tableau de `docs/testing.md`), tête `a47b86902`.
