# Story 2067 : « Rester connecté sur cet appareil »

Status: superseded

> **SUPERSEDED le 2026-12-12** (décision de Guy, Project Lead) : cette fiche est **découpée** en deux, remédiées de la validation P1 (rapport `kesh-gate-logs/s2067/validation-P1.md`, 0/1/11/9) et des décisions Q1 à Q4 du 2026-12-12 :
> - `2067a-rester-connecte-serveur.md` — migration, backend, réglage de l'administrateur à l'écran, bouton « Continuer ma session », manuel d'administration ;
> - `2067b-rester-connecte-case.md` — case de l'écran de connexion, E2E, manuel utilisateur.
>
> Le texte ci-dessous est conservé comme historique de la validation P1 ; **il ne se développe pas** (bornes 1-90 jours, Q1 à Q4 ouvertes et parade « changez votre mot de passe » y sont périmées).

<!-- Fiche rédigée le 2026-12-12 (Opus 5.5) par bmad-create-story. Statut « drafted » jusqu'à la clôture de la boucle de validation (CLAUDE.md § Review Iteration Rule) et aux réponses du Project Lead (Q1 à Q4). -->

- **Issue** : #2067 (CR, `enhancement`), milestone **v0.27.0** (coupure le 2026-12-17 à midi, release le 2026-12-18).
- **Décision du Project Lead du 2026-12-12** : une case « Rester connecté sur cet appareil » à l'écran de connexion ; cochée, la session de cet appareil échappe à la durée d'inactivité mais **expire dans tous les cas au bout d'une durée absolue configurable** — jamais de session sans fin ; non cochée, rien ne change.
- **Hors epic** (story isolée, comme `1582-nom-comptabilite`), branche `story/2067-rester-connecte`, partie de `origin/main` (v0.26.1, `550077842`).
- **Migration** : oui (§ Conception, C3). Release `b` ; la v0.27.0 en porte déjà une (`20261207000001_leases.sql`, Epic 80).

## Story

En tant qu'**utilisateur de Kesh sur mon propre ordinateur**,
je veux **cocher « Rester connecté sur cet appareil » en me connectant**,
afin de **ne pas retaper mon nom et mon mot de passe à chaque reprise**, sachant que **la session finit tout de même au bout d'une durée fixe** et qu'**aucun autre appareil n'en profite**.

## Intention

Aujourd'hui, la session se ferme après la durée d'inactivité N réglée dans *Administration → Paramètres → Session* (60 minutes par défaut, de 1 minute à 24 heures). Le cookie de renouvellement vit 30 jours dans le navigateur, mais l'échéance d'inactivité, portée par la ligne de `refresh_tokens` et par le jeton d'accès, l'emporte. Sur son poste personnel, l'utilisateur se reconnecte donc plusieurs fois par jour.

La case ouvre une **session longue, à échéance absolue** : posée une fois à la connexion (`connexion + D`), elle ne bouge plus — ni l'activité, ni le renouvellement, ni le battement ne la repoussent. À l'échéance, nom et mot de passe sont redemandés. La session reste fermée plus tôt par la déconnexion, le changement ou la réinitialisation du mot de passe, la désactivation de l'utilisateur, la restauration d'une sauvegarde complète, la détection de rejeu — comme toute session.

Non cochée, **rien ne change** : la case est décochée à chaque affichage de l'écran, et le comportement d'aujourd'hui est prouvé par les tests existants, inchangés.

## Prémisses vérifiées au code (lecture seule, `origin/main` = v0.26.1)

