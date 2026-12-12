# Story 2067a : « Rester connecté sur cet appareil », le serveur

Status: drafted

<!-- Fiche issue du découpage de la story 2067 (décision de Guy du 2026-12-12). Rédigée par remédiation de la validation P1 de la 2067 (0/1/11/9), Opus 5.5. Statut « drafted » jusqu'à la clôture de la boucle de validation (CLAUDE.md § Review Iteration Rule). Fiche sœur : `2067b-rester-connecte-case.md`. -->

- **Issue** : #2067 (CR, `enhancement`), milestone **v0.27.0** (coupure le 2026-12-17 à midi, release le 2026-12-18).
- **Décision du Project Lead du 2026-12-12** : une session « rester connecté sur cet appareil » échappe à la durée d'inactivité mais **expire dans tous les cas au bout d'une durée absolue configurable** — jamais de session sans fin ; une session ordinaire ne change pas. La fiche d'origine `2067-rester-connecte.md` est **superseded** : elle se découpe en cette fiche (le serveur) et `2067b-rester-connecte-case.md` (la case à l'écran de connexion).
- **Hors epic** (story isolée), branche `story/2067-rester-connecte` (tête de départ `ab5d8ee07`, base `origin/main` = v0.26.1, `550077842`).
- **Migration** : oui (§ Conception, C3). Release `b` ; la v0.27.0 en porte déjà une (`20261207000001_leases.sql`, Epic 80, pas encore dans `main`).
- **Dépendance** : aucune. **Cette fiche part seule** ; 2067b dépend d'elle.

## Story

En tant qu'**administrateur de Kesh**,
je veux **régler la durée maximale d'une session « rester connecté », ou couper la fonction**,
afin que **l'utilisateur qui la demande à la connexion garde sa session malgré l'inactivité, mais que la session finisse tout de même à une échéance fixe que je contrôle**.

## Ce que livre cette fiche, et ce qu'elle ne livre pas

- Livre : la migration, la marque en base, le jeton, les routes `login`, `refresh`, `activity`, `me`, les cookies, l'audit, le champ `rememberDeviceEnabled` de `/health`, le **réglage de l'administrateur à l'écran** (*Administration → Paramètres → Session* : interrupteur et durée), le renommage du bouton de l'avertissement d'inactivité (« Rester connecté » devient « **Continuer ma session** », quatre locales), le manuel d'administration (mise en garde HTTP comprise) et la fiche technique.
- **Ne livre pas** la case de l'écran de connexion (2067b). **Tant que 2067b n'est pas livrée, la fonction n'est visible de personne dans l'interface** : un utilisateur du navigateur ne peut pas demander une session marquée. Seul un client de l'API qui envoie `rememberDevice: true` à `POST /api/v1/auth/login` l'obtient (R-8). Le réglage de l'administrateur existe pourtant à l'écran, pour qu'aucun réglage décrit au manuel ne manque à l'écran. Le manuel d'administration livré par cette fiche ne décrit donc la case que par renvoi (« l'écran de connexion offre la case lorsque la version l'embarque ») : voir R1270, et T8.
- Cohérente seule : la fonction est **activée par défaut**, mais la case n'existant pas, rien ne change pour un utilisateur du navigateur ; l'interrupteur et la durée sont réglables, et leur effet sur les clients de l'API est vérifié.

## Décisions du Project Lead (Guy, 2026-12-12) — elles ne se rouvrent pas

- **Q1** — La durée maximale se règle **dans l'interface, par l'administrateur seulement** ; bornes **1 à 30 jours, 30 par défaut** (alignement sur la réauthentification à 30 jours). Pas de variable d'environnement.
- **Q2** — L'administrateur peut **couper la fonction** (activée par défaut). La couper **ferme aussitôt les sessions marquées** et l'inscrit au journal. **La fonction marche aussi en HTTP** : « HTTPS n'est pas l'affaire de Kesh, mais du proxy ». Aucune contrainte de code sur `cookie_secure` ; une **mise en garde** au manuel d'administration (une session longue sur une connexion non chiffrée expose son cookie à qui écoute le réseau ; servir Kesh derrière un proxy HTTPS ; renvoi à `sec:servir-https`).
- **Q3** — Le journal d'audit inscrit **chaque connexion marquée** et **la coupure de la fonction** ; pas l'échéance.
- **Q4** — Après tout changement ou réinitialisation de mot de passe, la session redevient **ordinaire**. L'interface n'a pas d'écran de changement de mot de passe (`securite.tex:74`) : les chemins réels sont **le mot de passe oublié** (si l'envoi de courriels est configuré, `forgotPasswordEnabled`) et **la réinitialisation par l'administrateur** (`users.rs`, `reset_password`, route `PUT /api/v1/users/{id}/reset-password`). La route `PUT /api/v1/auth/password` existe : elle exige une session (clé d'API refusée, `change_password`, `auth.rs:625-640`), le mot de passe courant et un nouveau ; elle révoque toutes les sessions de l'utilisateur et rend une session neuve, **ordinaire**. Seul un client de l'API l'appelle aujourd'hui.
- **Libellés** — La case de l'écran de connexion garde « Rester connecté sur cet appareil » (2067b). Le bouton de l'avertissement d'inactivité (#895), aujourd'hui « Rester connecté », est **renommé « Continuer ma session »** (§ C9).

## Prémisses vérifiées au code (lecture seule, `origin/main` = v0.26.1)

