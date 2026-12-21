# Story 113.1 : les étapes de l'assistant de configuration réservées à l'Administrateur (#2072)

Status: drafted

*Epic 113 (sécurité, v0.29.0), story 113-1 ; issue [#2072](https://github.com/guycorbaz/kesh/issues/2072) (`bug`, **P1**). **Sans migration.** Fiche rédigée le 2026-12-21 (Opus 5.5) ; **tout le code cité est lu sur `epic/113-securite` à `b030868e3`** (= `main` `c9a3706ab` + kickoff). Motif repris sans l'inventer : Story **25-1a** (#377, `/onboarding/reset` sortie du groupe « tout rôle » vers le bloc d'administration) et Story **64-1** (#1712, `PUT /profile/mode`, même déplacement). Confidentialité (fichier d'epic) : cette fiche ne dit rien de plus que l'issue.*

## Story

En tant qu'**Administrateur d'une installation Kesh**,
je veux que **seul un Administrateur puisse franchir les étapes de l'assistant de configuration**,
afin qu'**un utilisateur Comptable ou Consultation ne puisse pas configurer l'installation à ma place** (langue, mode, démonstration, production, plan, coordonnées, compte bancaire, premier exercice).

## Prémisse vérifiée au code

- **L'inventaire clos des routes `/onboarding/*`** de `crates/kesh-api/src/lib.rs` (`grep -n '"/api/v1/onboarding' crates/kesh-api/src/lib.rs` : **douze** lignes, aucune autre route `onboarding` dans `routes/test_endpoints.rs`) :

| # | Route | Handler (`routes/onboarding.rs`) | Groupe aujourd'hui | Ligne | Sort |
|---|---|---|---|---|---|
| 1 | `POST /onboarding/reset` | `reset` (`:319`) | `admin_routes` | `:634` | **inchangée** (déjà Admin, fermée aux clés) |
| 2 | `GET /onboarding/state` | `get_state` (`:137`) | `authenticated_routes` | `:1709` | **reste ouverte à tout rôle** (voir ci-dessous) |
| 3 | `POST /onboarding/language` | `set_language` (`:162`) | `authenticated_routes` | `:1713` | → `admin_routes` |
| 4 | `POST /onboarding/mode` | `set_mode` (`:201`) | idem | `:1717` | → `admin_routes` |
| 5 | `POST /onboarding/seed-demo` | `seed_demo` (`:254`) | idem | `:1721` | → `admin_routes` |
| 6 | `POST /onboarding/start-production` | `start_production` (`:352`) | idem | `:1725` | → `admin_routes` |
| 7 | `POST /onboarding/org-type` | `set_org_type` (`:382`) | idem | `:1729` | → `admin_routes` |
| 8 | `POST /onboarding/accounting-language` | `set_accounting_language` (`:425`) | idem | `:1733` | → `admin_routes` |
| 9 | `POST /onboarding/coordinates` | `set_coordinates` (`:519`) | idem | `:1737` | → `admin_routes` |
| 10 | `POST /onboarding/bank-account` | `set_bank_account` (`:628`) | idem | `:1741` | → `admin_routes` |
| 11 | `POST /onboarding/skip-bank` | `skip_bank` (`:860`) | idem | `:1745` | → `admin_routes` |
| 12 | `POST /onboarding/finalize` | `finalize` (`:1029`) | idem | `:1749` | → `admin_routes` (**l'issue ne la nomme pas** ; même nature que les neuf autres : elle crée le premier exercice, les taux de TVA et complète les réglages de facturation, `:1115-1290`) |

- **Les dix gardes sont des états, pas des droits** : `lock_state_at_step(tx, expected, …)` (`:1536-1550`) compare `step_completed` sous verrou ; `finalize_inner` exige `7 ≤ step ≤ 8` (`:1115`). Aucun handler ne lit `current_user.role`. **Prémisse de l'issue exacte.**
- **`GET /onboarding/state` reste ouverte : l'application en a besoin pour tout rôle.** Preuves au code :
  - `frontend/src/routes/(app)/+layout.ts:15-24` : toute page de l'application appelle `onboardingState.fetchState()` (→ `GET /api/v1/onboarding/state`, `features/onboarding/onboarding.api.ts:5`) **pour tout utilisateur connecté**, puis renvoie vers `/onboarding` aux étapes incomplètes (`:33-44`) et synchronise le mode Guidé/Expert (`:27-29`, `syncModeFromServer`) ;
  - `routes/(app)/+layout.svelte:399-401` (`showIncompleteBanner`) et `shared/components/DemoBanner.svelte:5` lisent le même état pour tout rôle ;
  - la lecture ne révèle que l'avancement de l'assistant, le mode, `isDemo` et `isStub` (`OnboardingResponse`, `:90-125`), rien qu'un Consultation ne voie déjà à l'écran.
  - **Angle mort assumé** (règle « les cas rares s'écrivent ») : `get_state` passe par `get_or_init_state` (`:1515-1522`), qui **insère** la ligne d'état par défaut (étape 0) si elle manque (`kesh-db/src/repositories/onboarding.rs:65`). Cela n'arrive que sur une base neuve avant le premier appel ; la ligne posée est celle qu'aurait posée l'Administrateur ; aucune donnée de l'utilisateur n'est touchée. Non codé ; écrit ici.
- **La garde cible** : le bloc `admin_routes` (`lib.rs:334` → `// KESH-ADMIN-ROUTES-END` `:687`) se ferme par deux `route_layer` : `require_admin_role` (`:677-679`, `403 FORBIDDEN` au Comptable et au Consultation) puis `require_not_pat` (`:684-686`, `403 API_KEY_ADMIN_FORBIDDEN` à **toute** clé d'API, même créée par un Administrateur). « Même garde que `/onboarding/reset` » = **les deux couches**. ⚠️ Toute route s'ajoute **au-dessus** de la ligne `// ⚠️⚠️ TOUTE ROUTE S'AJOUTE AU-DESSUS DE CETTE LIGNE` (`:665`) : chaînée après, elle échapperait aux deux couches (commentaire `:667-675`, assertions de source de `admin_pat_denied_e2e`).
- **Conséquence pour les clés d'API, à trancher (Question 1)** : `crates/kesh-api/tests/acteur_cle_e2e.rs:1616-1642` (`cle_finalise_l_installation`) **prouve aujourd'hui qu'une clé finalise l'installation** (trace au nom de la clé). Avec la garde de `/onboarding/reset`, ce geste devient `403 API_KEY_ADMIN_FORBIDDEN` et ce test doit changer. Le guide de l'API ne promet pas l'assistant aux clés ni à tout rôle (`grep -n onboarding docs/api-external.md` : `:313` dit l'étape bancaire « réservée à l'interface », `:1913-1915` décrit le corps de `finalize` sans nommer de rôle).
- **Le frontend ne sait pas qu'un non-administrateur peut arriver dans l'assistant.** `routes/(app)/+layout.ts:39-44` renvoie **tout** utilisateur vers `/onboarding` tant que l'installation est sous l'étape 3 (démonstration) ou 6 (production) ; `routes/onboarding/+page.svelte` rend alors les écrans d'étape (`:603-` , `onboardingScreenFor`, `features/onboarding/onboarding-screens.ts:55-`), dont les boutons recevront désormais `403`. Seul le lien *Restaurer une sauvegarde* lit déjà le rôle (`+page.svelte:76-81`, R010). La bannière « Configuration incomplète » (`shared/components/IncompleteBanner.svelte`) offre à tout rôle le lien *Terminer la configuration* vers `/onboarding` (étapes 6 et 7, `showIncompleteBanner`, `onboarding-screens.ts:79-85`).

## Critères d'acceptation

1. **AC1 (garde serveur, dix routes)** : les routes 3 à 12 du tableau répondent **`403 FORBIDDEN`** à un utilisateur **Comptable** et **Consultation** authentifié, à **toutes les étapes** — notamment à l'étape attendue par la route (sinon le refus d'état masquerait l'absence de garde). Le refus ne change ni `onboarding_state` (`step_completed`, `version`, `is_demo`, `ui_mode`), ni `companies`, ni `audit_log` (aucune entrée neuve).
2. **AC2 (clés d'API)** : selon la réponse à la Question 1 — *recommandation* : les dix routes répondent `403 API_KEY_ADMIN_FORBIDDEN` à une clé `read-write` créée par un Administrateur (garde de `/onboarding/reset`) ; `acteur_cle_e2e::cle_finalise_l_installation` devient un test de refus, et l'attribution des traces de la finalisation se prouve par une session d'Administrateur (`ACTIONS_FINALISATION`, `:1576`).
3. **AC3 (l'Administrateur inchangé)** : le parcours complet en session d'Administrateur reste vert, démonstration et production (`onboarding_e2e::full_onboarding_flow_demo_path`, `onboarding_path_b_e2e`, `onboarding_bank_account_e2e`, `onboarding_audit_e2e`, `fiscal_years_e2e` `:961-1165`, `credit_card_e2e` `:509-560`), sans assertion changée.
4. **AC4 (`/state` reste lue par tous)** : `GET /onboarding/state` répond `200` à un Consultation et à un Comptable (sonde positive, nouveau test) ; `get_state_requires_auth` (`onboarding_e2e.rs:188`) reste vert (`401` sans jeton).
5. **AC5 (gardes statiques)** : `admin_pat_denied_e2e` — `ADMIN_COUPLES` (`:60`) reçoit les dix couples, le commentaire de compte (`:46-55`, « 72 constructeurs ») passe à la valeur **recomptée depuis la source** par `block_declares_exactly_the_listed_couples`, et le commentaire du compte historique (`:892`) suit le motif de la 25-1a. `audit_route_registry` reste vert **sans changement de statut** (le registre est indexé par handler, non par groupe : `LIB_ROUTES` `:942-952` ; `the_registry_partition_is_what_the_story_declares` ne bouge pas) ; si le développeur y ajoute un commentaire de groupe, il le dit au Dev Agent Record.
6. **AC6 (frontend : un rôle ne voit pas ce qu'il ne peut faire)** — règle de Guy du 2026-12-15 :
   - un utilisateur **non administrateur** qui arrive sur `/onboarding` (renvoi de `(app)/+layout.ts` ou adresse tapée) voit **un écran unique, neutre**, `data-testid="onboarding-screen-admin-only"`, qui dit que la configuration n'est pas terminée et que seul un administrateur peut la mener à bien ; **aucun** bouton d'étape, ni le lien de restauration (déjà R010) ; la déconnexion reste possible (le moyen déjà offert par la mise en page de l'assistant ; s'il n'y en a pas, un bouton *Se déconnecter*) ;
   - l'écran se choisit dans `onboardingScreenFor` (`onboarding-screens.ts:55`) par une entrée `isAdmin: boolean` **obligatoire**, testée dans `onboarding-screen-for.test.ts` ; la page terminée (étape ≥ 8, `OnboardingDone`) n'est pas concernée ;
   - la bannière « Configuration incomplète » garde son texte pour tout rôle, mais le lien *Terminer la configuration* n'est rendu **qu'à l'Administrateur** ; aux autres, une phrase neutre (« l'administrateur doit la terminer »).
   - Clés i18n neuves dans les **quatre** catalogues (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), avec repli français dans le composant (les messages peuvent ne pas être chargés avant l'étape 1, `+page.svelte` `onMount`) ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` recompté **depuis la garde**.
7. **AC7 (manuel)** : voir § *Manuel* ; chaque règle visible y figure une fois, avec son marqueur.
8. **AC8 (guide de l'API)** : `docs/api-external.md`, à côté du paragraphe de `PUT /profile/mode` (`:86`, même forme) : les étapes `POST /api/v1/onboarding/*` (dix routes nommées) sont réservées à l'Administrateur ; Comptable et Consultation reçoivent `403 FORBIDDEN`, toute clé `403 API_KEY_ADMIN_FORBIDDEN` (selon Q1) ; `GET /onboarding/state` reste lue par tout rôle. La liste des opérations « dans l'interface web » (`:82`) et le décompte des exceptions de `:233` se relisent : s'ils comptent les routes d'administration, ils se recomptent.
9. **AC9 (aucune migration, aucune route ajoutée ni retirée)** : `ls crates/kesh-db/migrations/*.sql | wc -l` inchangé ; le nombre de routes de `lib.rs` inchangé (déplacement seulement).

## Tâches

- [ ] **T0** — Relire à la tête de la branche les lignes citées (`lib.rs:620-690`, `:1700-1755`, `routes/onboarding.rs`, `acteur_cle_e2e.rs:1569-1642`, `admin_pat_denied_e2e.rs:40-75`, `:880-900`) ; corriger au Dev Agent Record celles qui ont bougé. Lire la réponse de Guy à la Question 1 au Change Log ; sans réponse, appliquer la recommandation et le dire.
- [ ] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #2072`), **chaque test nomme sa mutation** :
  - [ ] `crates/kesh-api/tests/onboarding_e2e.rs` (ou un fichier neuf `onboarding_roles_e2e.rs`, au choix du développeur, dit au Dev Agent Record), patron `reset_by_comptable_is_forbidden` (`:119-163`) : **un test par route** (dix), chacun pour Comptable **et** Consultation, l'état d'onboarding **amené à l'étape attendue par la route** (`UPDATE onboarding_state SET step_completed = …`, et la société et le plan requis pour 7-12 par les mêmes préparations que `onboarding_path_b_e2e`), puis : statut `403`, `error.code == "FORBIDDEN"`, `step_completed` et `version` inchangés, `MAX(audit_log.id)` inchangé. **M1** : remettre une route dans `authenticated_routes` → son test rougit. **M2** : la chaîner après le `route_layer` de `require_admin_role` → rougit (et `admin_pat_denied_e2e` aussi).
  - [ ] Sonde positive AC4 : `GET /onboarding/state` en Consultation → `200`. **M3** : déplacer `/state` dans le bloc admin → rougit.
  - [ ] Clés (AC2, selon Q1) : une clé `read-write` d'Administrateur sur les dix routes → `403 API_KEY_ADMIN_FORBIDDEN` (peut s'écrire comme boucle dans `admin_pat_denied_e2e`, qui itère déjà `ADMIN_COUPLES`) ; `acteur_cle_e2e::cle_finalise_l_installation` réécrit en conséquence.
- [ ] **T2 — Le serveur** (`crates/kesh-api/src/lib.rs` seul) : déplacer les dix `.route(...)` de `authenticated_routes` vers `admin_routes`, **au-dessus** de `// ⚠️⚠️ TOUTE ROUTE S'AJOUTE AU-DESSUS`, regroupées près de `/onboarding/reset` avec un commentaire `// Story 113-1 (#2072)` qui dit « garde de droit, et non plus seulement d'état » (sans scénario) ; laisser `/onboarding/state` où elle est, avec un commentaire qui dit pourquoi (lue par la mise en page de l'application pour tout rôle). Mettre à jour le commentaire d'en-tête de `authenticated_routes` (`:1440`, « onboarding ») et le doc-comment de module de `routes/onboarding.rs` (`:1-13`, ajouter « réservées à l'Administrateur, sauf `GET state` »). **Aucun handler ne change.**
- [ ] **T3 — Le frontend** (domaine `features/onboarding` + `routes/onboarding/+page.svelte` + `shared/components/IncompleteBanner.svelte`) :
  - [ ] `onboarding-screens.ts` : écran `'admin-only'` dans le type `OnboardingScreen`, choisi **avant** tout écran d'étape quand `!isAdmin` et l'état chargé, sauf l'écran terminé (≥ 8) ; tests `onboarding-screen-for.test.ts` (non-admin à chaque étape 0-7 → `admin-only` ; Admin → inchangé ; étape ≥ 8 → inchangé).
  - [ ] `+page.svelte` : passer `isAdmin: authState.currentUser?.role === 'Admin'` ; rendre l'écran neutre. Test de composant (patron `onboarding-restore-link.test.ts`) : Comptable → testid `onboarding-screen-admin-only`, aucun `button` d'étape ; Admin → `onboarding-screen-0`.
  - [ ] `IncompleteBanner.svelte` : propriété **obligatoire** `canFinish: boolean` (un oubli échoue à `npm run check`), passée par `(app)/+layout.svelte:401` (`isAdmin`, déjà calculé `:81`) ; tests dans `incomplete-banner.test.ts` (lien présent / absent).
  - [ ] Quatre `messages.ftl` ; `sitesTotal` recompté depuis la garde ; `npm run lint-i18n-ownership`.
  - [ ] E2E : `frontend/tests/e2e/onboarding-admin-seul.spec.ts` (neuf ; `seedTestState` d'un état d'onboarding incomplet avec un Comptable — vérifier au code les préréglages disponibles de `routes/test_endpoints.rs` ; à défaut, la spec s'écrit sur l'étape 6 de production, `createUser(page, 'Comptable')`) : le Comptable connecté voit `onboarding-screen-admin-only` ; la bannière de l'application n'a pas de lien. Contrôles par `data-testid` seulement.
- [ ] **T4 — Propagation** (grep du symptôme, après le patch) : `grep -rn "onboarding/" crates/kesh-api/tests frontend/tests scripts docs/api-external.md docs/manual` — tout appel d'une étape fait **par un autre rôle que l'Administrateur** ou par une clé se corrige ou se déclare ; sites connus : `acteur_cle_e2e.rs:1636`, `credit_card_e2e.rs:509-560` (session ? à vérifier), `fiscal_years_e2e.rs:961-1165`, specs Playwright `onboarding-*.spec.ts`, `bank-*.spec.ts` (connectées en `admin` ? à vérifier), `scripts/recette-montee.sh` (`grep -n onboarding`).
- [ ] **T5 — Recette visuelle** (hors dépôt, `kesh-gate-logs/e113/113-1/`, thème clair, base jetable, jamais la base du NAS) : écran neutre de l'assistant pour un Comptable ; bannière « Configuration incomplète » vue par un Comptable (sans lien) et par l'Administrateur (avec lien).
- [ ] **T6 — Manuel et guide de l'API** : § *Manuel* ci-dessous ; AC8.
- [ ] **T7 — Gates** : ciblé entre deux passes (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(onboarding_e2e) | binary(admin_pat_denied_e2e) | binary(acteur_cle_e2e) | binary(audit_route_registry)'` ; frontend `npm run check`, `npx vitest run src/lib/features/onboarding src/routes/onboarding src/lib/shared`, `lint-i18n-ownership`) ; **gate complet et E2E complet** au dernier commit de code (fichier d'epic, § *Gates*). Cargo seulement dans la cible `/mnt/321aa18f-b3fd-467a-87ff-e792ae828c17/kesh-cargo/113-1` (second disque).

## Manuel

Règles visibles (règle de Guy du 2026-12-01), **écrites une fois**, renvoi `\ref` ailleurs (consigne du 2026-12-15). Marqueurs **R1861 à R1864** (le plus haut relevé sur toutes les branches et worktrees le 2026-12-21 est **R1860**, `story/112-1-manuels-et-site`, qui emploie R1815-R1860 : la plage R1830 prévue d'abord **n'est pas libre**). Contrôle à la fusion : `git grep -ohE '% R186[1-4]\b' docs/manual | sort | uniq -c` = une occurrence chacun.

- `docs/manual/fr/chapitres/administration/securite.tex`, tableau des rôles (ligne *Admin*, `:140`, % R1511) : ajouter « Il mène l'assistant de configuration. » — **marqueur R1861** (la ligne garde R1511 ; si deux marqueurs sur une ligne gênent, la phrase va dans l'alinéa qui suit le tableau, `:146`).
- `docs/manual/fr/chapitres/utilisateur/onboarding.tex`, § *Choisir son point de départ* (`:7-37`, voisin de R009/R010) : « Seul un administrateur mène l'assistant. Un autre utilisateur qui se connecte avant la fin de la configuration voit un message qui l'invite à s'adresser à l'administrateur. » — **R1862**.
- Même chapitre, là où la bannière « Configuration incomplète » est décrite (`grep -n "incomplète" docs/manual/fr/chapitres/utilisateur/*.tex`) : « Le lien *Terminer la configuration* n'apparaît qu'à l'administrateur. » — **R1863**.
- Manuel d'administration, chapitre *Sécurité*, point des clés d'API (`\S\ref{sec:api-keys}`, point *Administration*) : si Q1 suit la recommandation, l'assistant rejoint les gestes fermés aux clés — une phrase, **R1864** ; sinon, rien.
- Contrôle : PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), `assistant` et `administrateur` ; aucune phrase existante ne doit dire qu'un autre rôle peut configurer (`grep -n -i "assistant" docs/manual/fr/chapitres/administration/premier-demarrage.tex` : `:23`, `:27`, `:377-408` relus).

## Questions pour Guy

1. **Les clés d'API et l'assistant.** « Même garde que `/onboarding/reset` » ferme aussi les dix étapes à toute clé d'API (`403 API_KEY_ADMIN_FORBIDDEN`). Aujourd'hui un test prouve qu'une clé peut finaliser l'installation (`acteur_cle_e2e::cle_finalise_l_installation`). *Recommandation* : fermer aux clés, comme la remise à zéro et le mode d'interface (64-1) — l'assistant ne se mène que dans l'interface, et le guide le dit déjà de l'étape bancaire ; le test devient un test de refus. Variante : garde de rôle seule, clés d'un Administrateur admises (un bloc de routes de plus dans `lib.rs`, sans précédent).
2. **⚠️ aux notes de version ?** Le guide de l'API ne promettait l'assistant ni à tout rôle ni aux clés : la règle de l'epic n'exige pas de ⚠️. *Recommandation* : un ⚠️ quand même, sur le modèle de `PUT /profile/mode` en v0.20.1 (`api-external.md:86`), puisque des appels qui passaient reçoivent désormais `403` ; la v0.29.0 est déjà une release `b`, aucun numéro ne change. **À publier après la mise à jour du NAS** (confidentialité, fichier d'epic).

## Version, modules

Aucune migration ; aucune route ajoutée ni retirée ; release `b` déjà acquise (113-2). **Modules** (code de production) : `kesh-api` (`lib.rs` seul) ; frontend `features/onboarding` (avec sa page `routes/onboarding/+page.svelte`) ; `shared/components` (bannière) — trois, sous la borne de cinq. Catalogues i18n, tests, manuel et guide ne comptent pas.

## Recoupements

- `crates/kesh-api/src/lib.rs` : 111-4, 111-5 (autres groupes de routes), 112-* : le second arrivé résout (fichier d'epic).
- `tests/admin_pat_denied_e2e.rs` (`ADMIN_COUPLES`) : toute autre story qui ajoute une route d'administration dans la même release — recompter à l'intégration.
- `securite.tex` : 112-1 (étiquette `\label{sec:securite}`), 113-2, 113-3 ; garder les deux côtés.
- `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`) : compteur, se recompte après la fusion.

## Notes de version

*(À publier après la mise à jour du NAS.)* Sécurité : les étapes de l'assistant de configuration sont réservées à l'Administrateur ; un autre utilisateur qui se connecte avant la fin de la configuration voit un message qui l'invite à s'adresser à l'administrateur. ⚠️ API (selon Q2) : `POST /api/v1/onboarding/*` répond `403 FORBIDDEN` au Comptable et au Consultation, `403 API_KEY_ADMIN_FORBIDDEN` à toute clé ; `GET /api/v1/onboarding/state` reste lue par tout rôle.

## Dev Notes

- **Ne pas inventer de garde dans les handlers** : la garde est de groupe (`route_layer`), comme pour `/onboarding/reset` ; un `if current_user.role != Admin` dans chaque handler doublerait la règle et ne serait pas couvert par `admin_pat_denied_e2e`.
- **Précédence des refus** : la couche anti-clé est extérieure au RBAC (`lib.rs:680-683`) ; une clé reçoit `API_KEY_ADMIN_FORBIDDEN` même créée par un Comptable (décision D6).
- **Ordre de l'état et du droit** : le droit répond avant le handler, donc avant la garde d'étape ; un test qui ne placerait pas l'état à l'étape attendue verrait un `403` de toute façon, mais ne prouverait rien de l'ancien chemin : AC1 exige l'étape attendue.
- **Données de test** : `seed_accounting_company` et `mark_onboarding_complete` (`kesh_db::test_fixtures`) ; un utilisateur Comptable s'insère comme dans `reset_by_comptable_is_forbidden` (`onboarding_e2e.rs:126-140`).
- **`#[sqlx::test(migrations = "../kesh-db/test-schema")]`** pour tout test neuf (squash ; `test_schema_guard.rs`).

### References

- [Source: crates/kesh-api/src/lib.rs#334-687 (admin_routes), #1440-1750 (authenticated_routes)]
- [Source: crates/kesh-api/src/routes/onboarding.rs#1-13, #137, #1115, #1515-1550]
- [Source: crates/kesh-api/tests/onboarding_e2e.rs#119-163, #188]
- [Source: crates/kesh-api/tests/admin_pat_denied_e2e.rs#40-75, #892]
- [Source: crates/kesh-api/tests/acteur_cle_e2e.rs#1569-1642]
- [Source: crates/kesh-api/tests/audit_route_registry.rs#942-952]
- [Source: frontend/src/routes/(app)/+layout.ts ; frontend/src/routes/onboarding/+page.svelte#65-81, #603 ; frontend/src/lib/features/onboarding/onboarding-screens.ts#55, #79]
- [Source: docs/api-external.md#82, #86, #233, #313]
- [Source: docs/manual/fr/chapitres/administration/securite.tex#130-146 ; docs/manual/fr/chapitres/utilisateur/onboarding.tex#7-37]
- [Source: _bmad-output/planning-artifacts/epic-113-securite.md]

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-21 — Fiche rédigée (Opus 5.5), statut `drafted` : inventaire clos des douze routes `/onboarding/*` (dix à déplacer, dont `finalize` que l'issue ne nomme pas ; `/state` reste ouverte, preuve au code ; `/reset` inchangée) ; conséquence pour les clés relevée (`acteur_cle_e2e`) ; marqueurs R1861-R1864 (R1830-R1839 pris par la 112-1) ; deux questions pour Guy. Validation à lancer.
