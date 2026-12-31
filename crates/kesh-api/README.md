# kesh-api

Serveur HTTP Axum de Kesh. Expose l'API REST `/api/v1/*`, le healthcheck
`/health`, et sert le frontend SvelteKit en SPA via `ServeDir`.

## Structure

```
src/
├── main.rs          # Point d'entrée : logging, pool, migrations, bootstrap, serve
├── lib.rs           # AppState + build_router (exposé aux tests d'intégration)
├── config.rs        # Config::from_env + validation + Debug masquant les secrets
├── errors.rs        # AppError + IntoResponse exhaustif vers JSON structuré
├── auth/
│   ├── password.rs  # Argon2id hash/verify + dummy_verify (timing-attack)
│   ├── jwt.rs       # Claims / SessionClaims (idle_exp) HS256 + encode_session/decode_session (leeway 60s sur exp)
│   └── bootstrap.rs # ensure_admin_user (FR3 : admin auto au démarrage)
├── middleware/
│   ├── auth.rs      # require_auth (from_fn_with_state) + CurrentUser
│   └── rate_limit.rs # RateLimiter in-memory par IP (story 1.6)
└── routes/
    ├── health.rs    # GET /health (DB check)
    └── auth.rs      # POST /api/v1/auth/{login,logout,refresh}, PUT /api/v1/auth/password
tests/
└── auth_e2e.rs      # Tests E2E spawn_app avec reqwest
```

## Variables d'environnement

| Variable | Obligatoire ? | Défaut | Description |
|---|---|---|---|
| `DATABASE_URL` | **oui** | — | URL MariaDB, format `mysql://user:pass@host:port/db` |
| `KESH_JWT_SECRET` | **oui** | — | Clé HS256, **≥ 32 bytes**. Pas de valeur par défaut. |
| `KESH_PORT` | non | `80` | Port HTTP |
| `KESH_HOST` | non | `127.0.0.1` | Interface d'écoute. Set `0.0.0.0` explicitement en prod (reverse proxy en front). **Incompatible avec `KESH_TEST_MODE=true` si non-loopback.** |
| `KESH_TEST_MODE` | non | `false` | `true`/`1` active `/api/v1/_test/*` (seed/reset DB). **DEV/CI ONLY** — refuse le démarrage si combiné avec un `KESH_HOST` non-loopback. |
| `KESH_ADMIN_USERNAME` | non | `admin` | Username du compte admin bootstrap (FR3) |
| `KESH_ADMIN_PASSWORD` | non | *vide* | Mot de passe admin bootstrap. Absent ou vide → onboarding `/setup`. Si posé : ≥ 12 caractères ; **refus au démarrage** s'il vaut `changeme`, contient `GENERATE_ME` ou est un gabarit entre chevrons `<…>` |
| `KESH_JWT_EXPIRY_MINUTES` | non | `15` | Durée de vie de l'access token (rythme des renouvellements ; ne fixe pas la fin de session), borné `[1, 1440]` |
| `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS` | non | `30` | Durée de vie du cookie de renouvellement, reposé à chaque renouvellement, bornée `[1, 365]` ; une session « rester connecté » fait exception : son cookie dure jusqu'à l'échéance absolue réglée dans l'interface |
| `KESH_RATE_LIMIT_WINDOW_MINUTES` | non | `15` | Fenêtre de comptage des mots de passe refusés, à la connexion et au changement de mot de passe `[1, 1440]` |
| `KESH_RATE_LIMIT_MAX_ATTEMPTS` | non | `5` | Nombre max de tentatives échouées : par IP à la connexion, par utilisateur et par IP au changement de mot de passe `[1, 100]` |
| `KESH_RATE_LIMIT_BLOCK_MINUTES` | non | `30` | Durée de blocage après dépassement du seuil `[1, 1440]` |
| `KESH_TRUSTED_PROXIES` | non | *vide* | Proxys de confiance : adresses, ou réseaux CIDR qui ne contiennent que des proxys, séparés par des virgules. Le proxy doit poser lui-même `X-Forwarded-For`, qui n'est lu que venant d'eux, pour compter les essais par client (connexion, premier compte, mot de passe oublié, changement de mot de passe). **Refus au démarrage** si une entrée est fausse. Le serveur MCP a son propre réglage |
| `KESH_STATIC_DIR` | non | `frontend/build` | Répertoire du SPA SvelteKit buildé |
| `RUST_LOG` | non | `info` | Filtre `tracing_subscriber::EnvFilter` |

Depuis la 0.17.3, `KESH_REFRESH_INACTIVITY_MINUTES` **n'est plus lue** (ni lecture, ni avertissement) : la durée d'inactivité de la session se règle dans l'interface (Administration → Paramètres, section Session ; table système `_kesh_installation_settings`, 60 minutes par défaut).