| # | Prémisse | Preuve |
|---|---|---|
| P-1 | L'échéance d'inactivité vit dans **`refresh_tokens.expires_at`** (DATETIME(3)) et dans la revendication **`idle_exp`** du jeton d'accès ; les deux valent la même seconde. | `crates/kesh-api/src/routes/auth.rs:26-58` (`SessionDeadline`, `new_session_deadline`, `.trunc_subsecs(3)`) ; `crates/kesh-api/src/auth/jwt.rs` (`SessionClaims { claims, idle_exp: Option<i64> }`, `#[serde(default, skip_serializing_if)]`). |
| P-2 | Le **middleware** refuse strictement, sans la tolérance de 60 s, toute requête dont `idle_exp` est passée ; un jeton sans `idle_exp` vit jusqu'à son `exp`. Il ne lit pas la base. | `crates/kesh-api/src/middleware/auth.rs:152-161`. |
| P-3 | Le **renouvellement** (`POST /api/v1/auth/refresh`) ne prolonge rien : la ligne neuve **recopie** `expires_at` de l'ancienne, le jeton neuf porte le même `idle_exp`. Refus si `expires_at <= now`. | `auth.rs:498-504` (contrôle `<=`), `auth.rs:529-553` (recopie). |
| P-4 | Seul le **battement** (`POST /api/v1/auth/activity`) déplace l'échéance : `now − âge + N`, une écriture `UPDATE refresh_tokens SET expires_at = ?` sur la ligne du cookie ; si l'écriture ne touche aucune ligne (ligne révoquée ou échue), **401** (`auth.rs:848-859`) ; il réémet le jeton d'accès au même `exp`, avec le nouvel `idle_exp`. | `auth.rs:757-892` (`activity`, `activity_with`) ; `crates/kesh-db/src/repositories/refresh_tokens.rs:265-300` (`set_idle_deadline`, sans garde de monotonie). |
| P-5 | **Rotation et rejeu** : un jeton présenté au renouvellement est révoqué (`rotation`) ; un jeton tourné représenté hors de la grâce de 30 s révoque **toutes** les sessions vivantes de l'utilisateur (`theft_detected`) et l'inscrit au journal d'audit (`auth.session_theft_detected`, **au mieux**, `tracer_vol_de_jeton`) si au moins une session vivante a été fermée. | `auth.rs:421` (`ROTATION_GRACE_SECS = 30`), `auth.rs:450-497`, `auth.rs:595-620`. |
| P-6 | **Cookies** : `kesh_access_token` (`Path=/`, `Max-Age = KESH_JWT_EXPIRY_MINUTES`, défaut 15) et `kesh_refresh_token` (`Path=/api/v1/auth`, `Max-Age = KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS`, défaut 30, borne 1-365), tous deux `HttpOnly`, `SameSite=Strict`, `Secure` selon `KESH_COOKIE_SECURE` (défaut `true`). Le `Max-Age` du cookie de renouvellement est **reposé à chaque renouvellement** : aujourd'hui, il n'impose aucune échéance absolue. | `auth.rs:66-120` (`build_auth_cookies`, `build_access_cookie`) ; `crates/kesh-api/src/config.rs:738-783`, `:327`, `:547` ; `crates/kesh-api/README.md:181` ; `crates/kesh-api/tests/auth_cookies_e2e.rs:270-274`. |
| P-7 | La **durée d'inactivité** se règle dans l'interface (Administrateur seul, clés d'API refusées), table système `_kesh_installation_settings` (singleton, hors `.keshbackup`, défauts du code tant qu'aucune ligne n'existe), verrou optimiste `version`, audit `admin.session_settings_updated` avant/après. Elle a remplacé une variable d'environnement à la 0.17.3. | `crates/kesh-api/src/routes/session_settings.rs` ; `crates/kesh-db/src/repositories/installation_settings.rs:28-32` (`SESSION_IDLE_MIN = 1`, `MAX = 1440`, `DEFAULT = 60`), `:62` (`get`), `:83` (`update_session_idle_minutes`) ; `crates/kesh-db/migrations/20261104000001_installation_settings.sql` (en-tête) ; manuel `securite.tex:38-62` (`sec:duree-inactivite`). |
| P-8 | **Révocations** existantes : déconnexion (`logout`, la ligne du cookie) ; changement du mot de passe (`auth.rs:705-707`, toutes les lignes, puis session neuve à `now + N`) ; réinitialisation par courriel (`auth.rs:1311`) ; réinitialisation par l'administrateur (`users.rs:493`) ; désactivation (`users.rs:366`, `:442`, `admin_disable`) ; recouvrement de démarrage (`bootstrap.rs:364`) ; restauration complète (`admin.rs:526-533`) ; rejeu (P-5). La contrainte `chk_refresh_tokens_revoked_reason` n'admet que **cinq** motifs (`logout`, `rotation`, `password_change`, `admin_disable`, `theft_detected`). | `crates/kesh-db/migrations/20260406000001_refresh_tokens_revoked_reason.sql`. |
| P-9 | Le jeton d'accès est **sans état** : une révocation ne l'invalide pas ; il vit jusqu'à `min(exp, idle_exp)` — 15 minutes au plus par défaut. | P-2 ; `config.rs:738-760`. |
| P-10 | `refresh_tokens` est **dans l'inventaire de la sauvegarde** (`crates/kesh-db/src/backup.rs:131`) et dans `RESET_PRESERVED_TABLES` (`:273`). Une colonne absente d'une sauvegarde antérieure est tolérée si elle n'est pas obligatoire (`missing_required_columns`, `backup.rs:157-170`). La restauration révoque toutes les sessions. | — |
| P-11 | Les sites d'audit sont tenus par une **liste fermée** (`crates/kesh-api/tests/audit_acteur_garde.rs:201-213`) : un site neuf s'y inscrit. Aucune connexion n'est auditée aujourd'hui. | `grep -rhoE '"auth\.[a-z_]+"' crates/kesh-api/src` : `password_changed`, `password_reset_completed`, `password_reset_requested`, `session_theft_detected`. |
| P-12 | Le **motif d'écriture d'audit** hors d'une transaction métier est « au mieux » : `tracer_vol_de_jeton` (ouvre sa transaction, un échec se journalise par `tracing::warn!` sans changer la réponse) et la demande de mot de passe oublié (`auth.rs:1115-1144`, « Best-effort »). L'audit du changement de mot de passe, lui, est **dans** la transaction de l'acte (`auth.rs:687-696`). | `auth.rs:595-620`, `:1115-1144`, `:687-696`. |
| P-13 | **Le jeton de renouvellement est aussi dans le corps JSON** de `login` et de `refresh` : `LoginResponse.refresh_token` (`auth.rs:187`), `RefreshResponse.refresh_token` (`auth.rs:409`), conservé « pour rétro-compat » (`api-client.ts:135`, « D1 Option A acté »). Le cookie `HttpOnly` n'est donc **pas** la seule copie lisible par le JavaScript de la page. | `auth.rs:173-190`, `:405-410` ; `frontend/src/lib/shared/utils/api-client.ts:135`. |
| P-14 | Le **refus** sans clé d'API d'une route d'administration passe par `require_not_pat` du bloc `admin_routes`. | `session_settings.rs:1-4`. |
| P-15 | `refresh_tokens::create` prend le `&MySqlPool` : il n'existe pas de variante en transaction. | `crates/kesh-db/src/repositories/refresh_tokens.rs:72`. |

### Inventaire clos des sites qui lisent ou imposent l'échéance d'inactivité

Établi par `grep -rn "idle_exp\|session_idle_minutes\|expires_at\|new_session_deadline\|set_idle_deadline\|refresh_token_max_lifetime\|idleExpiresIn\|idleTimeoutMinutes\|sessionIdle\|refresh_tokens::create\|build_auth_cookies(\|CurrentUser {"` sur `crates/*/src` et `frontend/src` (hors tests), filtré des `expires_at` étrangers (clés MCP, PayPal, jetons de réinitialisation). Chaque site **change** ou **ne change pas, parce que**. Les sites du frontend qui concernent la case (S20 à S24, S26) sont dans 2067b.

| # | Site | Verdict |
|---|---|---|
| S1 | `auth.rs:42` `new_session_deadline` | **change** : une variante (ou un paramètre) calcule l'échéance absolue `now + D` pour une session « rester connecté ». |
| S2 | `auth.rs:235-350` `login` | **change** : lit `rememberDevice`, choisit l'échéance, écrit la marque, pose le cookie, audite (C7). |
| S3 | `setup.rs:157`, `:289-326` (assistant du premier Administrateur) | **change, sans effet de comportement** : la session reste ordinaire (pas de `rememberDevice` à l'assistant), mais `LoginResponse` et `build_auth_cookies` changent de forme : `rememberDevice: false` en réponse, appel recompilé. |
| S4 | `auth.rs:498-504` contrôle d'expiration du renouvellement | **ne change pas** : `expires_at` porte l'échéance (absolue ou d'inactivité) ; le contrôle `<=` vaut pour les deux. |
| S5 | `auth.rs:529-570` recopie au renouvellement | **change** : recopie aussi la marque ; le jeton neuf porte la revendication `remember` ; le cookie neuf garde le `Max-Age` restant (C5). L'échéance reste recopiée, jamais recalculée. |
| S6 | `auth.rs:685`, `:714-735` `change_password_with` | **ne change pas** (Q4) : la session neuve est ordinaire, `now + N`. |
| S7 | `auth.rs:824-892` `activity_with` (battement) | **change** : la décision « session marquée » se lit **sur la ligne** du cookie (`find_active_by_token`, non sur la revendication du jeton) ; ligne marquée **vivante** ⇒ aucune écriture, 200 avec le temps restant jusqu'à l'échéance absolue, jeton non réémis ; ligne marquée **révoquée ou échue** ⇒ **401, comme aujourd'hui** (`auth.rs:857-859`). |
| S8 | `refresh_tokens.rs:277` `set_idle_deadline` | **change** : garde SQL `AND remember_device = FALSE` (défense en profondeur de S7). |
| S9 | `refresh_tokens.rs:56-64` (trois `SELECT` à colonnes explicites), `:72` `create`, entité `refresh_token.rs` | **change** : colonne `remember_device` lue et écrite ; `Debug` manuels à compléter. |
| S10 | `refresh_tokens.rs:157-260` révocations, `:326-335` `revoke_all_in_tx`, `:347` `delete_clear_tokens_in_tx` | **ne change pas** : elles visent toutes les lignes, marquées comprises — c'est voulu. Une fonction sœur `revoke_remembered_in_tx` se **crée** pour la coupure (C8). |
| S11 | `refresh_tokens.rs:364` `delete_expired_and_revoked` (purge du démarrage, `main.rs:310-325`) | **ne change pas** : une ligne marquée vivante a `expires_at` futur ; échue, elle est purgée comme les autres. |
| S12 | `middleware/auth.rs:152-161` contrôle strict d'`idle_exp` | **ne change pas** : pour une session marquée, `idle_exp` **porte l'échéance absolue** ; le refus strict à toute requête, même active, est déjà là. C'est l'invariant central (AC 3). |
| S13 | `jwt.rs` `SessionClaims` | **change** : revendication `remember: bool`, `#[serde(default)]`, non sérialisée si fausse (un jeton ancien se décode `false`). |
| S14 | `auth.rs:922-946` `me` (`idle_expires_in` depuis `current_user.idle_exp`) | **change** : expose `rememberDevice` (depuis la revendication) ; `idleExpiresIn` y vaut le temps restant jusqu'à l'échéance absolue. |
| S15 | `auth.rs:89-107` `build_auth_cookies` | **change** : `Max-Age` du cookie de renouvellement = temps restant jusqu'à l'échéance absolue pour une session marquée ; inchangé sinon. |
| S16 | `config.rs:762-783` `refresh_token_max_lifetime` | **ne change pas** : il reste le `Max-Age` des sessions ordinaires. |
| S17 | `session_settings.rs`, `installation_settings.rs` | **change** : deux champs de plus, mêmes bornes vérifiées au dépôt, au handler et par contrainte. |
| S18 | `health.rs:25-60` | **change** : `rememberDeviceEnabled` dans les deux branches (200 et 503 ; `false` si la base ne répond pas). |
| S19 | `helpers.rs:155` (`CurrentUser` de test, `idle_exp: None`) et `crates/kesh-api/src/auth/api_key.rs` (`validate_pat` construit un `CurrentUser`) | **change** : `CurrentUser` gagne `remember` ; le compilateur signale chaque site de construction ; une clé d'API porte `remember: false`. |
| S25 | `SessionIdleWarning.svelte` | **change** (renommage seulement, C9) : le libellé et son repli. La logique ne change pas. |
| S28 | `features/settings/SessionIdleSection.svelte` | **change** : l'interrupteur et la durée D. |

Angle mort déclaré : un client hors navigateur qui renouvelle par le corps de la requête (`auth.rs:202`, repli corps) ne peut pas demander une session marquée autrement qu'en envoyant `rememberDevice: true` au `login` ; c'est permis et borné par D, comme dans le navigateur.

## Conception

**C1 — Où vit la marque.** Une colonne **`refresh_tokens.remember_device BOOLEAN NOT NULL DEFAULT FALSE`**. Pour une ligne marquée, **`expires_at` porte l'échéance absolue** `connexion + D`, et non une échéance d'inactivité. Le renouvellement recopie déjà `expires_at` (P-3) ; il recopie désormais aussi la marque. Le battement n'écrit jamais une ligne marquée (S7, S8). Ainsi l'échéance absolue n'est déplacée **par aucun chemin** : c'est une propriété de la colonne, non d'un calcul. Le jeton d'accès porte `idle_exp = échéance absolue` et `remember = true` ; le middleware, inchangé, refuse strictement au-delà (S12).

*Variante écartée* : une colonne `absolute_expires_at` distincte d'`expires_at`. Elle obligerait chaque contrôle (renouvellement, middleware, purge) à prendre le minimum de deux échéances : plus de sites, plus de mutations possibles, aucun gain, puisqu'une session marquée n'a pas d'échéance d'inactivité.

**C2 — Où se règle D (Q1, décidée).** Dans l'interface, section *Session* d'*Administration → Paramètres*, à côté de la durée d'inactivité : deux colonnes de `_kesh_installation_settings` — `remember_device_enabled BOOLEAN NOT NULL DEFAULT TRUE`, `remember_device_days INT NOT NULL DEFAULT 30`, contrainte `CHECK (remember_device_days BETWEEN 1 AND 30)`. Même verrou `version`, même audit `admin.session_settings_updated` (avant/après étendus), même rejeu sur interblocage. La table est système : une restauration ne touche pas le réglage. Constantes du dépôt : `REMEMBER_DAYS_MIN = 1`, `REMEMBER_DAYS_MAX = 30`, `REMEMBER_DAYS_DEFAULT = 30`.

**C3 — Migration** `crates/kesh-db/migrations/20261212000001_remember_device.sql` (la plus récente des 191 références distantes est `20261207000001_leases.sql`, Epic 80, relevé du 2026-12-12 après `git fetch`) :

```sql
ALTER TABLE refresh_tokens
    ADD COLUMN remember_device BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE _kesh_installation_settings
    ADD COLUMN remember_device_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    ADD COLUMN remember_device_days INT NOT NULL DEFAULT 30,
    ADD CONSTRAINT chk_kesh_installation_settings_remember_days
        CHECK (remember_device_days BETWEEN 1 AND 30);
```

Aucune clause `AFTER` : une position relative à une colonne d'une autre migration rendrait l'équivalence de schéma (ci-dessous) dépendante de l'ordre d'application.

- **P1/P2/P3** : `ADD COLUMN` avec défaut n'est pas dans la liste de P3 ; un binaire 0.26.x lit `refresh_tokens` et `_kesh_installation_settings` par colonnes explicites et écrit sans les colonnes (défauts). **Non breaking, aucun bump de `kesh_version_min_required`** (reste 0.17.6). Comme toute migration, elle empêche la 0.26.1 de démarrer ; retour par la sauvegarde d'avant la mise à jour, ou par le SQL qui défait (à écrire en tête du fichier, comme `20261104000001`) : `ALTER TABLE _kesh_installation_settings DROP CONSTRAINT chk_kesh_installation_settings_remember_days, DROP COLUMN remember_device_days, DROP COLUMN remember_device_enabled; ALTER TABLE refresh_tokens DROP COLUMN remember_device;` puis retrait de la ligne de `_sqlx_migrations`.
- **P5** : ligne au tableau de `docs/migrations-idempotence-audit.md` (`tracked-by-sqlx` : `ADD COLUMN` non rejouable sans `IF NOT EXISTS`) ; en-tête `## Table d'audit (N migrations)`, ligne `Total` et compteurs de partition **recomptés depuis le tableau** (101 sur `main` aujourd'hui ; 102 avec celle-ci ; 103 une fois l'Epic 80 fusionné — recompte à l'intégration).
- **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` (83 sites sur `main`) : inspecter chaque site, index résolu par version ou garde bruyante ; consigner le résultat au Dev Agent Record.
- **P7** : DDL seul ; rien à trier, ce que `every_data_backfill_migration_is_triaged` doit confirmer.
- **P8** : sans objet (migration neuve).
- **Ordre face à l'Epic 80** : si cette fiche entre dans `main` avant `20261207000001_leases.sql`, les bases de développement appliquent `20261207000001` après `20261212000001` (sqlx accepte une migration plus ancienne arrivée après de plus récentes ; les migrations ne se redatent pas). **Contrôle à l'intégration** : équivalence du schéma — une base montée dans l'ordre de `main`, une base montée dans l'ordre réel des releases, diff de `mariadb-dump --no-data` **vide** (CLAUDE.md § Numérotation). La 102-5 (seuil réglable, migration prévue en v0.27.0, décision du 2026-12-11) touche aussi `_kesh_installation_settings` : ses `ALTER` et celui-ci doivent rester **indépendants** (colonnes nommées, sans `AFTER`) ; si le diff ne montre qu'un ordre de colonnes, comparer les colonnes par `information_schema` et le consigner.
- **Schéma de test** : régénérer `crates/kesh-db/test-schema/0001_schema_squash.sql` par `scripts/regen-test-schema.sh` (jamais à la main ; `test_schema_guard.rs`).
- **Sauvegarde** : une `.keshbackup` 0.26.x s'importe (colonne non obligatoire, P-10) — test à écrire ; la restauration révoque de toute façon toutes les sessions.

**C4 — Contrat de l'API** (ajouts seulement, § Versions de l'API : `c` pour le contrat ; la release est `b` par la migration) :

- `POST /api/v1/auth/login` : champ facultatif `rememberDevice: bool` (absent = `false`). Si la fonction est désactivée, **ignoré** : session ordinaire, réponse `rememberDevice: false` (pas de 400 : un écran ouvert avant la coupure ne doit pas bloquer la connexion).
- Réponses de `login`, `refresh`, `me` : `rememberDevice: bool` ; `idleExpiresIn` y porte, pour une session marquée, les secondes jusqu'à l'échéance absolue. **Le jeton de renouvellement reste dans le corps de `login` et de `refresh`** (P-13) : inchangé par cette fiche (R-1).
- `GET/PUT /api/v1/admin/session-settings` : `rememberDeviceEnabled`, `rememberDeviceDays`, `rememberDaysMin`, `rememberDaysMax` en réponse ; au `PUT`, les deux champs sont **facultatifs** (absents = inchangés), pour ne pas rompre un client existant ; hors bornes ⇒ 400 `VALIDATION_ERROR`, rien d'écrit.
- `GET /health` : `rememberDeviceEnabled` dans les deux branches (`false` si la base ne répond pas). **Recoupement** : `fix/2069-longueur-mot-de-passe` ajoute `passwordMinLength` au même corps (§ Recoupements) ; le nombre de champs se **recompte à l'intégration** (sept si les deux entrent).
- `docs/api-external.md` : ces ajouts, et la phrase « une session marquée n'est pas prolongée par le battement ».

**C5 — Cookies d'une session marquée.** `kesh_refresh_token` : `Max-Age` = secondes restantes jusqu'à l'échéance absolue (au `login` comme à chaque renouvellement), si bien que le navigateur l'oublie à l'échéance même sans requête. `kesh_access_token` : inchangé. Attributs inchangés (`HttpOnly`, `SameSite=Strict`, `Path`, `Secure` selon la configuration, **en HTTP comme en HTTPS** : Q2).

**C7 — Audit (Q3).** Deux entrées, libellés dans les quatre catalogues du journal, sites inscrits à `audit_acteur_garde.rs` :

- `auth.remember_device_login` à chaque connexion marquée (auteur = l'utilisateur, détails `{ "days": D }` avec le D en vigueur, jamais l'adresse IP ni le jeton). **Écriture au mieux**, selon le motif de `tracer_vol_de_jeton` (`auth.rs:595-620`) et de la demande de mot de passe oublié (`auth.rs:1115-1144`) : elle se fait **après** la création de la ligne de session, dans sa propre transaction ; un échec se journalise (`tracing::warn!`) et **ne fait pas échouer la connexion**, ni ne défait la session. *Motif* : `refresh_tokens::create` n'a pas de variante en transaction (P-15) ; une base qui ne peut plus écrire l'audit ne doit pas fermer la porte à tout le monde ; le motif dans la transaction (changement de mot de passe, `:687-696`) vaut pour un acte dont l'audit est la trace obligatoire, ce qu'une connexion n'est pas. **Angle mort assumé** (A-3) : une connexion marquée peut exister sans entrée si l'écriture échoue ; le `warn` la signale.
- `admin.remember_device_disabled` à la coupure de la fonction (auteur = l'administrateur, détails `{ "revoked_sessions": n }`), **dans la transaction** de l'enregistrement du réglage (C8) : bloquante, comme `admin.session_settings_updated`.
- **Pas d'entrée à l'échéance** : rien ne s'exécute à l'échéance (aucune requête n'est garantie), une entrée écrite « au passage » serait incomplète ; le manuel le dit (R1276).
- Les deux libellés vont au manuel utilisateur, liste des actions suivies (`tracabilite-journal-d-audit.tex`).

**C8 — Coupure de la fonction (Q2, décidée).** Interrupteur **activé par défaut**. Le couper (passage `true → false` à l'enregistrement) : (a) fait ignorer `rememberDevice` au `login` ; (b) **révoque aussitôt toutes les sessions marquées vivantes** (`revoke_remembered_in_tx`, motif `admin_disable`, l'un des cinq admis : pas de migration de la contrainte), **dans la transaction** de l'enregistrement du réglage ; (c) inscrit `admin.remember_device_disabled` avec le nombre de sessions fermées. **L'administrateur qui coupe ferme sa propre session marquée, s'il en a une** (elle tombe au plus tard à l'`exp` de son jeton d'accès, P-9) : écrit au manuel (R1272). Le motif `admin_disable` est le même que pour la désactivation d'un utilisateur (précédent : la restauration emploie `password_change`) ; **la distinction est portée par l'audit** (`admin.remember_device_disabled` contre l'action de désactivation d'utilisateur). Baisser D ne touche pas les sessions déjà ouvertes (elles gardent leur échéance, au plus l'ancien D) : cas rare, écrit au manuel ; pour les couper, désactiver puis réactiver. **Angle mort** (A-4) : une connexion marquée en cours au moment de la coupure (le `login` lit le réglage hors transaction) peut créer une ligne qui survit jusqu'à D ; cas rare, protégé par le mot de passe.

**C9 — Renommage du bouton de l'avertissement d'inactivité.** « Rester connecté » (#895) devient **« Continuer ma session »**, pour ne plus ressembler à la case « Rester connecté sur cet appareil » de 2067b, de sens opposé. Inventaire (à rejouer par `grep -rnF` sur la valeur, 4 locales comprises) : clé `session-idle-warning-stay` et son texte parlé `session-idle-warning-announce` dans les quatre catalogues de `crates/kesh-i18n/locales/{fr,de,en,it}-CH/messages.ftl` (fr « Continuer ma session » ; de « Sitzung fortsetzen » ; en « Continue my session » ; it « Continua la sessione » ; l'annonce cite le même libellé) ; repli `SessionIdleWarning.svelte:60`, `:73` et commentaires `:3`, `:29` ; commentaires de `session-idle.svelte.ts:27`, `:57`, `:478` ; tests `SessionIdleWarning.test.ts:33`, `:41`, `session-idle.svelte.test.ts:703`, `:896` (titres), `root-layout-session.test.ts` ; E2E `session-idle-warning.spec.ts:8`, `:14`, `:74` ; manuel utilisateur `premiers-pas.tex:37`, `:39` ; manuel d'administration `mise-a-jour-de-kesh.tex:416` ; annexe « Ce qui a changé ». Aucune clé ne change de nom (`session-idle-warning-stay` reste), seulement les valeurs ; les DE, IT, EN des manuels viendront plus tard.

## Critères d'acceptation

1. **Non marquée = inchangé.** Sans `rememberDevice` ou avec `false`, la ligne a `remember_device = FALSE`, l'échéance vaut `now + N`, le jeton n'a pas de revendication `remember`, les cookies sont ceux d'aujourd'hui (`Max-Age` du renouvellement = `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS`). **Preuve** : `session_idle_e2e.rs`, `session_settings_e2e.rs`, `auth_e2e.rs`, `auth_cookies_e2e.rs`, `auth_audit_e2e.rs`, `session-idle.svelte.test.ts`, `api-client.test.ts` et `auth.spec.ts` passent **sans modification de leurs assertions** : le diff de ces fichiers ne touche aucune assertion existante, seuls des tests neufs s'ajoutent. **Exception** : les assertions qui citent le libellé du bouton renommé (C9 : `SessionIdleWarning.test.ts`, `session-idle-warning.spec.ts`, titres de `session-idle.svelte.test.ts`) changent d'un mot, et seulement lui.
2. **Échéance absolue imposée par le serveur, à toute requête, même active.** Session marquée ouverte à t0 avec D : (a) toute requête authentifiée à `t ≥ t0 + D` rend 401, même si un battement ou une requête a eu lieu une seconde avant ; (b) `refresh` à `t ≥ t0 + D` rend 401 `token expired` ; (c) le contrôle est strict (pas de tolérance de 60 s), comme `idle_exp`. Test : jeton forgé **avec `remember = true`**, `idle_exp` passé d'une seconde et `exp` futur ⇒ 401 ; ligne marquée dont `expires_at` est passé ⇒ refresh 401.
3. **Rien ne repousse l'échéance.** Après `login` marqué : (a) N battements ⇒ `expires_at` inchangé à la milliseconde, réponse 200 avec `idleExpiresIn` décroissant, pas de cookie d'accès réémis ; (b) N renouvellements ⇒ chaque ligne neuve a le même `expires_at` et `remember_device = TRUE`, chaque jeton neuf le même `idle_exp` et `remember = true`, chaque cookie de renouvellement un `Max-Age` égal aux secondes restantes (± 2 s) ; (c) `set_idle_deadline` appelé directement sur une ligne marquée rend `false` et n'écrit rien ; (d) un battement sur une ligne marquée **révoquée ou échue** rend **401**, comme aujourd'hui.
4. **Échappe à l'inactivité (serveur).** Session marquée, N = 1 minute : après 2 minutes sans activité, une requête réussit.
5. **D appliqué et borné.** `login` marqué ⇒ `expires_at = now + D` (± 2 s) avec le D en vigueur ; `D ∉ [1, 30]` refusé au `PUT` (400, rien d'écrit, aucune entrée d'audit) et par la contrainte SQL (test qui écrit directement 0 et 31).
6. **Fermetures anticipées.** Une session marquée est fermée (refresh 401 ; requête 401 au plus tard à l'`exp` du jeton d'accès, P-9) par : la déconnexion ; la réinitialisation par courriel (mot de passe oublié) ; la réinitialisation par l'administrateur ; le changement du mot de passe par la route API (sur une autre session de l'utilisateur) ; la désactivation de l'utilisateur ; la restauration complète ; la détection de rejeu. Un test par chemin, sur une ligne `remember_device = TRUE`.
7. **Rejeu.** Un jeton marqué tourné, représenté hors grâce, révoque toutes les sessions de l'utilisateur, marquées comprises, et écrit `auth.session_theft_detected` (comportement existant, prouvé sur une session marquée).
8. **Coupure.** Interrupteur coupé ⇒ `rememberDevice: true` ignoré au `login` (session ordinaire, `rememberDevice: false` en réponse) ; sessions marquées vivantes révoquées (`admin_disable`) dans la transaction de l'enregistrement, y compris celle de l'administrateur qui coupe ; `admin.remember_device_disabled` écrit avec le nombre ; réactiver ne rouvre aucune session fermée ; couper deux fois de suite n'écrit rien la seconde fois.
9. **Audit.** `auth.remember_device_login` à chaque connexion marquée, jamais pour une connexion ordinaire ; **un échec d'écriture de l'audit ne fait pas échouer la connexion** (test : table d'audit rendue inaccessible, `login` marqué ⇒ 200, session marquée créée, `warn` émis) ; libellés présents dans les quatre catalogues ; garde `audit_acteur_garde.rs` à jour.
10. **Réglage à l'écran.** Section *Session* : interrupteur et durée, valeurs et bornes lues de l'API, conflit de version ⇒ message existant, enregistrement audité avant/après ; refusé aux clés d'API et aux non-Administrateurs (tests existants étendus par des cas neufs). Aucun réglage décrit au manuel ne manque à l'écran.
11. **Mot de passe (Q4).** `PUT /api/v1/auth/password` appelé par un client, depuis une session marquée : la session neuve est **ordinaire** (`now + N`, `remember_device = FALSE`) et toutes les sessions antérieures, marquées comprises, sont révoquées. Ni réinitialisation par courriel ni réinitialisation par l'administrateur n'émet de session.
12. **Compatibilité.** Un jeton d'accès émis par la 0.26.1 (sans `remember`) se décode `remember = false` ; une `.keshbackup` produite par la 0.26.1 s'importe sans erreur (lignes `remember_device = FALSE`, puis toutes révoquées).
13. **`/health`.** `rememberDeviceEnabled` figure dans les deux branches (200 et 503), `false` si la base ne répond pas.
14. **Bouton renommé.** Le bouton de l'avertissement d'inactivité se nomme « Continuer ma session » dans les quatre locales et dans le repli ; aucun « Rester connecté » (valeur exacte) ne subsiste dans `frontend/src`, `crates/kesh-i18n`, ni dans les manuels FR hors annexe historique (grep de la valeur).
15. **Manuel** : chaque règle visible de cette fiche figure au manuel (tâche T8), PDF régénéré et vérifié aplati.

## Tâches

- [ ] **T0 — Préalables.** `git fetch`, puis les deux `git grep` de la Dev Note « Marqueurs » ; vérifier qu'aucune migration `20261212*` n'existe. Relire `docs/agents-orchestration.md`, `docs/testing.md` § *Base de dev jetable*.
- [ ] **T1 — Migration et dépôt** (AC 3c, 5, 12) : C3 ; entité `RefreshToken`/`NewRefreshToken` (`remember_device`, `Debug` manuels) ; trois `SELECT` ; `create` ; garde de `set_idle_deadline` ; `revoke_remembered_in_tx` ; `installation_settings` (constantes, `is_valid_…`, défauts du code tant qu'aucune ligne, `update_…` étendu ou fonction sœur, audit avant/après) ; régénération du schéma de test ; P5, P6, P7 ; contrôle d'équivalence du schéma consigné.
- [ ] **T2 — Jeton et middleware** (AC 2, 12) : `SessionClaims.remember` (`#[serde(default, skip_serializing_if = "std::ops::Not::not")]`) ; `encode_session` prend la marque ; `CurrentUser.remember` (S19, dont `api_key.rs`) ; middleware **inchangé** dans sa logique (le test d'AC 2 le prouve).
- [ ] **T3 — Routes d'authentification** (AC 1-4, 6-9, 11) : `LoginRequest.remember_device` (`#[serde(default)]`, `Debug` manuel à compléter) ; `login` (S2), `refresh` (S5), `activity_with` (S7, décision sur la ligne), `me` (S14), `build_auth_cookies` (S15), `setup.rs` (S3) ; `change_password_with` inchangé (S6) ; audit C7 (au mieux pour la connexion).
- [ ] **T4 — Réglage, coupure et `/health`** (AC 5, 8, 10, 13) : `session_settings.rs` (C4), coupure (C8), `health.rs` (S18).
- [ ] **T5 — Écran du réglage et bouton renommé** (AC 10, 14) : `SessionIdleSection.svelte` (interrupteur, durée, bornes, conflit) ; C9 (catalogues, repli, commentaires, tests, E2E) ; clés i18n des quatre catalogues (`npm run lint-i18n-ownership`, `sitesTotal` de `i18n-keys.test.ts` recompté) ; Vitest.
- [ ] **T6 — Tests backend** : § Tests et mutations ; un binaire neuf `crates/kesh-api/tests/remember_device_e2e.rs` (squash `test-schema`) plus des cas neufs dans `session_settings_e2e.rs`, `auth_cookies_e2e.rs`, `admin_full_import_e2e.rs` (AC 12), `migrations_upgrade_path.rs` si la garde l'exige.
- [ ] **T7 — E2E Playwright** : `frontend/tests/e2e/session-settings-remember.spec.ts` (neuf) : écran *Session* : enregistrer une durée et l'interrupteur, les relire ; hors bornes refusé. `session-idle-warning.spec.ts` : le libellé renommé. Suite complète en local avant le push (CLAUDE.md § E2E) ; « vert » = échecs attendus seulement.
- [ ] **T8 — Manuel** (« toute règle visible s'écrit au manuel ») : § Tâche « manuel ».
- [ ] **T9 — Recette visuelle** : captures sur une base de démonstration, thème clair, dans `kesh-gate-logs/2067a/` : *Administration → Paramètres → Session* avec interrupteur et durée (activé, désactivé, erreur hors bornes, conflit de version) ; l'avertissement d'inactivité avec le bouton « Continuer ma session » ; joint au Dev Agent Record et au prompt de revue.
- [ ] **T10 — Documentation d'intégrateur** : `docs/api-external.md` (C4) ; `crates/kesh-api/README.md:40` et `:181` (la limite « non enforced » devient : les sessions ordinaires restent bornées par l'inactivité ; les sessions marquées par D).
- [ ] **T11 — Notes de version** (section ci-dessous) ; gates complets (CLAUDE.md § Test Locally First, base remise à zéro, `mem-guard`, verrou).

## Tâche « manuel »

Marqueurs `% R` réservés à cette fiche : **R1270 à R1279**. Réservation d'ensemble de la story 2067 : R1270 à R1284 (R1280 à R1284 à 2067b). **Recompte du 2026-12-12 après `git fetch`**, sur les 191 références de `git for-each-ref refs/remotes` : le plus haut marqueur `% R` employé sous `docs/manual` est **R1268** (`origin/fix/1847-nom-sauvegarde`, `origin/fix/2069-longueur-mot-de-passe`) ; `origin/fix/2069-longueur-mot-de-passe` réserve **R1269 et R1285** dans sa fiche (`fix-2069-longueur-mot-de-passe.md`, qui déclare elle-même R1270 à R1284 à la 2067) ; aucun autre `R1270` à `R1284` n'apparaît dans `docs/` ni `_bmad-output/` d'une branche autre que `story/2067-rester-connecte`. `securite.tex` ne porte encore aucun marqueur (chapitre non réécrit par l'Epic 77).

Règles visibles à écrire (une phrase chacune, langage clair, sans « depuis la version »). **Le manuel livré ne décrit que ce que cette fiche fait** : la case de l'écran de connexion n'est mentionnée que par 2067b (qui complète R1270) ; ici, la fonction se décrit comme une session que le client demande à la connexion.

**Manuel d'administration, `securite.tex`, sous-section neuve après `sec:duree-inactivite`** (`\label{sec:rester-connecte}`) :
- R1270 — Où (section *Session*, Administrateur seul, refusé aux clés d'API), bornes (**1 à 30 jours**), défaut (**30 jours, fonction activée**), tracé au journal d'audit avant/après. Ce que la fonction fait : une session demandée « rester connecté » échappe à l'inactivité jusqu'à la durée maximale.
- R1271 — L'échéance est absolue : fixée à la connexion, ni l'activité ni le renouvellement ne la repoussent ; le serveur refuse toute requête au-delà, à la seconde ; aucun avertissement ne précède la fermeture.
- R1272 — Baisser la durée ne touche pas les sessions déjà ouvertes. Couper la fonction les ferme toutes aussitôt (celle de l'administrateur comprise, s'il en a une) et l'inscrit au journal ; réactiver ne rouvre rien.
- R1273 — Le cookie de renouvellement d'une session marquée vit jusqu'à l'échéance et pas au-delà ; `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS` ne règle que celui des sessions ordinaires.
- R1274 — **Mise en garde** : la fonction marche aussi quand Kesh est servi en HTTP, mais une session longue sur une connexion non chiffrée expose son cookie à qui écoute le réseau. Servir Kesh derrière un proxy HTTPS (`\S\ref{sec:servir-https}`) ; le chiffrement est l'affaire du proxy, non de Kesh.
- R1275 — Conduite à tenir en cas de perte ou de vol d'un appareil : **mot de passe oublié** (si l'envoi de courriels est configuré), **réinitialisation par l'administrateur**, ou **coupure de la fonction** ; l'interface n'a pas d'écran de changement de mot de passe ; la route de l'API existe (session exigée, clé d'API refusée, session neuve ordinaire).
- R1276 — Le journal d'audit inscrit chaque connexion « rester connecté » (au mieux : une écriture qui échoue ne ferme pas la connexion, et laisse une alerte dans les traces) et la coupure de la fonction ; il n'inscrit pas l'échéance. *Même règle, second site* : la liste des actions de `tracabilite-journal-d-audit.tex` (manuel utilisateur).
- R1277 — **« Clients hors navigateur »** (`securite.tex`, après `sec:duree-inactivite`) : la phrase actuelle (« … ne prolonge donc pas sa session : elle prend fin à la connexion plus la durée réglée ») se réécrit : un programme qui envoie `rememberDevice: true` à la connexion obtient, tant que la fonction est activée, une session qui dure jusqu'à la durée maximale ; sinon, elle prend fin à la connexion plus la durée d'inactivité.

**Manuel d'administration, `monitoring-et-logs.tex`** : R1278 — champ `rememberDeviceEnabled` de `/health` (tableau des champs ; `false` quand la base ne répond pas). « cinq champs » figure **deux fois** : `:75` (« La réponse porte cinq champs. ») et `:95` (R015) ; les deux se recomptent (six ; sept si `passwordMinLength` de la 2069 est entré, § Recoupements), de même que l'exemple JSON.

**Manuel d'administration, `configuration.tex`** : `:271` la ligne de `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS` précise « des sessions ordinaires » ; **`:284`** (marqueur `R1010 R1009`) : « Aucune durée absolue ne borne la session d'un utilisateur actif » devient fausse pour une session marquée, et se réécrit (la session ordinaire n'a pas de durée absolue ; la session marquée a la durée maximale réglée dans l'interface, `\S\ref{sec:rester-connecte}`). Ces deux phrases gardent leurs marqueurs et ajoutent R1273.

**Manuels, bouton renommé** : R1279 — le bouton de l'avertissement se nomme « Continuer ma session » : `mise-a-jour-de-kesh.tex:416` (admin) et `premiers-pas.tex:37`, `:39` (utilisateur). Les phrases R001 et R002 de `premiers-pas.tex` ne bougent pas dans cette fiche (la case est dans 2067b).

**À relire sur le thème « inactivité »** (le grep du jour liste aussi) : `annexes.tex`, `depannage.tex`, `sauvegarde-et-restauration.tex:866` (« soixante minutes si l'écran ne la connaît pas encore » : exact pour une session marquée, qui n'a pas de durée d'inactivité à connaître, à vérifier), `comptes-bancaires.tex`, `comptabilite-multi-devises.tex` : seules les phrases rendues fausses se changent.

**Fiche technique** (CLAUDE.md 4-quater) : `docs/manual/fr/datasheet.tex:64` et `docs/manual/en/datasheet.tex:63` (« fermeture après une durée d'inactivité réglable » → ajouter l'option « session longue à échéance absolue réglable »), les deux langues ensemble ; brochure : relire, probablement inchangée (ni sigle ni norme, pas de numéro de version).

Annexe « Ce qui a changé, version par version » des deux manuels : entrée v0.27.0. PDF régénérés (`make fr`) pour la vérification, **non commités** dans `story/…` (CLAUDE.md § Fusions et fichiers communs). Vérification aplatie : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | grep -c 'Continuer ma session'`, et sur la valeur supprimée (`Rester connecté[^ ]` hors « sur cet appareil » : zéro hors annexe). Traductions DE, IT, EN des manuels : plus tard (CLAUDE.md, 4-ter).

`securite.tex` est touché par neuf branches (Epics 70, 77-13, 80, 89, 96, releases), `premiers-pas.tex` par `origin/docs/77-3-premiers-pas-et-onboarding` : le second arrivé résout, en gardant les deux intentions.

## Analyse de sécurité

Kesh se juge comme exposé à Internet (CLAUDE.md § Priorités des défauts).

| # | Menace | Traitement |
|---|---|---|
| R-1 | **Vol du jeton de renouvellement.** **Fait au code (P-13)** : le jeton est dans le cookie `HttpOnly` **et** dans le corps JSON de `login` (`auth.rs:187`) et de `refresh` (`auth.rs:409`), conservé pour rétro-compatibilité. `HttpOnly` ne protège donc **pas** ce jeton d'une XSS : un script de la page appelle `POST /api/v1/auth/refresh` (même origine, cookie joint d'office) et lit le jeton neuf dans le corps. **Ce que cela implique** : (1) une XSS obtient déjà aujourd'hui une session que le battement (`POST /api/v1/auth/activity`) prolonge sans fin pour une session **ordinaire** — la comparaison « D jours contre N minutes » est donc mal posée ; (2) pour une session marquée, le script obtient au plus l'échéance absolue, qu'aucun appel ne repousse ; (3) **le seul écart réel que la case introduit** est le vol « au repos » (copie du profil, logiciel malveillant, poste emprunté) pendant que la victime est absente : le voleur dispose de jusqu'à D jours, là où la session ordinaire se ferme après N minutes d'inactivité. | Borne D ≤ 30 jours, défaut 30 ; rotation à chaque renouvellement, et le premier des deux, légitime ou voleur, qui renouvelle après l'autre déclenche la révocation de toutes les sessions (P-5) ; **parades en cas de vol** : mot de passe oublié, réinitialisation par l'administrateur (toutes deux révoquent toutes les sessions), coupure de la fonction (révoque les sessions marquées) ; l'interface n'offrant pas de changement de mot de passe, le manuel ne le propose pas (R1275). Empreinte seule en base (0.17.4, #890) : une fuite de la base ne donne pas de jeton utilisable. **Retirer `refreshToken` du corps** de `login` et de `refresh` fermerait le chemin XSS, mais c'est **une rupture de contrat** (⚠️ en tête des notes de version, `b`) : **hors périmètre**, décision du Project Lead, **issue à ouvrir** (cf. § Ce qui reste ouvert). |
| R-2 | **Poste partagé.** | La case n'existe pas encore (2067b) ; à 2067b, jamais cochée par défaut ; l'administrateur peut couper la fonction (C8). |
| R-3 | **Rejeu.** | Inchangé (P-5), prouvé sur une session marquée (AC 7). La grâce de 30 s s'applique pareillement. |
| R-4 | **CSRF.** | `SameSite=Strict` sur les deux cookies : un site tiers n'envoie aucun cookie de Kesh. Le `login` attend un corps JSON (`Content-Type: application/json`), ce qu'un formulaire tiers ne produit pas sans requête de contrôle préalable. Une « connexion forcée » marquée sur le compte de l'attaquant n'est pas plus grave qu'une connexion forcée ordinaire. |
| R-5 | **`Secure` et HTTP.** Le cookie de renouvellement est `Secure` selon `KESH_COOKIE_SECURE`, `true` par défaut (`config.rs:547`). Derrière HTTP en clair (réglage `false`), le cookie circule en clair, **comme le cookie de renouvellement ordinaire aujourd'hui** ; un cookie intercepté se prolonge déjà sans fin par le battement ; l'échéance absolue **réduit** ce risque pour une session marquée. | **Décision du Project Lead (Q2, 2026-12-12)** : aucune contrainte de code, la fonction marche en HTTP ; « HTTPS n'est pas l'affaire de Kesh, mais du proxy ». **Mise en garde au manuel d'administration** (R1274). Variante non retenue : un avertissement à l'écran *Session* quand `cookie_secure` est faux. |
| R-6 | **Révocation et jeton d'accès sans état.** | Inchangé : un jeton d'accès vit au plus `KESH_JWT_EXPIRY_MINUTES` après une révocation (P-9) ; il ne vit jamais au-delà de l'échéance absolue (`idle_exp` strict). |
| R-7 | **Abaissement de la sécurité par l'API** : un client qui envoie `rememberDevice: true`. | Même borne D, mêmes révocations ; permis par la fonction elle-même ; audité (C7). Fonction coupée ⇒ ignoré. |
| R-8 | **Fonction ouverte par l'API sans case** (livrée seule). | Voulu : la fiche part seule (§ Ce que livre cette fiche) ; l'administrateur dispose de l'interrupteur et de la durée dès cette fiche. |
| R-9 | **Fuite d'information par `/health`.** | Un booléen de configuration, comme `forgotPasswordEnabled` ; aucune durée, aucun compte. |
| R-10 | **Journal** : ni jeton, ni empreinte, ni adresse IP dans l'audit ou les traces. | `Debug` manuels de `LoginRequest`, `RefreshToken`, `NewRefreshToken` complétés sans exposer de secret. |

Aucun P1 n'est ouvert par la fonction elle-même ; toute faille trouvée en revue sur ces chemins est P1 (atteignable par une requête).

## Tests et mutations prévus

Tests neufs (binaire `remember_device_e2e.rs` sauf mention) :

- T-1 `login_marque_pose_echeance_absolue_et_marque` (AC 5) ; T-2 `login_non_marque_identique_a_aujourd_hui` (AC 1, valeurs des champs et cookies) ; T-3 `battement_ne_deplace_jamais_echeance_marquee` (AC 3a) ; T-3b `battement_sur_ligne_marquee_revoquee_ou_echue_rend_401` (AC 3d) ; T-4 `renouvellement_recopie_echeance_et_marque` (AC 3b, trois tours) ; T-5 `set_idle_deadline_refuse_ligne_marquee` (dépôt, AC 3c) ; **T-6 `requete_refusee_a_echeance_absolue_meme_active`** (AC 2a/c) : jeton forgé **`remember = true`**, `idle_exp` passé d'une seconde, `exp` futur ⇒ 401 ; **T-7 `refresh_refuse_apres_echeance_absolue`** (AC 2b) : **ligne marquée** (`remember_device = TRUE`) dont `expires_at` est passé ⇒ 401 ; T-8 `session_marquee_survit_a_l_inactivite` (AC 4, N = 1, ligne et jeton vieillis artificiellement) ; T-9 à T-15 une fermeture par chemin (AC 6) ; T-16 `rejeu_sur_session_marquee` (AC 7) ; T-17 `coupure_ignore_et_revoque_marquees` (AC 8, y compris la session de l'administrateur, double coupure sans seconde entrée) ; T-18 `audit_connexion_marquee_seulement` (AC 9) ; T-18b `echec_d_audit_ne_ferme_pas_la_connexion` (AC 9 : table d'audit rendue inaccessible dans la base du test, `login` marqué ⇒ 200) ; T-19 `bornes_d_refusees_handler_et_contrainte` (`session_settings_e2e.rs`, AC 5, 10 ; écrit 0 et 31) ; T-20 `cookie_max_age_egal_au_restant` (`auth_cookies_e2e.rs`, AC 3b) ; T-21 `jeton_sans_remember_se_decode_faux` (`jwt.rs`, AC 12) ; T-22 `sauvegarde_0_26_s_importe` (`admin_full_import_e2e.rs`, AC 12) ; T-23 `health_expose_drapeau_dans_les_deux_branches` (AC 13) ; T-24 `changement_mot_de_passe_session_neuve_ordinaire` (AC 11).
- Vitest : `SessionIdleSection` (bornes 1 à 30, conflit de version, interrupteur) ; `SessionIdleWarning` (libellé et repli renommés).

Mutations (chacune doit faire rougir au moins un test nommé ; résultat au Dev Agent Record) :

| M | Mutation | Test tueur attendu |
|---|---|---|
| M1 | Retirer la garde `AND remember_device = FALSE` de `set_idle_deadline` **et** le court-circuit de `activity_with` | T-3, T-5 |
| M2 | Recalculer l'échéance au renouvellement (`now + D`) au lieu de la recopier | T-4 |
| M3 | Ne pas recopier la marque au renouvellement | T-4 (marque fausse au 2ᵉ tour), T-3 |
| M4 | Middleware : ajouter la tolérance de 60 s à `idle_exp` | T-6 |
| M5 | `login` : ignorer la coupure de la fonction | T-17 |
| M6 | `login` : marquer la session même sans `rememberDevice` | T-2 |
| M7 | Cookie marqué : `Max-Age = refresh_token_max_lifetime` | T-20 |
| M8 | Contrainte SQL `BETWEEN 1 AND 365` / constante MAX à 365 ou à 90 | T-19 |
| M9 | Coupure sans révocation des sessions marquées | T-17 |
| M10 | `#[serde(default)]` retiré de `remember` | T-21 |
| M11 | Audit écrit aussi pour une connexion ordinaire | T-18 |
| **M12** | **Middleware : contrôle d'`idle_exp` sauté si `remember`** (`if !session.remember && now >= idle_exp`) | **T-6, sur un jeton `remember = true`** |
| **M13** | **`refresh` : contrôle `expires_at <= now` sauté si `remember_device`** | **T-7, sur une ligne marquée** |
| M14 | `activity_with` : décision « marquée » prise sur la revendication du jeton au lieu de la ligne (une ligne révoquée rend 200) | T-3b |
| M15 | `login` : l'échec de l'audit fait échouer la connexion (`?` au lieu du `warn`) | T-18b |
| M16 | `admin_disable` remplacé par un motif hors contrainte, ou révocation hors transaction à la coupure | T-17 |
| M17 | Libellé du bouton non renommé dans un catalogue | Vitest du libellé, test de cohérence des quatre catalogues |

Après restauration d'une mutation par `cp`/`mv`, **toucher le fichier** (cargo garde sinon le binaire muté).

## Recette visuelle

Captures (§ T9), thème clair, données de démonstration : *Administration → Paramètres → Session* (activé, désactivé, erreur de borne, conflit de version) ; l'avertissement d'inactivité avec « Continuer ma session ». Jointes au Dev Agent Record et au prompt de la revue de code. Les captures de `website/img/vitrine/` et de la brochure ne montrent pas l'avertissement d'inactivité (à vérifier à la release, audit de documentation, point 1).

## Notes de version

> **Migration** : cette version ajoute une colonne aux sessions et deux réglages. Faites la sauvegarde complète d'avant la mise à jour (base, `.keshbackup`, dossier des documents) — manuel d'administration, *Mise à jour de Kesh*.
>
> **Ajouté** — Sessions « rester connecté » : un client qui le demande à la connexion obtient une session qui n'est plus fermée pour inactivité, mais qui prend fin dans tous les cas après une durée maximale (30 jours par défaut, de 1 à 30 jours), réglée par l'administrateur dans *Administration → Paramètres → Session*, où il peut aussi couper la fonction (les sessions concernées se ferment aussitôt). Chaque connexion de ce genre et la coupure s'inscrivent au journal d'audit. Le manuel d'administration met en garde contre les connexions non chiffrées. (#2067)
>
> **Modifié** — Le bouton de l'avertissement d'inactivité se nomme désormais « Continuer ma session ».
>
> **API** (ajouts, sans rupture) : `rememberDevice` au `POST /auth/login` et dans les réponses de `login`, `refresh`, `me` ; `rememberDeviceEnabled` dans `/health` ; deux champs facultatifs de `/admin/session-settings`.

## Angles morts assumés

- **A-1** — Baisser D ne raccourcit pas les sessions déjà ouvertes (cas rare, écrit au manuel R1272 ; la coupure les ferme).
- **A-2** — Pas d'avertissement avant l'échéance absolue (écrit R1271).
- **A-3** — Une connexion marquée peut exister sans entrée d'audit si l'écriture au mieux échoue (C7) ; le `warn` la signale.
- **A-4** — Course entre la coupure et une connexion marquée en cours : la ligne créée juste après la révocation survit jusqu'à D (C8), cas rare protégé par le mot de passe.
- **A-5** — L'échéance n'est pas auditée (C7).
- **A-6** — Connexion marquée puis connexion ordinaire dans le même navigateur : l'ancienne ligne marquée reste vivante en base jusqu'à son échéance, sans cookie pour s'en servir (comportement identique aujourd'hui pour toute ligne remplacée).
- **A-7** — Aucune liste « mes appareils » ni « fermer mes autres sessions ». Candidat à une CR séparée.

## Règle de splitting préventif

Modules dont le **code de production** change : `kesh-db`, `kesh-api`, `kesh-i18n` (libellés d'audit, bouton renommé), `frontend/src/lib/features/settings` (réglage), `frontend/src/lib/shared/components` (bouton renommé). Cinq modules : la règle (« plus de cinq ») ne s'impose pas. Cette fiche est la **moitié serveur** du découpage décidé par le Project Lead le 2026-12-12 ; la moitié écran de connexion est `2067b-rester-connecte-case.md` (socle du frontend hors `features/`, `kesh-i18n`).

Signal de recyclage à surveiller pendant la validation : un défaut né d'un correctif sur la frontière jeton/ligne/battement ⇒ proposer d'abord la variante simple (Q4 « session neuve ordinaire », pas de fusion d'échéances).

## Estimation jusqu'à la coupure du 2026-12-17 à midi

| Étape | Durée |
|---|---|
| Validation de la fiche (P2 complète Sonnet, puis passes jusqu'à convergence) | 3 à 6 h |
| Développement backend (T1-T4, T6) | 8 à 12 h |
| Écran du réglage et bouton (T5, T7) | 2 à 4 h |
| Manuel, documentation, recette visuelle (T8-T10) | 2 à 3 h |
| Revue de code (2 à 3 passes) et remédiations | 4 à 8 h |
| Gates complets et E2E complet (file comprise) | 3 à 6 h |
| **Total** | **22 à 39 h** de travail continu |

Du samedi 12.12 au jeudi 17.12 à midi : environ quatre jours et demi. **Tenable.** Cette fiche porte la migration : **elle doit être prête à la coupure pour entrer dans la v0.27.0**. Si elle ne tient pas (constat au plus tard le mardi 16.12 au soir), elle sort vers la v0.28.0 **et emporte sa migration** (CLAUDE.md § Cadence) ; 2067b la suit (elle dépend d'elle).

## Ce qui reste ouvert

- **Retrait de `refreshToken` du corps de `login` et de `refresh`** (R-1, P-13) : rupture de contrat, décision du Project Lead ; à tracer **en issue** hors périmètre (l'agent de cette remédiation n'écrit pas dans GitHub : l'orchestrateur l'ouvre, après recherche d'une issue déjà couverte).
- Le nombre de champs de `/health` et le recompte des audits de migrations à l'intégration (§ Recoupements).

## Dev Notes

### Ce qu'il faut préserver

- La **sémantique d'aujourd'hui de toute session non marquée**, au bit près : échéance `now + N`, battement `now − âge + N` sans garde de monotonie, recopie au renouvellement, grâce de rotation, détection de rejeu, ordre des refus du battement (403 clé, 400 corps, 401 cookie), cookies. Aucune assertion des tests existants ne change (AC 1, exception du libellé).
- `idle_exp` reste **obligatoire** dans `encode_session` ; la revendication neuve est facultative au décodage.
- `.trunc_subsecs(3)` sur toute échéance écrite (`auth.rs:47-53`).
- N est lu **avant** la rotation dans `refresh` (#898, S-E5) ; D n'a pas besoin d'être relu : la recopie suffit.
- Les révocations hors transaction restent hors transaction (`users.rs:362-366`) ; la révocation à la coupure de la fonction, elle, se fait **dans** la transaction de l'enregistrement du réglage.

### Fichiers à toucher (UPDATE sauf mention)

`crates/kesh-db/migrations/20261212000001_remember_device.sql` (NEW) ; `crates/kesh-db/src/entities/refresh_token.rs` ; `crates/kesh-db/src/repositories/refresh_tokens.rs` ; `crates/kesh-db/src/repositories/installation_settings.rs` ; `crates/kesh-db/test-schema/0001_schema_squash.sql` (régénéré) ; `docs/migrations-idempotence-audit.md` ; `crates/kesh-api/src/auth/jwt.rs` ; `crates/kesh-api/src/auth/api_key.rs` ; `crates/kesh-api/src/middleware/auth.rs` (`CurrentUser` seulement) ; `crates/kesh-api/src/helpers.rs` (test) ; `crates/kesh-api/src/routes/auth.rs` ; `crates/kesh-api/src/routes/setup.rs` ; `crates/kesh-api/src/routes/session_settings.rs` ; `crates/kesh-api/src/routes/health.rs` ; `crates/kesh-api/README.md` ; `crates/kesh-api/tests/remember_device_e2e.rs` (NEW), `session_settings_e2e.rs`, `auth_cookies_e2e.rs`, `admin_full_import_e2e.rs`, `audit_acteur_garde.rs` ; `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` ; `frontend/src/lib/features/settings/SessionIdleSection.svelte` (+ test) ; `frontend/src/lib/shared/components/SessionIdleWarning.svelte` (+ test) ; `frontend/src/lib/app/stores/session-idle.svelte.ts` (commentaires) et son test (titres) ; `frontend/src/routes/root-layout-session.test.ts` si le libellé y figure ; `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`) ; `frontend/tests/e2e/session-settings-remember.spec.ts` (NEW) et `session-idle-warning.spec.ts` ; manuels (§ Tâche « manuel ») ; `docs/api-external.md`.

### Recoupements et intégration

- **`fix/2069-longueur-mot-de-passe`** (`origin/…`, fiche `fix-2069-longueur-mot-de-passe.md`, v0.27.0) ajoute **`passwordMinLength`** au corps de `/health`, le drapeau dans `feature-flags.svelte.ts`, les deux sites de lecture de `/health` (`+layout.svelte`, `api-health.svelte.ts`), le passage « cinq » → « six » champs aux deux endroits de `monitoring-et-logs.tex` (`:75`, `:95`), R1013 à `configuration.tex:287` (trois lignes sous `:284`), et réserve les marqueurs **R1269** et **R1285**. **Règle d'intégration** : la seconde fusionnée résout en **gardant les deux champs** (`rememberDeviceEnabled` et `passwordMinLength`), **recompte** les champs de `/health` (sept), reprend l'exemple JSON et les deux phrases « N champs » ; aucun conflit de marqueurs tant que la 2069 reste sur R1269 et R1285.
- **Migration** : § C3 (ordre face à l'Epic 80, équivalence du schéma, indépendance vis-à-vis de la 102-5).
- **Fusion** : story hors epic portant une migration ⇒ sa PR attend l'accord du Project Lead (CLAUDE.md § Fusions) ; elle entre par la branche de release de la v0.27.0 ou par `main` selon sa décision.
- **Manuels** : `securite.tex`, `premiers-pas.tex`, `configuration.tex`, `monitoring-et-logs.tex` touchés par d'autres branches : le second arrivé résout.
- **2067b** dépend de cette fiche (champs `rememberDevice`, `rememberDeviceEnabled`).

### Marqueurs (commandes de vérification, à rejouer à T0)

```sh
git fetch -q origin
for r in $(git for-each-ref --format='%(refname)' refs/remotes); do git grep -hoE '% R[0-9]+' $r -- docs/manual; done | grep -oE '[0-9]+' | sort -n | uniq | tail -1   # 1268 le 2026-12-12
for r in $(git for-each-ref --format='%(refname)' refs/remotes | grep -v 2067); do git grep -hoE 'R12(69|[7-9][0-9])' $r -- docs _bmad-output; done | sort -u   # R1269 et R1285 (fiche de la 2069) ; R1270 à R1284 seulement comme réservation de la 2067 dans la fiche de la 2069
```

### Gates

CLAUDE.md § Test Locally First : base remise à zéro avant tout gate complet ; exception `kesh-db` (migration et repository touchés ⇒ gate complet même en boucle de revue) ; `mem-guard` et verrou ; E2E complet au dernier commit de code. P8 : un démarrage sur base persistante (E2E ou `cargo run`) avant le push.

### Références

- `crates/kesh-api/src/routes/auth.rs` (lignes citées ci-dessus) ; `crates/kesh-api/src/middleware/auth.rs:152-161` ; `crates/kesh-api/src/auth/jwt.rs` ; `crates/kesh-db/src/repositories/refresh_tokens.rs` ; `crates/kesh-db/src/repositories/installation_settings.rs` ; `crates/kesh-api/src/config.rs:738-783` ; `docs/manual/fr/chapitres/administration/securite.tex:38-62`, `:74` ; `crates/kesh-api/src/routes/users.rs` (`reset_password`).

## Dev Agent Record

### Agent Model Used

(à remplir)

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-12 — Fiche issue du découpage de la 2067 (décision de Guy du 2026-12-12), par remédiation de la validation P1 de la fiche d'origine (Opus 5.5 ; 0 CRITICAL, 1 HIGH, 11 MEDIUM, 9 LOW, rapport `kesh-gate-logs/s2067/validation-P1.md`). **Décisions de Guy du 2026-12-12 inscrites** : Q1 (réglage à l'interface, administrateur seul, 1 à 30 jours, 30 par défaut), Q2 (fonction coupable, activée par défaut, la coupure ferme les sessions marquées et s'inscrit au journal, fonctionne en HTTP, mise en garde au manuel, aucun argument tiré d'une installation), Q3 (audit de chaque connexion marquée et de la coupure, pas l'échéance ; connexion au mieux sur le motif de `tracer_vol_de_jeton`, `auth.rs:595-620`), Q4 (session ordinaire après tout changement ou réinitialisation ; chemins réels reformulés), bouton « Rester connecté » renommé « Continuer ma session », découpage en 2067a et 2067b. **Traitement des constats** : H1 (parades réelles : mot de passe oublié, réinitialisation par l'administrateur, coupure ; plus de « changez votre mot de passe ») ; M1 (R-1 réécrite : le jeton de renouvellement est aussi dans le corps JSON, `auth.rs:187`, `:409` ; retrait = rupture de contrat, hors périmètre, issue à ouvrir) ; M2, M3 (Q2 et Q1 décidées, motifs supprimés) ; M4 (`configuration.tex:284`, « Clients hors navigateur », les deux « cinq champs », fiche technique FR/EN ; R001 de `premiers-pas.tex` à 2067b) ; M5 (bouton renommé, C9) ; M6 (`api-health.svelte.ts:73` à 2067b) ; M7 (recoupement avec `fix/2069-longueur-mot-de-passe` : règle d'intégration, marqueurs R1269 et R1285 à la 2069) ; M8 (T-6 force `remember = true`, mutations M12 et M13) ; M9 (audit de connexion au mieux, test du cas d'échec T-18b) ; M10 (découpage : le réglage et le manuel d'administration avec le serveur, la case avec 2067b ; la fonction n'est visible de personne tant que 2067b manque, dit en tête) ; M11 (AC 11 limité au serveur ; R1275 de l'ancienne fiche retiré) ; L1 à L9 (sites S3, S19 et `api_key.rs` ; décision de S7 lue sur la ligne et 401 conservé pour une ligne révoquée ou échue, AC 3d et M14 ; A-4 course à la coupure ; session de l'administrateur fermée, AC 8 et R1272 ; test du layout et de la restauration à 2067b ; ordre des migrations et équivalence du schéma, sans clause `AFTER` ; motif `admin_disable` et audit distinct). Nouvelles bornes : migration `BETWEEN 1 AND 30`. Marqueurs : R1270 à R1279 à cette fiche, R1280 à R1284 à 2067b ; recompte du 2026-12-12 sur 191 références (plus haut employé R1268 ; R1269 et R1285 pris par la 2069). Validation P2 complète (Sonnet) à lancer, contexte frais, après cette remédiation.