| # | Prémisse | Preuve |
|---|---|---|
| P-1 | L'échéance d'inactivité vit dans **`refresh_tokens.expires_at`** (DATETIME(3)) et dans la revendication **`idle_exp`** du jeton d'accès ; les deux valent la même seconde. | `crates/kesh-api/src/routes/auth.rs:26-58` (`SessionDeadline`, `new_session_deadline`, `.trunc_subsecs(3)`) ; `crates/kesh-api/src/auth/jwt.rs` (`SessionClaims { claims, idle_exp: Option<i64> }`, `#[serde(default, skip_serializing_if)]`). |
| P-2 | Le **middleware** refuse strictement, sans la tolérance de 60 s, toute requête dont `idle_exp` est passée ; un jeton sans `idle_exp` vit jusqu'à son `exp`. Il ne lit pas la base. | `crates/kesh-api/src/middleware/auth.rs:152-161`. |
| P-3 | Le **renouvellement** (`POST /api/v1/auth/refresh`) ne prolonge rien : la ligne neuve **recopie** `expires_at` de l'ancienne, le jeton neuf porte le même `idle_exp`. Refus si `expires_at <= now`. | `auth.rs:498-504` (contrôle `<=`), `auth.rs:529-553` (recopie). |
| P-4 | Seul le **battement** (`POST /api/v1/auth/activity`) déplace l'échéance : `now − âge + N`, une écriture `UPDATE refresh_tokens SET expires_at = ?` sur la ligne du cookie ; il réémet le jeton d'accès au même `exp`, avec le nouvel `idle_exp`. | `auth.rs:757-892` (`activity`, `activity_with`) ; `crates/kesh-db/src/repositories/refresh_tokens.rs:265-300` (`set_idle_deadline`, sans garde de monotonie). |
| P-5 | **Rotation et rejeu** : un jeton présenté au renouvellement est révoqué (`rotation`) ; un jeton tourné représenté hors de la grâce de 30 s révoque **toutes** les sessions vivantes de l'utilisateur (`theft_detected`) et l'inscrit au journal d'audit (`auth.session_theft_detected`) si au moins une session vivante a été fermée. | `auth.rs:421` (`ROTATION_GRACE_SECS = 30`), `auth.rs:450-497`, `auth.rs:595-620` (`tracer_vol_de_jeton`). |
| P-6 | **Cookies** : `kesh_access_token` (`Path=/`, `Max-Age = KESH_JWT_EXPIRY_MINUTES`, défaut 15) et `kesh_refresh_token` (`Path=/api/v1/auth`, `Max-Age = KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS`, défaut 30, borne 1-365), tous deux `HttpOnly`, `SameSite=Strict`, `Secure` selon `KESH_COOKIE_SECURE`. Le `Max-Age` du cookie de renouvellement est **reposé à chaque renouvellement** : aujourd'hui, il n'impose aucune échéance absolue. | `auth.rs:66-120` (`build_auth_cookies`, `build_access_cookie`) ; `crates/kesh-api/src/config.rs:738-783` ; `crates/kesh-api/README.md:181` (« `refresh_token_max_lifetime` non enforced — la session peut vivre indéfiniment si le client refresh régulièrement ») ; `crates/kesh-api/tests/auth_cookies_e2e.rs:270-274`. |
| P-7 | La **durée d'inactivité** se règle dans l'interface (Administrateur seul, clés d'API refusées), table système `_kesh_installation_settings` (singleton, hors `.keshbackup`, défauts du code tant qu'aucune ligne n'existe), verrou optimiste `version`, audit `admin.session_settings_updated` avant/après. Elle a **remplacé une variable d'environnement** à la 0.17.3 (C-v0172s-31). | `crates/kesh-api/src/routes/session_settings.rs` ; `crates/kesh-db/src/repositories/installation_settings.rs:28-32` (`SESSION_IDLE_MIN = 1`, `MAX = 1440`, `DEFAULT = 60`), `:83-160` ; `crates/kesh-db/migrations/20261104000001_installation_settings.sql` (en-tête) ; manuel `docs/manual/fr/chapitres/administration/securite.tex:38-62` (`sec:duree-inactivite`). |
| P-8 | **Frontend** : le module `session-idle` ferme la session côté navigateur à `max(lastActivity) + N` (clés `localStorage` partagées par les onglets), envoie le battement au plus toutes les 15 s, affiche l'avertissement « Rester connecté » une minute avant (#895, fermée). Il démarre pour tout utilisateur connecté. | `frontend/src/lib/app/stores/session-idle.svelte.ts:1-60` (en-tête), `:339-368` (`tick`), `:455-475` (`start`) ; `frontend/src/routes/+layout.svelte:33-42` ; `frontend/src/lib/shared/components/SessionIdleWarning.svelte`. |
| P-9 | **Révocations** existantes : déconnexion (`logout`, la ligne du cookie) ; changement du mot de passe (`auth.rs:705-707`, toutes les lignes, puis session neuve à `now + N`, `auth.rs:685`, `:714-735`) ; réinitialisation par e-mail (`auth.rs:1311`) ; réinitialisation par l'Administrateur (`users.rs:493`) ; désactivation (`users.rs:366`, `:442`, `admin_disable`) ; recouvrement de démarrage (`bootstrap.rs:364`) ; restauration complète (`admin.rs:526-533`, toutes les lignes, dans la transaction) ; rejeu (P-5). La contrainte `chk_refresh_tokens_revoked_reason` n'admet que **cinq** motifs (`logout`, `rotation`, `password_change`, `admin_disable`, `theft_detected`). | `crates/kesh-db/migrations/20260406000001_refresh_tokens_revoked_reason.sql`. |
| P-10 | Le jeton d'accès est **sans état** : une révocation ne l'invalide pas ; il vit jusqu'à `min(exp, idle_exp)` — 15 minutes au plus par défaut. | P-2 ; `config.rs:738-760`. |
| P-11 | `refresh_tokens` est **dans l'inventaire de la sauvegarde** (`crates/kesh-db/src/backup.rs:131`) et dans `RESET_PRESERVED_TABLES` (`:273`). Une colonne absente d'une sauvegarde antérieure est tolérée si elle n'est pas obligatoire (`missing_required_columns`, `backup.rs:157-170`). La restauration révoque toutes les sessions (P-9). | — |
| P-12 | La page `/login` n'a **pas** ses messages i18n chargés (endpoint authentifié) : ses textes s'affichent en repli français, quelle que soit la langue. Elle lit `forgotPasswordEnabled` de `/health` (public), par `featureFlags`. | `frontend/src/routes/login/+page.svelte:20-24`, `:197` ; `frontend/src/routes/+layout.svelte:84-90` ; `crates/kesh-api/src/routes/health.rs:25-45` ; manuel `premiers-pas.tex:189`. |
| P-13 | Les sites d'audit sont tenus par une **liste fermée** (`crates/kesh-api/tests/audit_acteur_garde.rs:201-213`) : un site neuf s'y inscrit. Aucune connexion n'est auditée aujourd'hui. | `grep -rhoE '"auth\.[a-z_]+"' crates/kesh-api/src` : `password_changed`, `password_reset_completed`, `password_reset_requested`, `session_theft_detected`. |
| P-14 | Le **refus** sans clé d'API d'une route d'administration passe par `require_not_pat` du bloc `admin_routes`. | `session_settings.rs:1-4`. |

### Inventaire clos des sites qui lisent ou imposent l'échéance d'inactivité

Établi par `grep -rn "idle_exp\|session_idle_minutes\|expires_at\|new_session_deadline\|set_idle_deadline\|refresh_token_max_lifetime\|idleExpiresIn\|idleTimeoutMinutes\|sessionIdle"` sur `crates/*/src` et `frontend/src` (hors tests), filtré des `expires_at` étrangers (clés MCP, PayPal, jetons de réinitialisation). Chaque site **change** ou **ne change pas, parce que**.

| # | Site | Verdict |
|---|---|---|
| S1 | `auth.rs:42` `new_session_deadline` | **change** : une variante (ou un paramètre) calcule l'échéance absolue `now + D` pour une session « rester connecté ». |
| S2 | `auth.rs:235-350` `login` | **change** : lit `rememberDevice`, choisit l'échéance, écrit la marque, pose le cookie, audite. |
| S3 | `setup.rs:157`, `:289-326` (assistant du premier Administrateur) | **ne change pas** : l'assistant n'offre pas la case ; sa session est ordinaire. |
| S4 | `auth.rs:498-504` contrôle d'expiration du renouvellement | **ne change pas** : `expires_at` porte l'échéance (absolue ou d'inactivité) ; le contrôle `<=` vaut pour les deux. |
| S5 | `auth.rs:529-570` recopie au renouvellement | **change** : recopie aussi la marque ; le jeton neuf porte la revendication `remember` ; le cookie neuf garde le `Max-Age` restant (C5). L'échéance reste recopiée, jamais recalculée. |
| S6 | `auth.rs:685`, `:714-735` `change_password_with` | **ne change pas** (Q4, recommandation) : la session neuve du poste qui change son mot de passe est ordinaire, `now + N`. |
| S7 | `auth.rs:824-892` `activity_with` (battement) | **change** : session marquée ⇒ aucune écriture, réponse 200 avec le temps restant jusqu'à l'échéance absolue ; le jeton n'est pas réémis. |
| S8 | `refresh_tokens.rs:277` `set_idle_deadline` | **change** : garde SQL `AND remember_device = FALSE` (défense en profondeur de S7). |
| S9 | `refresh_tokens.rs:56-64` (trois `SELECT` à colonnes explicites), `:72` `create`, entité `refresh_token.rs` | **change** : colonne `remember_device` lue et écrite ; `Debug` manuels à compléter. |
| S10 | `refresh_tokens.rs:157-260` révocations, `:326-335` `revoke_all_in_tx`, `:347` `delete_clear_tokens_in_tx` | **ne change pas** : elles visent toutes les lignes, marquées comprises — c'est voulu. |
| S11 | `refresh_tokens.rs:364` `delete_expired_and_revoked` (purge du démarrage, `main.rs:310-325`) | **ne change pas** : une ligne marquée vivante a `expires_at` futur ; échue, elle est purgée comme les autres. |
| S12 | `middleware/auth.rs:152-161` contrôle strict d'`idle_exp` | **ne change pas** : pour une session marquée, `idle_exp` **porte l'échéance absolue** ; le refus strict à toute requête, même active, est déjà là. C'est l'invariant central (AC-3). |
| S13 | `jwt.rs` `SessionClaims` | **change** : revendication `remember: bool`, `#[serde(default)]`, non sérialisée si fausse (un jeton ancien se décode `false`). |
| S14 | `auth.rs:922-946` `me` (`idle_expires_in` depuis `current_user.idle_exp`) | **change** : expose `rememberDevice` (depuis la revendication) ; `idleExpiresIn` y vaut le temps restant jusqu'à l'échéance absolue. |
| S15 | `auth.rs:89-107` `build_auth_cookies` | **change** : `Max-Age` du cookie de renouvellement = temps restant jusqu'à l'échéance absolue pour une session marquée ; inchangé sinon. |
| S16 | `config.rs:762-783` `refresh_token_max_lifetime` | **ne change pas** (si Q1 = A) : il reste le `Max-Age` des sessions ordinaires. Si Q1 = B, il devient D (§ C2). |
| S17 | `session_settings.rs`, `installation_settings.rs` | **change** (si Q1 = A) : deux champs de plus, mêmes bornes vérifiées au dépôt et par contrainte. |
| S18 | `health.rs:25-60` | **change** : `rememberDeviceEnabled` (Q2) dans les deux branches (200 et 503 ; `false` si la base ne répond pas). |
| S19 | `helpers.rs:155` (`CurrentUser` de test, `idle_exp: None`) | **ne change pas** : test unitaire ; `CurrentUser` gagne au plus un champ `remember`, à y ajouter. |
| S20 | `frontend/.../session-idle.svelte.ts` (`start`, `tick`, `concile`, `stayActive`) | **change** : ne démarre pas pour une session marquée (ni fermeture à N, ni avertissement, ni battement). |
| S21 | `frontend/src/routes/+layout.svelte:33-42` | **change** : ne lance `sessionIdle.start` que si `authState.rememberDevice` est faux ; l'arrête s'il devient vrai. |
| S22 | `frontend/.../auth.svelte.ts` (`login`, `hydrate`, diffusion `BroadcastChannel`) | **change** : champ `rememberDevice`, diffusé aux autres onglets (sinon un onglet ordinaire resté ouvert fermerait la session marquée après N, § Sécurité, R-6). |
| S23 | `frontend/src/lib/shared/utils/api-client.ts:160-185` (relecture de `/me` après renouvellement) | **change** : propage `rememberDevice`. |
| S24 | `frontend/src/routes/login/+page.svelte:43-80` | **change** : la case, envoyée en `rememberDevice`. |
| S25 | `SessionIdleWarning.svelte` | **ne change pas** : sans module démarré, `warningRemainingMs` reste nul. |
| S26 | `AdminRestorePanel.svelte` (`sessionIdle.stop()`, fin de session après import) | **ne change pas** : la restauration révoque tout, marquées comprises (P-9) ; l'arrêt du module est sans effet s'il ne tournait pas. |
| S27 | `features/setup/setup.api.ts:20-58` | **ne change pas** (S3). |
| S28 | `features/settings/SessionIdleSection.svelte` | **change** (si Q1 = A) : l'interrupteur et la durée D. |

Angle mort déclaré : un client hors navigateur qui renouvelle par le corps de la requête (`auth.rs:202`, repli corps) ne peut pas demander une session marquée autrement qu'en envoyant `rememberDevice: true` au `login` ; c'est permis et borné par D, comme dans le navigateur.

## Conception

**C1 — Où vit la marque.** Une colonne **`refresh_tokens.remember_device BOOLEAN NOT NULL DEFAULT FALSE`**. Pour une ligne marquée, **`expires_at` porte l'échéance absolue** `connexion + D`, et non une échéance d'inactivité. Le renouvellement recopie déjà `expires_at` (P-3) ; il recopie désormais aussi la marque. Le battement n'écrit jamais une ligne marquée (S7, S8). Ainsi l'échéance absolue n'est déplacée **par aucun chemin** : c'est une propriété de la colonne, non d'un calcul. Le jeton d'accès porte `idle_exp = échéance absolue` et `remember = true` ; le middleware, inchangé, refuse strictement au-delà (S12).

*Variante écartée* : une colonne `absolute_expires_at` distincte d'`expires_at`. Elle obligerait chaque contrôle (renouvellement, middleware, purge) à prendre le minimum de deux échéances : plus de sites, plus de mutations possibles, aucun gain, puisqu'une session marquée n'a pas d'échéance d'inactivité.

**C2 — Où se règle D (Q1).**

- **A (recommandée)** : dans l'interface, section *Session* d'*Administration → Paramètres*, à côté de la durée d'inactivité — deux colonnes de `_kesh_installation_settings` : `remember_device_enabled BOOLEAN NOT NULL DEFAULT TRUE`, `remember_device_days INT NOT NULL DEFAULT 30`, contrainte `CHECK (remember_device_days BETWEEN 1 AND 90)`. Même verrou `version`, même audit `admin.session_settings_updated` (avant/après étendus), même rejeu sur interblocage. *Motif* : la durée d'inactivité a quitté les variables d'environnement à la 0.17.3 pour l'interface (C-v0172s-31) ; deux durées de session réglées à deux endroits différents seraient une incohérence, et le Project Lead règle son NAS sans redémarrer le conteneur. La table est système : une restauration ne touche pas le réglage.
- **B** : réemploi de `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS` (1-365, défaut 30) comme D, et une variable neuve pour l'interrupteur. Moins de code (pas de colonnes de réglage, pas d'écran), mais réglage au redémarrage seulement, sens de la variable changé (aujourd'hui `Max-Age` des sessions ordinaires), borne haute de 365 jours.

**Bornes et défaut recommandés** : de **1 à 90 jours**, **30 jours par défaut**. 30 jours est l'intervalle de réauthentification du niveau le plus bas du NIST SP 800-63B (AAL1) et l'exemple du Project Lead ; 90 jours borne l'exposition d'un cookie volé sur une installation jugée exposée à Internet. La borne se vérifie au dépôt, au handler et par contrainte.

**C3 — Migration** `crates/kesh-db/migrations/20261212000001_remember_device.sql` (postérieure à `20261205000001` de `main` et à `20261207000001_leases.sql` de l'Epic 80, dernière connue sur toutes les branches distantes au 2026-12-12) :

```sql
ALTER TABLE refresh_tokens
    ADD COLUMN remember_device BOOLEAN NOT NULL DEFAULT FALSE AFTER revoked_reason;
-- Si Q1 = A :
ALTER TABLE _kesh_installation_settings
    ADD COLUMN remember_device_enabled BOOLEAN NOT NULL DEFAULT TRUE AFTER session_idle_minutes,
    ADD COLUMN remember_device_days INT NOT NULL DEFAULT 30 AFTER remember_device_enabled,
    ADD CONSTRAINT chk_kesh_installation_settings_remember_days
        CHECK (remember_device_days BETWEEN 1 AND 90);
```

- **P1/P2/P3** : `ADD COLUMN` avec défaut n'est pas dans la liste de P3 ; un binaire 0.26.x lit `refresh_tokens` et `_kesh_installation_settings` par colonnes explicites et écrit sans la colonne (défaut `FALSE`). **Non breaking, aucun bump de `kesh_version_min_required`** (reste 0.17.6). Comme toute migration, elle empêche la 0.26.1 de démarrer ; retour par la sauvegarde d'avant la mise à jour, ou par `ALTER TABLE … DROP COLUMN` des trois colonnes, `DROP CONSTRAINT` et retrait de la ligne de `_sqlx_migrations` (à écrire en tête du SQL, comme `20261104000001`).
- **P5** : ligne au tableau de `docs/migrations-idempotence-audit.md` (`tracked-by-sqlx` : `ADD COLUMN` non rejouable sans `IF NOT EXISTS`) ; en-tête `## Table d'audit (N migrations)`, ligne `Total` et compteurs de partition **recomptés depuis le tableau** (101 sur `main` aujourd'hui ; 102 avec celle-ci ; 103 une fois l'Epic 80 fusionné — recompte à l'intégration).
- **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` (83 sites sur `main`) : inspecter chaque site, index résolu par version ou garde bruyante ; consigner le résultat au Dev Agent Record.
- **P7** : DDL seul (`ALTER TABLE … ADD COLUMN … DEFAULT` n'est pas une écriture de données) ; rien à trier, ce que `every_data_backfill_migration_is_triaged` doit confirmer.
- **P8** : sans objet (migration neuve).
- **Schéma de test** : régénérer `crates/kesh-db/test-schema/0001_schema_squash.sql` par `scripts/regen-test-schema.sh` (jamais à la main ; `test_schema_guard.rs`).
- **Sauvegarde** : une `.keshbackup` 0.26.x s'importe (colonne non obligatoire, P-11) — test à écrire ; la restauration révoque de toute façon toutes les sessions.

**C4 — Contrat de l'API** (ajouts seulement, § Versions de l'API : `c` pour le contrat ; la release est `b` par la migration) :

- `POST /api/v1/auth/login` : champ facultatif `rememberDevice: bool` (absent = `false`). Si la fonction est désactivée (Q2), **ignoré** : session ordinaire, réponse `rememberDevice: false` (pas de 400 : un écran ouvert avant la désactivation ne doit pas bloquer la connexion).
- Réponses de `login`, `refresh`, `me` : `rememberDevice: bool` ; `idleExpiresIn` y porte, pour une session marquée, les secondes jusqu'à l'échéance absolue.
- `GET/PUT /api/v1/admin/session-settings` (si Q1 = A) : `rememberDeviceEnabled`, `rememberDeviceDays`, `rememberDaysMin`, `rememberDaysMax` en réponse ; au `PUT`, les deux champs sont **facultatifs** (absents = inchangés), pour ne pas rompre un client existant ; hors bornes ⇒ 400 `VALIDATION_ERROR`, rien d'écrit.
- `GET /health` : `rememberDeviceEnabled` dans les deux branches (`false` si la base ne répond pas). Le manuel d'administration (« les cinq champs figurent dans les deux cas », `monitoring-et-logs.tex` R015) passe à six.
- `docs/api-external.md` : ces ajouts, et la phrase « une session marquée n'est pas prolongée par le battement ».

**C5 — Cookies d'une session marquée.** `kesh_refresh_token` : `Max-Age` = secondes restantes jusqu'à l'échéance absolue (au `login` comme à chaque renouvellement), si bien que le navigateur l'oublie à l'échéance même sans requête. `kesh_access_token` : inchangé. Attributs inchangés (`HttpOnly`, `SameSite=Strict`, `Path`, `Secure` selon la configuration).

**C6 — Frontend.**

- Écran de connexion : une case **« Rester connecté sur cet appareil »**, décochée à chaque affichage, jamais mémorisée, affichée seulement si `/health` dit `rememberDeviceEnabled: true` (nouveau drapeau dans `feature-flags.svelte.ts`, défaut `false`). Sous la case, une ligne : « Seulement sur un appareil que vous êtes seul à utiliser. La session prend fin après N jours. » — N ne peut venir que de `/health` ; à défaut, la phrase sans durée (Q2 décide si `/health` expose aussi la durée ; recommandation : non, la phrase reste sans nombre, la durée est au manuel). Repli français seulement (P-12), clés présentes dans les quatre catalogues.
- `authState.rememberDevice`, diffusé aux onglets ; `sessionIdle` ne démarre pas quand il est vrai.
- À l'échéance absolue, la requête suivante rend 401, le renouvellement échoue, l'utilisateur arrive sur `/login?reason=session_expired` (message existant). Aucun avertissement préalable (angle mort A-2).
- *Administration → Paramètres → Session* (si Q1 = A) : un interrupteur « Permettre de rester connecté sur un appareil » et un champ « Durée maximale (jours) », bornes affichées, même enregistrement (verrou `version`) que la durée d'inactivité.
- **Piège** : ne jamais passer à `setTimeout` un délai calculé depuis l'échéance absolue (30 jours > 2³¹ − 1 ms ≈ 24,8 jours : le navigateur déclenche aussitôt).

**C7 — Audit (Q3).** Recommandation : `auth.remember_device_login` à chaque connexion marquée (auteur = l'utilisateur, détails `{ "days": D }`, jamais l'adresse IP ni le jeton) ; `admin.session_settings_updated` porte déjà avant/après (si Q1 = A) ; si la désactivation révoque les sessions marquées (Q2), `auth.remember_device_revoked` avec le nombre de sessions fermées. **Pas d'entrée à l'échéance** : rien ne s'exécute à l'échéance (aucune requête n'est garantie), une entrée écrite « au passage » serait incomplète ; le manuel le dit. Libellés `audit-log-action-…` dans les quatre catalogues ; sites inscrits à `audit_acteur_garde.rs` ; manuel utilisateur, journal d'audit.

**C8 — Désactivation par l'Administrateur (Q2).** Recommandation : interrupteur **activé par défaut** (la case reste décochée à chaque connexion, c'est elle le garde-fou « jamais par défaut »). Le désactiver : (a) masque la case, (b) fait ignorer `rememberDevice` au `login`, (c) **révoque aussitôt toutes les sessions marquées vivantes** (motif `admin_disable`, l'un des cinq admis : pas de migration de la contrainte), dans la transaction de l'enregistrement. Baisser D ne touche pas les sessions déjà ouvertes (elles gardent leur échéance, au plus l'ancien D) : cas rare, écrit au manuel ; pour les couper, désactiver puis réactiver.

## Critères d'acceptation

1. **Case.** L'écran de connexion affiche « Rester connecté sur cet appareil », **décochée** à chaque affichage (y compris après une connexion marquée puis une déconnexion), si et seulement si `/health` rend `rememberDeviceEnabled: true`.
2. **Non cochée = inchangé.** Sans `rememberDevice` ou avec `false`, la ligne a `remember_device = FALSE`, l'échéance vaut `now + N`, le jeton n'a pas de revendication `remember`, les cookies sont ceux d'aujourd'hui (`Max-Age` du renouvellement = `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS`). **Preuve** : `session_idle_e2e.rs`, `session_settings_e2e.rs`, `auth_e2e.rs`, `auth_cookies_e2e.rs`, `auth_audit_e2e.rs`, `session-idle.svelte.test.ts`, `api-client.test.ts`, `session-idle-warning.spec.ts` et `auth.spec.ts` passent **sans modification de leurs assertions** (le diff de ces fichiers ne touche aucune assertion existante ; seuls des tests neufs s'ajoutent).
3. **Échéance absolue imposée par le serveur, à toute requête, même active.** Session marquée ouverte à t0 avec D : (a) toute requête authentifiée à `t ≥ t0 + D` rend 401, même si un battement ou une requête a eu lieu une seconde avant ; (b) `refresh` à `t ≥ t0 + D` rend 401 `token expired` ; (c) le contrôle est strict (pas de tolérance de 60 s), comme `idle_exp`. Test : jeton forgé avec `idle_exp` passé d'une seconde et `exp` futur ⇒ 401 ; ligne marquée dont `expires_at` est passé ⇒ refresh 401.
4. **Rien ne repousse l'échéance.** Après `login` marqué : (a) N battements ⇒ `expires_at` inchangé à la milliseconde, réponse 200 avec `idleExpiresIn` décroissant, pas de cookie d'accès réémis ; (b) N renouvellements ⇒ chaque ligne neuve a le même `expires_at` et `remember_device = TRUE`, chaque jeton neuf le même `idle_exp` et `remember = true`, chaque cookie de renouvellement un `Max-Age` égal aux secondes restantes (± 2 s) ; (c) `set_idle_deadline` appelé directement sur une ligne marquée rend `false` et n'écrit rien.
5. **Échappe à l'inactivité.** Session marquée, N = 1 minute : après 2 minutes sans activité, une requête réussit (serveur) ; le navigateur n'affiche ni avertissement ni fermeture (E2E).
6. **D appliqué et borné.** `login` marqué ⇒ `expires_at = now + D` (± 2 s) avec le D en vigueur ; `D ∉ [1, 90]` refusé au `PUT` (400, rien d'écrit, aucune entrée d'audit) et par la contrainte SQL (test qui écrit directement 0 et 91).
7. **Fermetures anticipées.** Une session marquée est fermée (refresh 401 ; requête 401 au plus tard à l'`exp` du jeton d'accès, P-10) par : la déconnexion ; le changement du mot de passe (sur un autre poste) ; la réinitialisation par e-mail ; la réinitialisation par l'Administrateur ; la désactivation de l'utilisateur ; la restauration complète ; la détection de rejeu. Un test par chemin, sur une ligne `remember_device = TRUE`.
8. **Rejeu.** Un jeton marqué tourné, représenté hors grâce, révoque toutes les sessions de l'utilisateur, marquées comprises, et écrit `auth.session_theft_detected` (comportement existant, prouvé sur une session marquée).
9. **Désactivation** (si Q2 retenue) : interrupteur coupé ⇒ case masquée, `rememberDevice: true` ignoré (session ordinaire, `rememberDevice: false` en réponse), sessions marquées vivantes révoquées (`admin_disable`) dans la transaction, nombre audité.
10. **Audit** (selon Q3) : `auth.remember_device_login` à chaque connexion marquée, jamais pour une connexion ordinaire ; libellés présents dans les quatre catalogues ; garde `audit_acteur_garde.rs` à jour.
11. **Réglage** (si Q1 = A) : écran *Session* : interrupteur et durée, valeurs et bornes lues de l'API, conflit de version ⇒ message existant, enregistrement audité avant/après ; refusé aux clés d'API et aux non-Administrateurs (tests existants étendus par des cas neufs).
12. **Changement du mot de passe sur le poste marqué** (selon Q4) : la session neuve est ordinaire (`now + N`, `remember_device = FALSE`) ; le navigateur relance `sessionIdle`.
13. **Onglets.** Connexion marquée dans un onglet ⇒ les autres onglets du même navigateur reçoivent `rememberDevice` et arrêtent `sessionIdle` (Vitest sur la diffusion).
14. **Compatibilité.** Un jeton d'accès émis par la 0.26.1 (sans `remember`) se décode `remember = false` ; une `.keshbackup` produite par la 0.26.1 s'importe sans erreur (lignes `remember_device = FALSE`, puis toutes révoquées).
15. **Manuels** : chaque règle visible de cette fiche figure au manuel (tâche T8), PDF régénéré et vérifié aplati.

## Tâches

- [ ] **T0 — Préalables.** Réponses de Guy à Q1-Q4 (Change Log). Relire `docs/agents-orchestration.md`, `docs/testing.md` § *Base de dev jetable*. Vérifier que personne n'a écrit de migration `20261212*` ni de marqueur `% R1270`-`R1284` depuis la fiche (`git fetch` puis les deux `git grep` de la Dev Note « Marqueurs »).
- [ ] **T1 — Migration et dépôt** (AC 4c, 6, 14) : C3 ; entité `RefreshToken`/`NewRefreshToken` (`remember_device`, `Debug` manuels) ; trois `SELECT` ; `create` ; garde de `set_idle_deadline` ; `installation_settings` (constantes `REMEMBER_DAYS_MIN = 1`, `MAX = 90`, `DEFAULT = 30`, `is_valid_…`, défauts du code tant qu'aucune ligne, `update_…` étendu ou fonction sœur, audit avant/après) ; régénération du schéma de test ; P5, P6, P7.
- [ ] **T2 — Jeton et middleware** (AC 3, 14) : `SessionClaims.remember` (`#[serde(default, skip_serializing_if = "std::ops::Not::not")]`) ; `encode_session` prend la marque ; `CurrentUser.remember` ; middleware **inchangé** dans sa logique (le test d'AC 3 le prouve).
- [ ] **T3 — Routes d'authentification** (AC 2-9, 12) : `LoginRequest.remember_device` (`#[serde(default)]`, `Debug` manuel à compléter) ; `login` (S2), `refresh` (S5), `activity_with` (S7), `me` (S14), `build_auth_cookies` (S15) ; `change_password_with` inchangé (S6, selon Q4) ; audit C7 (selon Q3).
- [ ] **T4 — Réglage et `/health`** (AC 1, 6, 9, 11) : `session_settings.rs` (C4), révocation à la désactivation (C8), `health.rs` (S18).
- [ ] **T5 — Frontend** (AC 1, 5, 12, 13) : `feature-flags.svelte.ts`, `+layout.svelte` (racine : lecture de `/health` ; démarrage conditionnel de `sessionIdle`), `login/+page.svelte`, `auth.svelte.ts`, `api-client.ts`, `SessionIdleSection.svelte` (selon Q1) ; clés i18n dans les quatre catalogues (`npm run lint-i18n-ownership`, `sitesTotal` de `i18n-keys.test.ts` recompté) ; Vitest.
- [ ] **T6 — Tests backend** : voir § Tests et mutations ; un binaire neuf `crates/kesh-api/tests/remember_device_e2e.rs` (squash `test-schema`) plus des cas neufs dans `session_settings_e2e.rs`, `auth_cookies_e2e.rs`, `admin_full_import_e2e.rs` (AC 14), `migrations_upgrade_path.rs` si la garde l'exige.
- [ ] **T7 — E2E Playwright** : `frontend/tests/e2e/remember-device.spec.ts` (neuf) : (1) case absente quand l'interrupteur est coupé, présente et décochée sinon ; (2) connexion cochée, N réglé à 1 minute par l'API d'administration, 75 s sans geste, puis une navigation réussit et aucun avertissement n'est apparu ; (3) connexion non cochée sous le même réglage : l'avertissement apparaît (témoin, reprend `session-idle-warning.spec.ts`) ; (4) écran *Session* : enregistrer une durée, la relire. Suite complète en local avant le push (CLAUDE.md § E2E) ; « vert » = échecs attendus seulement.
- [ ] **T8 — Manuel** (« toute règle visible s'écrit au manuel ») : voir § Tâche « manuel ».
- [ ] **T9 — Recette visuelle** : captures sur une base de démonstration, thème clair, dans `kesh-gate-logs/2067/` : écran de connexion case **décochée**, **cochée**, **absente** (fonction coupée) ; *Administration → Paramètres → Session* avec interrupteur et durée (activé, désactivé, erreur hors bornes) ; joint au Dev Agent Record et au prompt de revue.
- [ ] **T10 — Documentation d'intégrateur** : `docs/api-external.md` (C4) ; `crates/kesh-api/README.md:40` et `:181` (la limite « non enforced » devient : les sessions ordinaires restent bornées par l'inactivité ; les sessions marquées par D) ; `.env.example:133` et les deux `docker-compose*.yml` seulement si Q1 = B.
- [ ] **T11 — Notes de version** (section ci-dessous) ; gates complets (CLAUDE.md § Test Locally First, base remise à zéro, `mem-guard`, verrou).

## Tâche « manuel »

Marqueurs `% R` réservés à cette story : **R1270 à R1284**. Vérifié le 2026-12-12 sur les 189 références de `git for-each-ref refs/remotes` : le plus haut marqueur employé est **R1268** (`origin/fix/1847-nom-sauvegarde`, `sauvegarde-et-restauration.tex`) ; aucun `R1269` à `R1289` n'apparaît dans `docs/` ni `_bmad-output/` d'aucune branche distante. `securite.tex` ne porte encore aucun marqueur (chapitre non réécrit par l'Epic 77) ; `premiers-pas.tex` a sa série locale R001-R019 — on y emploie quand même le bloc réservé, pour ne recouvrir personne.

Règles visibles à écrire (une phrase chacune, langage clair de l'Epic 77, sans « depuis la version ») :

**Manuel utilisateur, `premiers-pas.tex` § `sec:se-connecter` et sa liste `\keshregles`** :
- R1270 — La case *Rester connecté sur cet appareil* garde la session ouverte sans limite d'inactivité, jusqu'à la durée maximale réglée par l'administrateur (30 jours par défaut). Ensuite, Kesh redemande nom et mot de passe.
- R1271 — La case est décochée à chaque connexion ; le choix vaut pour ce navigateur seulement, pas pour vos autres appareils.
- R1272 — Ne cochez jamais la case sur un ordinateur partagé ou public.
- R1273 — La session prend fin plus tôt si vous vous déconnectez, si votre mot de passe change, si l'administrateur désactive votre compte ou la fonction, ou après une restauration de sauvegarde. Pour fermer une session restée ouverte sur un appareil perdu, changez votre mot de passe : toutes vos sessions se ferment.
- R1274 — À l'échéance, aucun avertissement ne précède la fermeture : ce qui n'était pas enregistré est perdu.
- R1275 — Après un changement de mot de passe, la session de l'appareil où vous l'avez changé est une session ordinaire (selon Q4).
- R1276 — La case n'apparaît pas si l'administrateur a désactivé la fonction.

**Manuel d'administration, `securite.tex`, sous-section neuve après `sec:duree-inactivite`** (`\label{sec:rester-connecte}`) :
- R1277 — Où (section *Session*, Administrateur seul, refusé aux clés d'API), bornes (1 à 90 jours), défaut (30 jours, fonction activée), tracé au journal d'audit avant/après.
- R1278 — L'échéance est absolue : fixée à la connexion, ni l'activité ni le renouvellement ne la repoussent ; le serveur refuse toute requête au-delà, à la seconde.
- R1279 — Baisser la durée ne touche pas les sessions déjà ouvertes ; désactiver la fonction les ferme toutes aussitôt (et l'inscrit au journal).
- R1280 — Le cookie de renouvellement d'une session marquée vit jusqu'à l'échéance et pas au-delà ; `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS` ne règle que celui des sessions ordinaires (si Q1 = A).
- R1281 — Risque : un cookie volé ouvre la session jusqu'à l'échéance ; protections (HttpOnly, SameSite=Strict, Secure derrière HTTPS, rotation et détection de rejeu) ; conduite à tenir (changer le mot de passe de la personne, ou désactiver la fonction).
- R1282 — Le journal d'audit inscrit chaque connexion « rester connecté » ; il n'inscrit pas l'échéance.

**Manuel d'administration, `monitoring-et-logs.tex`** : R1283 — champ `rememberDeviceEnabled` de `/health` (tableau des champs, et la règle R015 « les cinq champs » passe à six, `false` quand la base ne répond pas).

**Manuel d'administration, `configuration.tex:271`** : R1284 — la ligne de `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS` précise « des sessions ordinaires » (si Q1 = A ; si Q1 = B, elle devient la durée maximale des sessions « rester connecté »).

**Manuel utilisateur, `tracabilite-journal-d-audit.tex`** : le libellé de la ou des actions neuves dans la liste des actions suivies.

Annexe « Ce qui a changé, version par version » des deux manuels : entrée v0.27.0. PDF régénérés (`make fr`) pour la vérification, **non commités** dans `story/…` (CLAUDE.md § Fusions et fichiers communs). Vérification aplatie : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | grep -c 'Rester connecté'`. Traductions DE, IT, EN : plus tard (CLAUDE.md, 4-ter).

Le chapitre `premiers-pas.tex` est touché par `origin/docs/77-3-premiers-pas-et-onboarding`, et `securite.tex` par neuf branches (Epics 70, 77-13, 80, 89, 96, releases) : le second arrivé résout, en gardant les deux intentions.

## Analyse de sécurité

Kesh se juge comme exposé à Internet (CLAUDE.md § Priorités des défauts).

| # | Menace | Traitement |
|---|---|---|
| R-1 | **Vol du cookie de renouvellement** (logiciel malveillant, copie du profil, sauvegarde du poste). Une session marquée donne au voleur jusqu'à D jours, contre N minutes d'inactivité aujourd'hui (en pratique, la fenêtre est déjà de 30 jours de `Max-Age` mais close par l'inactivité). | Borne D ≤ 90 jours, défaut 30 ; `HttpOnly` (hors de portée du JavaScript, donc d'une XSS) ; rotation à chaque renouvellement, et le premier des deux, légitime ou voleur, qui renouvelle après l'autre déclenche la révocation de toutes les sessions (P-5) ; changement du mot de passe = révocation de toutes ; désactivation de la fonction = révocation des sessions marquées. Empreinte seule en base (0.17.4, #890) : une fuite de la base ne donne pas de jeton utilisable. |
| R-2 | **Poste partagé.** | Case jamais cochée par défaut, jamais mémorisée ; phrase sous la case ; règle R1272 au manuel ; l'administrateur peut couper la fonction (C8). |
| R-3 | **Rejeu.** | Inchangé (P-5), prouvé sur une session marquée (AC 8). La grâce de 30 s s'applique pareillement. |
| R-4 | **CSRF.** | `SameSite=Strict` sur les deux cookies : un site tiers n'envoie aucun cookie de Kesh. Le `login` attend un corps JSON (`Content-Type: application/json`), ce qu'un formulaire tiers ne produit pas sans requête de contrôle préalable. Une « connexion forcée » marquée sur le compte de l'attaquant n'est pas plus grave qu'une connexion forcée ordinaire. Le battement et le renouvellement sont sous `/api/v1/auth/`, même protection. |
| R-5 | **`Secure`.** | Selon `KESH_COOKIE_SECURE` (défaut d'aujourd'hui inchangé). Derrière HTTP en clair, le cookie long circule en clair sur le réseau local : le manuel d'administration (R1281) recommande HTTPS pour activer la fonction ; aucune contrainte de code (installation locale du Project Lead en HTTP sur le réseau domestique). Si Guy le préfère : interrupteur refusé tant que `cookie_secure` est faux (question incluse dans Q2). |
| R-6 | **Onglet ordinaire resté ouvert** dans le même navigateur, qui ferme la session marquée par `sessionIdle` (déconnexion au serveur) après N minutes. | Diffusion de `rememberDevice` par `BroadcastChannel` (S22, AC 13) ; sans `BroadcastChannel`, l'onglet resté ouvert garde l'ancien état jusqu'à son prochain `/me` (angle mort A-4). |
| R-7 | **Révocation et jeton d'accès sans état.** | Inchangé : un jeton d'accès vit au plus `KESH_JWT_EXPIRY_MINUTES` après une révocation (P-10) ; il ne vit jamais au-delà de l'échéance absolue (`idle_exp` strict). |
| R-8 | **Abaissement de la sécurité par l'API** : un client qui envoie `rememberDevice: true` sans case. | Même borne D, même révocations ; permis par la fonction elle-même ; audité. Fonction coupée ⇒ ignoré. |
| R-9 | **Fuite d'information par `/health`.** | Un booléen de configuration, comme `forgotPasswordEnabled` ; aucune durée, aucun compte. |
| R-10 | **Journal** : ni jeton, ni empreinte, ni adresse IP dans l'audit ou les traces. | `Debug` manuels de `LoginRequest`, `RefreshToken`, `NewRefreshToken` complétés sans exposer de secret. |

Aucun P1 n'est ouvert par la fonction elle-même ; toute faille trouvée en revue sur ces chemins est P1 (atteignable par une requête).

## Tests et mutations prévus

Tests neufs (binaire `remember_device_e2e.rs` sauf mention) :

- T-1 `login_marque_pose_echeance_absolue_et_marque` (AC 6) ; T-2 `login_non_marque_identique_a_aujourd_hui` (AC 2, valeurs des champs et cookies) ; T-3 `battement_ne_deplace_jamais_echeance_marquee` (AC 4a) ; T-4 `renouvellement_recopie_echeance_et_marque` (AC 4b, trois tours) ; T-5 `set_idle_deadline_refuse_ligne_marquee` (dépôt, AC 4c) ; T-6 `requete_refusee_a_echeance_absolue_meme_active` (AC 3a/c, jeton forgé) ; T-7 `refresh_refuse_apres_echeance_absolue` (AC 3b) ; T-8 `session_marquee_survit_a_l_inactivite` (AC 5, N = 1, ligne et jeton vieillis artificiellement) ; T-9 à T-15 une fermeture par chemin (AC 7) ; T-16 `rejeu_sur_session_marquee` (AC 8) ; T-17 `desactivation_ignore_case_et_revoque_marquees` (AC 9) ; T-18 `audit_connexion_marquee_seulement` (AC 10) ; T-19 `bornes_d_refusees_handler_et_contrainte` (`session_settings_e2e.rs`, AC 6, 11) ; T-20 `cookie_max_age_egal_au_restant` (`auth_cookies_e2e.rs`, AC 4b, C5) ; T-21 `jeton_sans_remember_se_decode_faux` (`jwt.rs`, AC 14) ; T-22 `sauvegarde_0_26_s_importe` (`admin_full_import_e2e.rs`, AC 14) ; T-23 `health_expose_drapeau_dans_les_deux_branches` ; T-24 `changement_mot_de_passe_session_neuve_ordinaire` (AC 12).
- Vitest : `session-idle` ne démarre pas sous `rememberDevice` ; diffusion aux onglets ; case décochée à chaque montage ; case masquée sans drapeau ; `rememberDevice` envoyé ; `SessionIdleSection` (bornes, conflit).

Mutations (chacune doit faire rougir au moins un test nommé ; résultat au Dev Agent Record) :

| M | Mutation | Test tueur attendu |
|---|---|---|
| M1 | Retirer la garde `AND remember_device = FALSE` de `set_idle_deadline` **et** le court-circuit de `activity_with` | T-3, T-5 |
| M2 | Recalculer l'échéance au renouvellement (`now + D`) au lieu de la recopier | T-4 |
| M3 | Ne pas recopier la marque au renouvellement | T-4 (marque fausse au 2ᵉ tour), T-3 |
| M4 | Middleware : ajouter la tolérance de 60 s à `idle_exp` | T-6 |
| M5 | `login` : ignorer la désactivation de la fonction | T-17 |
| M6 | `login` : marquer la session même sans `rememberDevice` | T-2 |
| M7 | Cookie marqué : `Max-Age = refresh_token_max_lifetime` | T-20 |
| M8 | Contrainte SQL `BETWEEN 1 AND 365` / constante MAX à 365 | T-19 |
| M9 | Désactivation sans révocation des sessions marquées | T-17 |
| M10 | `#[serde(default)]` retiré de `remember` | T-21 |
| M11 | Frontend : `sessionIdle.start` sans condition | Vitest du layout, E2E (2) |
| M12 | Frontend : case initialisée à `true` | Vitest de la page, E2E (1) |
| M13 | Audit écrit aussi pour une connexion ordinaire | T-18 |

Après restauration d'une mutation par `cp`/`mv`, **toucher le fichier** (cargo garde sinon le binaire muté).

## Recette visuelle

Captures (§ T9), thème clair, données de démonstration : connexion case décochée ; cochée ; absente ; section *Session* activée, désactivée, erreur de borne. Jointes au Dev Agent Record et au prompt de la revue de code. Les captures de `website/img/vitrine/` et de la brochure ne montrent pas l'écran de connexion (à vérifier à la release, audit de documentation, point 1).

## Notes de version

> **Migration** : cette version ajoute une colonne aux sessions et deux réglages. Faites la sauvegarde complète d'avant la mise à jour (base, `.keshbackup`, dossier des documents) — manuel d'administration, *Mise à jour de Kesh*.
>
> **Ajouté** — Connexion : case « Rester connecté sur cet appareil ». Cochée, la session de cet appareil ne se ferme plus pour inactivité, mais prend fin dans tous les cas après une durée maximale (30 jours par défaut, de 1 à 90 jours), réglée par l'administrateur dans *Administration → Paramètres → Session*, où il peut aussi désactiver la fonction. La session se ferme plus tôt à la déconnexion, au changement de mot de passe, à la désactivation du compte ou de la fonction. Chaque connexion de ce genre s'inscrit au journal d'audit. (#2067)
>
> **API** (ajouts, sans rupture) : `rememberDevice` au `POST /auth/login` et dans les réponses de `login`, `refresh`, `me` ; `rememberDeviceEnabled` dans `/health` ; deux champs facultatifs de `/admin/session-settings`.

## Angles morts assumés

- **A-1** — Baisser D ne raccourcit pas les sessions déjà ouvertes (cas rare, écrit au manuel R1279 ; la désactivation les ferme).
- **A-2** — Pas d'avertissement avant l'échéance absolue : une saisie non enregistrée à cet instant est perdue (au plus une fois tous les D jours ; écrit R1274). Si cela gêne à l'usage, une issue.
- **A-3** — Aucune liste « mes appareils » ni « fermer mes autres sessions » : le changement de mot de passe en tient lieu (R1273). Candidat à une CR séparée.
- **A-4** — Navigateur sans `BroadcastChannel` : un onglet ordinaire resté ouvert peut fermer la session marquée après N minutes (R-6).
- **A-5** — L'échéance n'est pas auditée (C7).
- **A-6** — Connexion marquée puis connexion ordinaire dans le même navigateur : l'ancienne ligne marquée reste vivante en base jusqu'à son échéance, sans cookie pour s'en servir (comportement identique aujourd'hui pour toute ligne remplacée).
- **A-7** — Le libellé de la case et sa phrase restent en français dans toutes les langues (P-12, comme le reste de `/login`).

## Règle de splitting préventif

Modules dont le **code de production** change : `kesh-db`, `kesh-api`, `kesh-i18n` (libellés d'audit et de la case), `frontend/src/lib/features/settings` (si Q1 = A), et le socle du frontend hors `features/` (`app/stores`, `shared/utils`, `routes/login`, `routes/+layout.svelte`) compté comme un module. **Cinq modules** : la règle (« plus de cinq ») **ne s'impose pas**, mais le seuil est atteint ; avec Q1 = B, quatre.

Découpage **proposé, non tranché** (au Project Lead) si le calendrier ou la validation l'exigent :
- **2067a — socle** (story zéro) : migration, dépôt, jeton, routes, `/health`, réglage côté API, audit, tests backend, manuel d'administration, `api-external.md`. Invisible pour l'utilisateur, mais porte la migration dans la v0.27.0.
- **2067b — écrans** : case, `sessionIdle` conditionnel, section *Session*, i18n, Vitest, E2E, manuel utilisateur, recette visuelle. Sans migration : peut partir en `c` (v0.27.1) si elle manque la coupure.

Signal de recyclage à surveiller pendant la validation : un défaut né d'un correctif sur la frontière jeton/ligne/battement ⇒ proposer d'abord la variante simple (Q4 « session neuve ordinaire », pas de fusion d'échéances).

## Estimation jusqu'à la coupure du 2026-12-17 à midi

En heures continues par étape (règle d'estimation : mes dates passées étaient pessimistes) :

| Étape | Durée |
|---|---|
| Réponses de Guy (Q1-Q4) | bloquant pour T1 (Q1 fixe la migration) ; T2, T3, S7/S8 avancent sans |
| Validation de la fiche (2 à 4 passes, Sonnet ↔ Opus) | 4 à 8 h |
| Développement backend (T1-T4, T6) | 8 à 12 h |
| Frontend (T5, T7) | 5 à 8 h |
| Manuel, documentation, recette visuelle (T8-T10) | 3 à 4 h |
| Revue de code (2 à 3 passes) et remédiations | 6 à 10 h |
| Gates complets et E2E complet (serveur d'exécution, file comprise) | 3 à 6 h |
| **Total** | **29 à 48 h** de travail continu |

Du samedi 12.12 au jeudi 17.12 à midi, il y a environ quatre jours et demi. **Tenable si Q1 est répondue d'ici lundi 14.12 au matin** et que la validation converge en trois passes au plus ; serré sinon.

**Si elle ne tient pas** (constat au plus tard le mardi 16.12 au soir) : (a) avec le découpage, 2067a entre dans la v0.27.0 (migration comprise) et 2067b part en v0.27.1, sans migration ; (b) sans découpage, **la story entière sort vers la v0.28.0 et emporte sa migration** (CLAUDE.md § Cadence). Recommandation : décider du découpage dès les réponses de Guy, pour garder (a) ouvert.

## Questions au Project Lead (avec recommandation)

- **Q1 — Où se règle la durée maximale D ?** Recommandation : **dans l'interface** (section *Session*, à côté de la durée d'inactivité), **de 1 à 90 jours, 30 par défaut**. Motif : la durée d'inactivité a quitté l'environnement pour l'interface à la 0.17.3 ; deux durées de session ne doivent pas se régler à deux endroits ; pas de redémarrage du conteneur ; 90 jours borne le risque d'un cookie volé. L'autre voie (réemployer `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS`, 1 à 365) épargne l'écran et deux colonnes, mais change le sens d'une variable existante et autorise un an.
- **Q2 — L'administrateur peut-il désactiver la fonction ?** Recommandation : **oui**, interrupteur **activé par défaut** (la case, décochée à chaque connexion, reste le vrai « jamais par défaut ») ; le couper **ferme aussitôt toutes les sessions marquées** et s'inscrit au journal. Sous-question : faut-il refuser l'activation quand les cookies ne sont pas `Secure` (Kesh servi en HTTP) ? Recommandation : **non** (votre NAS est en HTTP sur le réseau domestique), mais le manuel recommande HTTPS.
- **Q3 — Que trace le journal d'audit ?** Recommandation : **chaque connexion « rester connecté »** et la **fermeture en masse** à la désactivation ; **pas l'échéance**, qui ne déclenche aucune requête et ne pourrait être tracée qu'au hasard d'une visite.
- **Q4 — Changement de mot de passe sur l'appareil marqué : la session neuve garde-t-elle la marque ?** Recommandation : **non**, elle redevient ordinaire (il suffit de recocher à la prochaine connexion) : c'est le code d'aujourd'hui, et la variante la plus simple.

## Dev Notes

### Ce qu'il faut préserver

- La **sémantique d'aujourd'hui de toute session non marquée**, au bit près : échéance `now + N`, battement `now − âge + N` sans garde de monotonie, recopie au renouvellement, grâce de rotation, détection de rejeu, ordre des refus du battement (403 clé, 400 corps, 401 cookie), cookies. Aucune assertion des tests existants ne change (AC 2).
- `idle_exp` reste **obligatoire** dans `encode_session` ; la revendication neuve est facultative au décodage.
- `.trunc_subsecs(3)` sur toute échéance écrite (`auth.rs:47-53`).
- N est lu **avant** la rotation dans `refresh` (#898, S-E5) ; lire D au même endroit si besoin (il n'en a pas besoin : la recopie suffit).
- Les révocations hors transaction restent hors transaction (`users.rs:362-366`) ; la révocation à la désactivation de la fonction, elle, se fait **dans** la transaction de l'enregistrement du réglage.

### Fichiers à toucher (UPDATE sauf mention)

`crates/kesh-db/migrations/20261212000001_remember_device.sql` (NEW) ; `crates/kesh-db/src/entities/refresh_token.rs` ; `crates/kesh-db/src/repositories/refresh_tokens.rs` ; `crates/kesh-db/src/repositories/installation_settings.rs` ; `crates/kesh-db/test-schema/0001_schema_squash.sql` (régénéré) ; `docs/migrations-idempotence-audit.md` ; `crates/kesh-api/src/auth/jwt.rs` ; `crates/kesh-api/src/middleware/auth.rs` (`CurrentUser` seulement) ; `crates/kesh-api/src/helpers.rs` (test) ; `crates/kesh-api/src/routes/auth.rs` ; `crates/kesh-api/src/routes/session_settings.rs` ; `crates/kesh-api/src/routes/health.rs` ; `crates/kesh-api/README.md` ; `crates/kesh-api/tests/remember_device_e2e.rs` (NEW), `session_settings_e2e.rs`, `auth_cookies_e2e.rs`, `admin_full_import_e2e.rs`, `audit_acteur_garde.rs` ; `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` ; `frontend/src/routes/login/+page.svelte` (+ test) ; `frontend/src/routes/+layout.svelte` ; `frontend/src/lib/app/stores/auth.svelte.ts` ; `frontend/src/lib/app/stores/session-idle.svelte.ts` (au plus un commentaire : le module ne change pas, c'est son démarrage qui change) ; `frontend/src/lib/shared/utils/api-client.ts` ; `frontend/src/lib/shared/utils/feature-flags.svelte.ts` ; `frontend/src/lib/features/settings/SessionIdleSection.svelte` ; `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`) ; `frontend/tests/e2e/remember-device.spec.ts` (NEW) ; manuels (§ Tâche « manuel ») ; `docs/api-external.md`.

### Recoupements et intégration

- **Migration** : `20261207000001_leases.sql` (Epic 80, v0.27.0) la précède ; aucune autre migration postérieure à `20261205000001` sur les 189 références distantes au 2026-12-12. La 102-5 (seuil réglable, migration prévue en v0.27.0, décision du 2026-12-11) n'a pas encore de fichier : l'ordre se contrôle à l'intégration ; si elle touche aussi `_kesh_installation_settings`, les deux `ALTER` doivent rester indépendants.
- **Fusion** : story hors epic portant une migration ⇒ sa PR attend l'accord du Project Lead (CLAUDE.md § Fusions) ; elle entre par la branche de release de la v0.27.0 ou par `main` selon sa décision.
- **Manuels** : `securite.tex` et `premiers-pas.tex` touchés par d'autres branches (§ Tâche « manuel »).

### Marqueurs (commandes de vérification, à rejouer à T0)

```sh
git fetch -q origin
for r in $(git for-each-ref --format='%(refname)' refs/remotes); do git grep -hoE '% R[0-9]+' $r -- docs/manual; done | grep -oE '[0-9]+' | sort -n | uniq | tail -1   # 1268 le 2026-12-12
for r in $(git for-each-ref --format='%(refname)' refs/remotes); do git grep -hoE 'R12(69|[7-9][0-9])' $r -- docs _bmad-output; done | sort -u               # vide le 2026-12-12
```

### Gates

CLAUDE.md § Test Locally First : base remise à zéro avant tout gate complet ; exception `kesh-db` (migration et repository touchés ⇒ gate complet même en boucle de revue) ; `mem-guard` et verrou ; E2E complet au dernier commit de code. P8 : un démarrage sur base persistante (E2E ou `cargo run`) avant le push.

### Références

- `crates/kesh-api/src/routes/auth.rs` (lignes citées ci-dessus) ; `crates/kesh-api/src/middleware/auth.rs:152-161` ; `crates/kesh-api/src/auth/jwt.rs` ; `crates/kesh-db/src/repositories/refresh_tokens.rs` ; `crates/kesh-db/src/repositories/installation_settings.rs` ; `crates/kesh-api/src/config.rs:738-783` ; `frontend/src/lib/app/stores/session-idle.svelte.ts` ; `docs/manual/fr/chapitres/administration/securite.tex:38-62` ; `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex:6-45` ; NIST SP 800-63B, § 4.1.3 (AAL1 : réauthentification au moins tous les 30 jours).

## Dev Agent Record

### Agent Model Used

(à remplir)

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-12 — Fiche rédigée (Opus 5.5, `bmad-create-story`) sur la décision du Project Lead du 2026-12-12 (#2067). Prémisses P-1 à P-14 et inventaire S1-S28 établis au code de `origin/main` (v0.26.1, `550077842`). Conception : marque `refresh_tokens.remember_device`, `expires_at` porteur de l'échéance absolue, battement sans effet sur une ligne marquée, middleware inchangé. Migration `20261212000001_remember_device.sql`, non breaking. Cinq modules : splitting non imposé, découpage 2067a/2067b proposé au Project Lead. Marqueurs R1270-R1284 réservés. Q1 à Q4 posées. Validation P1 à lancer (première passe complète, jamais Haiku).
- 2026-12-12 — Validation P1 (Opus 5.5) : 0 CRITICAL, 1 HIGH, 11 MEDIUM, 9 LOW. Décisions de Guy du 2026-12-12 : Q1 (réglage à l'interface, administrateur seul, 1 à 30 jours, 30 par défaut), Q2 (fonction coupable, marche en HTTP, mise en garde au manuel), Q3 (audit des connexions marquées et de la coupure), Q4 (session ordinaire ; chemins réels : mot de passe oublié, réinitialisation par l'administrateur), bouton « Rester connecté » renommé « Continuer ma session », **découpage en 2067a et 2067b**. Cette fiche passe à `superseded`.