### Génération d'un `KESH_JWT_SECRET` valide

```bash
openssl rand -hex 32
```

Produit une chaîne hex de 64 caractères = 32 bytes d'entropie. **Ne jamais
committer un vrai secret dans le repo.** Le fichier `.env.example` porte le
placeholder `<GENERATE_ME: openssl rand -hex 32>`, et `docker-compose.yml` le
défaut de garde `change-me-32-bytes-…` : tous deux sont **refusés au démarrage**
(erreur fatale `ConfigError::InsecureJwtSecret`), comme toute valeur contenant
`change-me` ou `GENERATE_ME`, ou de la forme `<…>`.

### Comportement au démarrage (story 1.5)

1. **Logging** initialisé (`tracing_subscriber` + `EnvFilter`).
2. **Config** chargée depuis l'environnement. Erreur fatale (`exit 1`) si :
   - `DATABASE_URL` manquante
   - `KESH_JWT_SECRET` manquante
   - `KESH_JWT_SECRET` placeholder — contient `change-me` ou `GENERATE_ME`, ou de la forme `<…>` (`ConfigError::InsecureJwtSecret`, contrôlé avant la longueur)
   - `KESH_JWT_SECRET` < 32 bytes (`ConfigError::WeakJwtSecret`)
   - `KESH_ADMIN_PASSWORD` posé et placeholder — `changeme`, contient `GENERATE_ME`, ou de la forme `<…>` (`ConfigError::InsecureAdminPassword`) — ou de moins de 12 caractères (`ConfigError::WeakAdminPassword`)
3. **Pool MariaDB** créé. **Erreur fatale si la DB est indisponible** — l'authentification ne peut pas fonctionner sans DB (revirement partiel de la story 1.2 qui démarrait en mode dégradé).
4. **Migrations** appliquées via `kesh_db::MIGRATOR.run(&pool)`. Cela inclut automatiquement toutes les migrations du crate `kesh-db`.
5. **Bootstrap admin** (`ensure_admin_user`) : si la table `users` est vide, un compte admin est créé à partir de `KESH_ADMIN_USERNAME` / `KESH_ADMIN_PASSWORD`. Idempotent, tolérant aux races (voir Dev Notes story 1.5).
6. **Serveur** bind sur `{KESH_HOST}:{KESH_PORT}` et sert les routes.

Après démarrage, le healthcheck `/health` continue de retourner 503 en cas
de perte de connexion DB — seule la phase de démarrage est stricte.

## API

### `POST /api/v1/auth/login`

```json
// Request
{ "username": "admin", "password": "changeme" }

// Response 200 (extrait)
{
  "accessToken": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9...",
  "expiresIn": 900
}
```

Le jeton de renouvellement n'est pas dans le corps : il est posé dans le cookie
`HttpOnly` `kesh_refresh_token` (en-tête `Set-Cookie`, `Path=/api/v1/auth`). Il en
va de même pour `refresh`, `PUT /auth/password` et `POST /setup/admin`. Un client
hors navigateur le lit dans cet en-tête et le renvoie par `Cookie:` ou dans le
corps de `refresh` et de `logout` (`refreshToken`).

Erreurs :
- `400 VALIDATION_ERROR` — username/password vide
- `401 INVALID_CREDENTIALS` — user inconnu, mot de passe incorrect, ou compte inactif (même code par design anti-enumeration)

### `POST /api/v1/auth/refresh`

```json
// Request
{ "refreshToken": "0a0f5c91-..." }

// Response 200 (extrait)
{
  "accessToken": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9...",
  "expiresIn": 900
}
```

Le jeton se lit d'abord dans le cookie `kesh_refresh_token`, à défaut dans le
corps. Token rotation : l'ancien refresh token est révoqué (`revoked_reason = "rotation"`),
un nouveau est émis, dans le cookie seulement. Si un token déjà révoqué par rotation est re-présenté →
détection de vol → mass revoke de toutes les sessions de l'utilisateur.

Erreurs : `401 INVALID_REFRESH_TOKEN` (code unique, anti-enumeration — couvre
token inconnu, expiré, révoqué, ou utilisateur inactif).

### `PUT /api/v1/auth/password` (protégé)

```json
// Request (nécessite Bearer JWT)
{ "currentPassword": "old-pass", "newPassword": "new-12-chars-min" }

// Response 200 (extrait ; le jeton de renouvellement neuf est dans le cookie)
{
  "accessToken": "...",
  "expiresIn": 900
}
```

Change le mot de passe de l'utilisateur authentifié. Révoque tous les refresh
tokens existants (`revoked_reason = "password_change"`), émet une nouvelle paire.
Validation : nouveau mot de passe d'au moins la longueur réglée (`KESH_PASSWORD_MIN_LENGTH`, 12 par défaut) en caractères Unicode, non vide, non whitespace-only.

Erreurs :
- `400 VALIDATION_ERROR` — nouveau mot de passe trop court
- `401 INVALID_CREDENTIALS` — ancien mot de passe incorrect

### `POST /api/v1/auth/logout`

```json
// Request
{ "refreshToken": "0a0f5c91-..." }
```

Réponse : `204 No Content` **dans tous les cas** (idempotent). N'exige pas
de JWT valide — un client avec un access token expiré doit pouvoir
invalider sa session.

### `GET /health`

Route publique. Réponse (mêmes champs dans les deux cas) :
- `200 { "status": "ok", "db": true, "version", "forgotPasswordEnabled", "passwordMinLength", "rememberDeviceEnabled", "smtpConfigured" }` — DB joignable ; `rememberDeviceEnabled` dit si la fonction « rester connecté » est activée (`false` aussi si le réglage est illisible alors que la base répond)
- `503 { "status": "degraded", "db": false, "version", "forgotPasswordEnabled", "passwordMinLength", "rememberDeviceEnabled", "smtpConfigured" }` — DB perdue après démarrage ; `rememberDeviceEnabled` vaut `false`

`passwordMinLength` : entier de 8 à 128, la longueur minimale réglée par `KESH_PASSWORD_MIN_LENGTH` (défaut 12) ; les écrans de mot de passe la lisent ici.

## Authentification — flux

- **Access token** : JWT HS256, `sub` (user_id String), `role`, `company_id`, `iat`, `exp`, et — jeton de session, depuis la 0.17.3 — `idle_exp`, l'échéance d'inactivité de la session (copie de `refresh_tokens.expires_at`), contrôlée par le middleware **sans tolérance**. Durée 15 min par défaut. `leeway = 60s` au decode (sur `exp` seulement) pour absorber le clock drift NTP.
- **Refresh token** : UUID v4 opaque ; **seule son empreinte** (SHA-256 tronqué, mis en forme dans la colonne `token` — depuis la 0.17.4, #890) est persistée en base (`refresh_tokens`). Sa ligne porte l'**échéance d'inactivité** de la session, réglée en base (60 min par défaut, `_kesh_installation_settings`), prolongée par le battement `POST /api/v1/auth/activity` ; **le renouvellement ne la prolonge pas** (la ligne neuve la recopie). Token rotation à chaque refresh avec détection de vol, sauf rejeu dans les 30 s d'une rotation (grâce, deux onglets).
- **Middleware `require_auth`** : pattern Axum 0.8 `from_fn_with_state` qui décode le JWT et injecte un `CurrentUser { user_id, role }` dans les `Extensions` de la requête. Les handlers protégés le récupèrent via `Extension<CurrentUser>`.
- **Bootstrap admin** : au premier démarrage sur une DB vide, un compte `KESH_ADMIN_USERNAME` avec mot de passe `KESH_ADMIN_PASSWORD` est créé. Log explicite « CHANGEZ LE MOT DE PASSE ».

## Tests

```bash
# Tests unitaires + intégration (nécessite MariaDB pour les tests `#[sqlx::test]`)
DATABASE_URL='mysql://kesh:kesh_dev@127.0.0.1:3306/kesh?collation=utf8mb4_unicode_ci' cargo test -p kesh-api

# Tests E2E uniquement
DATABASE_URL='mysql://kesh:kesh_dev@127.0.0.1:3306/kesh?collation=utf8mb4_unicode_ci' cargo test -p kesh-api --test auth_e2e
```

Voir `crates/kesh-db/README.md` pour les prérequis DB (privilèges `CREATE DATABASE` nécessaires pour `#[sqlx::test]`) et la section « Flakiness connue » sur les tests workspace parallèles.

## Dettes techniques documentées

1. **`refresh_tokens.token` stocké en clair** — *corrigé en 0.17.4 (#890)* : la colonne ne porte plus que l'empreinte du jeton ; son nom et son commentaire SQL (`'UUID v4 opaque'`) ne changeront qu'à la prochaine migration de la table.
2. **`refresh_token_max_lifetime` non enforced** — la session ordinaire peut vivre indéfiniment si le client refresh régulièrement (une session « rester connecté » est bornée par son échéance absolue, 1 à 30 jours). Story future pour token families / absolute lifetime.
3. **Rate limiter in-memory** — reset au redémarrage, single-instance, HashMap non borné. Acceptable pour MVP 2-5 users.
4. **TOCTOU sur refresh concurrent** — deux refresh simultanés avec le même token peuvent émettre deux sessions. Fix via token families hors scope MVP.
5. **Migrations au démarrage** — `MIGRATOR.run()` seulement, la détection de version/rollback sophistiquée reste pour la story 8.2.
