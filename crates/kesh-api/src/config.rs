//! Configuration de l'application kesh-api.
//!
//! Chargée depuis les variables d'environnement (via `dotenvy`) au démarrage.
//! Les secrets (`jwt_secret`, `database_url`, `admin_password`) sont masqués
//! dans `Debug` pour éviter toute fuite via les logs `tracing`.

use std::time::Duration;

use chrono::TimeDelta;
use ipnet::IpNet;

use crate::mcp::reseau::analyser_reseau;

/// Erreurs de chargement de la configuration.
#[derive(Debug)]
pub enum ConfigError {
    /// Variable d'environnement obligatoire manquante.
    MissingVar(String),
    /// `KESH_JWT_SECRET` présent mais trop court (< 32 bytes).
    WeakJwtSecret { actual_bytes: usize },
    /// `KESH_ADMIN_PASSWORD` vide ou composé uniquement de whitespace.
    /// Refus explicite — un mot de passe vide permettrait un login avec
    /// une string vide, ce qui est catastrophique.
    EmptyAdminPassword,
    /// `KESH_TEST_MODE=true` combiné avec un bind non-loopback — refus
    /// explicite pour éviter d'exposer `/api/v1/_test/*` en staging/prod
    /// (Story 6.4 garde-fou sécurité). Acceptés : `127.0.0.1`, `::1`,
    /// `localhost`. **`0.0.0.0` est explicitement rejeté** car en Docker
    /// `-p 80:80` avec bind interne `0.0.0.0` expose la route au
    /// réseau hôte (cf. décision pass 2 / N3).
    TestModeWithPublicBind { host: String },
    /// `KESH_TEST_MODE` présent mais pas `"true"` / `"1"` / vide (code
    /// review P7). Au lieu du warn + défaut `false` silencieux, on refuse
    /// explicitement pour éviter qu'un opérateur ayant tapé `"True"` ou
    /// `"yes"` croie test_mode activé alors que l'endpoint est 404.
    InvalidTestModeValue { got: String },
    /// `KESH_JWT_SECRET` est un placeholder : il contient `change-me` (défaut
    /// de garde de `docker-compose.yml`), `GENERATE_ME` (placeholder
    /// `<GENERATE_ME: …>` de `.env.example`), ou est de la forme `<…>`
    /// (gabarits du manuel) — cf. [`is_template_placeholder`]. Story 10-1,
    /// étendu par la Story 15-11a (#557) : refus fail-fast pour empêcher un
    /// boot sur un secret publié. **Display ne loggue jamais la valeur** —
    /// fuite via `tracing::error!`.
    InsecureJwtSecret,
    /// `KESH_ADMIN_PASSWORD` est un placeholder : il vaut `changeme`
    /// (case-insensitive après trim), contient `GENERATE_ME` (placeholder de la
    /// ligne commentée `#KESH_ADMIN_PASSWORD=` de `.env.example`) ou est de la
    /// forme `<…>` (gabarits du manuel). Story 10-1, étendu par la Story 15-11a
    /// (#557). **Display ne loggue jamais la valeur**.
    InsecureAdminPassword,
    /// `KESH_ADMIN_PASSWORD` trop court (< 12 caractères après trim).
    /// Story 10-1 : minimum OWASP / NIST SP 800-63B. **Display loggue
    /// uniquement le count, jamais la valeur**.
    WeakAdminPassword { actual_chars: usize },
    /// v0.1.3 hotfix (Issue #136) — `KESH_COOKIE_SECURE` présent mais pas
    /// `"true"` / `"1"` / `"false"` / `"0"`. Pattern strict identique à
    /// `KESH_TEST_MODE` pour éviter ambiguïté (`"True"`, `"yes"`, `"on"`...).
    InvalidCookieSecureValue { got: String },
    /// Story 17-4b — var booléenne stricte (`KESH_SMTP_TLS`,
    /// `KESH_FEATURE_FORGOT_PASSWORD`) présente mais pas
    /// `"true"`/`"1"`/`"false"`/`"0"`/vide. Pattern strict identique à
    /// `KESH_COOKIE_SECURE` — refus explicite pour éviter qu'un `"True"`/`"yes"`
    /// soit silencieusement interprété comme `false`.
    InvalidBoolValue { var: String, got: String },
    /// Story 17-4b (DC7) — `KESH_FEATURE_FORGOT_PASSWORD=true` mais la config
    /// SMTP/recovery est incomplète : une ou plusieurs vars requises
    /// (`KESH_SMTP_HOST`, `KESH_SMTP_USER`, `KESH_SMTP_PASSWORD`,
    /// `KESH_SMTP_FROM`, `KESH_PUBLIC_BASE_URL`) sont absentes/vides, **ou**
    /// `KESH_SMTP_FROM` n'est pas un email valide. Fail-fast au boot : si le
    /// recovery par email est activé, il DOIT être pleinement configuré (sinon
    /// l'instance démarrerait avec un recovery silencieusement cassé). `detail`
    /// liste ce qui manque — **ne loggue jamais le mot de passe SMTP**.
    IncompleteSmtpConfig { detail: String },
    /// Story 38-12a (socle S1) — une variable d'API de prestataire
    /// (`KESH_PAYPAL_<n>_…`, `KESH_PAYPAL_BASE_URL`, `KESH_PAYPAL_PARALLEL`) est
    /// refusée : série partielle, libellé en double, numéro hors `1..=9`, valeur
    /// de gabarit, URL hors de la règle, parallélisme illisible
    /// ([`crate::provider_env::read`]). **Display nomme la variable, jamais sa
    /// valeur.**
    InvalidProviderVar { var: String, reason: &'static str },
    /// `KESH_TRUSTED_PROXIES` (#173) porte une entrée fausse : ni adresse ni
    /// réseau, entrée vide, réseau aux bits d'hôte posés, ou réseau de toutes les
    /// adresses. Ignorée, elle laisserait croire que le réglage agit.
    InvalidTrustedProxies { entry: String, reason: String },
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::MissingVar(var) => {
                write!(f, "Variable d'environnement manquante: {}", var)
            }
            ConfigError::WeakJwtSecret { actual_bytes } => {
                write!(
                    f,
                    "KESH_JWT_SECRET trop court : {} bytes, minimum 32. \
                     Générer un secret via : openssl rand -hex 32",
                    actual_bytes
                )
            }
            ConfigError::EmptyAdminPassword => {
                write!(
                    f,
                    "KESH_ADMIN_PASSWORD est vide ou composé uniquement de whitespace — \
                     un mot de passe non-trivial est obligatoire, même en dev."
                )
            }
            ConfigError::TestModeWithPublicBind { host } => {
                write!(
                    f,
                    "KESH_TEST_MODE=true incompatible avec KESH_HOST='{}' — \
                     l'endpoint /api/v1/_test/* ne doit jamais être exposé \
                     publiquement. Utiliser KESH_HOST=127.0.0.1 (ou ::1, localhost). \
                     0.0.0.0 est rejeté (Docker -p expose au réseau hôte).",
                    host
                )
            }
            ConfigError::InvalidTestModeValue { got } => {
                write!(
                    f,
                    "KESH_TEST_MODE='{}' non reconnu — valeurs acceptées : \
                     'true', '1' (actif), ou vide/absente (inactif). \
                     'True', 'TRUE', 'yes', 'on', etc. sont explicitement refusés \
                     pour éviter les ambiguïtés de configuration.",
                    got
                )
            }
            ConfigError::InsecureJwtSecret => {
                write!(
                    f,
                    "KESH_JWT_SECRET contient un placeholder ('change-me', 'GENERATE_ME', \
                     ou valeur entre chevrons <…>). Générer un vrai secret via : \
                     openssl rand -hex 32"
                )
            }
            ConfigError::InsecureAdminPassword => {
                write!(
                    f,
                    "KESH_ADMIN_PASSWORD est un placeholder ('changeme', contient \
                     'GENERATE_ME' — sans égard à la casse —, ou valeur entre chevrons <…>). \
                     Choisir un vrai mot de passe (≥ 12 caractères), ou retirer la ligne \
                     de .env pour créer l'administrateur à l'écran /setup."
                )
            }
            ConfigError::WeakAdminPassword { actual_chars } => {
                write!(
                    f,
                    "KESH_ADMIN_PASSWORD trop court : {} chars, minimum 12.",
                    actual_chars
                )
            }
            ConfigError::InvalidCookieSecureValue { got } => {
                write!(
                    f,
                    "KESH_COOKIE_SECURE='{}' non reconnu — valeurs acceptées : \
                     'true'/'1' (cookies Secure activés, HTTPS requis client-side — défaut) \
                     ou 'false'/'0' (cookies sans Secure, HTTP-only LAN strict — \
                     ⚠️ cookies sniffables, ne jamais activer en prod Internet sans HTTPS).",
                    got
                )
            }
            ConfigError::InvalidBoolValue { var, got } => {
                write!(
                    f,
                    "{}='{}' non reconnu — valeurs acceptées : 'true'/'1' (actif), \
                     'false'/'0' (inactif), ou vide/absente (défaut). 'True', 'yes', \
                     'on', etc. sont refusés pour éviter les ambiguïtés.",
                    var, got
                )
            }
            ConfigError::InvalidProviderVar { var, reason } => {
                write!(f, "{var} refusée : {reason}.")
            }
            ConfigError::InvalidTrustedProxies { entry, reason } => {
                write!(
                    f,
                    "KESH_TRUSTED_PROXIES : entrée « {entry} » refusée : {reason}. Donner \
                     l'adresse du proxy (192.168.1.5), ou un réseau qui ne contient que des \
                     proxys (10.0.5.0/28), les entrées séparées par des virgules."
                )
            }
            ConfigError::IncompleteSmtpConfig { detail } => {
                write!(
                    f,
                    "KESH_FEATURE_FORGOT_PASSWORD=true mais la configuration SMTP/recovery \
                     est incomplète : {}. Renseigner toutes les vars (KESH_SMTP_HOST, \
                     KESH_SMTP_USER, KESH_SMTP_PASSWORD, KESH_SMTP_FROM, KESH_PUBLIC_BASE_URL) \
                     ou désactiver le recovery par email (KESH_FEATURE_FORGOT_PASSWORD=false ; \
                     le break-glass KESH_ADMIN_USERNAME/KESH_ADMIN_PASSWORD reste disponible).",
                    detail
                )
            }
        }
    }
}

impl std::error::Error for ConfigError {}

/// Configuration de l'application, construite une fois au démarrage.
///
/// Tous les champs secrets sont masqués par l'impl `Debug` manuelle.
#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub host: String,
    /// Story v011-5 : double-usage `KESH_ADMIN_USERNAME` (bootstrap déclaratif
    /// si DB vide, OU recovery break-glass si admin existe avec ce username +
    /// hash diff). **Optionnel** — var absente ou vide après trim → `None`.
    /// **Invariant garanti par `from_env`** : `Some(s) ⟹ !s.is_empty()`.
    pub admin_username: Option<String>,
    /// Story v011-5 : voir `admin_username`. **Optionnel** — var absente ou
    /// vide après trim → `None`. **Invariant garanti par `from_env`** :
    /// `Some(p) ⟹ !p.is_empty()`. Les validations sécu
    /// (`InsecureAdminPassword` — `changeme`, `GENERATE_ME`, forme `<…>` —,
    /// puis `WeakAdminPassword` < 12 chars) s'appliquent uniquement si
    /// `Some(non-empty)`.
    pub admin_password: Option<String>,
    pub db_connect_timeout: Duration,

    // --- Story 1.5 : authentification ---
    /// Clé secrète HS256 pour signer les JWT. ≥ 32 bytes, obligatoire.
    jwt_secret: String,
    /// Durée de vie d'un access token JWT (défaut 15 min).
    pub jwt_expiry: TimeDelta,
    /// Durée de vie du cookie de renouvellement (défaut 30 jours), reposé à
    /// chaque renouvellement. Story v0172-session (0.17.3) : la fin de session
    /// est fixée par la durée d'inactivité réglée dans l'interface
    /// (`_kesh_installation_settings`), non par une variable.
    pub refresh_token_max_lifetime: TimeDelta,

    // --- Story 1.6 : rate limiting ---
    /// Fenêtre de temps pour compter les tentatives de login échouées (défaut 15 min).
    pub rate_limit_window: TimeDelta,
    /// Nombre maximal de tentatives de login échouées par IP avant blocage (défaut 5).
    pub rate_limit_max_attempts: u32,
    /// Durée de blocage d'une IP après dépassement du seuil de rate limiting (défaut 30 min).
    pub rate_limit_block_duration: TimeDelta,

    // --- #173 : les essais derrière un proxy ---
    /// Les proxys dont Kesh croit l'en-tête `X-Forwarded-For`, pour les limites
    /// d'essais ([`crate::middleware::adresse_client`]). Lu depuis
    /// `KESH_TRUSTED_PROXIES` ; défaut vide : l'en-tête n'est jamais lu. Réseaux
    /// normalisés. Sans effet sur le serveur MCP, qui a son réglage par société.
    pub trusted_proxies: Vec<IpNet>,

    // --- Story 1.7 : politique de mot de passe ---
    /// Longueur minimale des mots de passe (défaut 12, borne [8, 128]).
    /// Appliquée à la création d'utilisateur, au changement et à la réinitialisation.
    pub password_min_length: u32,

    // --- Story 2.1 : internationalisation ---
    /// Locale de l'instance (défaut FrCh). Configure la langue des messages d'erreur API.
    pub locale: kesh_i18n::Locale,

    // --- Story 6.4 : fixtures E2E déterministes ---
    /// Mode test : active les endpoints `/api/v1/_test/*` (reset + seed DB).
    /// Lu depuis `KESH_TEST_MODE` (`"true"` / `"1"` → `true`). **Par défaut
    /// `false`** — les routes test n'existent pas dans `build_router` si
    /// `test_mode == false` (404 natif Axum). Incompatible avec un bind
    /// non-loopback (refuse le démarrage).
    pub test_mode: bool,

    // --- Story 8-1b : import bancaire CAMT.053 ---
    /// Taille max d'un fichier upload bank-import en **MiB binaires**
    /// (1 MiB = 1024² bytes). Appliqué via `axum::extract::DefaultBodyLimit::max`
    /// sur le sub-router bank-import (T6.10 + M3 validate Pass 2).
    /// Lu depuis `KESH_BANK_IMPORT_MAX_MB` ; défaut 10, borne [1, 100]
    /// (O4 validate Pass 3 — borne haute évite OOM côté `axum::body::Bytes`).
    pub bank_import_max_mib: u32,

    /// Story 17-3a (DC8) — plafond **en mémoire** du `.keshbackup` (export
    /// complet d'installation). Story 31-1a : l'archive s'écrit dans un
    /// temporaire qui reste en mémoire jusqu'à ce seuil et déborde au-delà
    /// dans un fichier anonyme de `KESH_ADMIN_BACKUP_DIR`, puis est diffusée.
    /// Lu depuis `KESH_ADMIN_EXPORT_INMEM_MB` ; défaut 50, borne [1, 2048]
    /// (borne haute évite l'OOM sur grosses installs).
    pub admin_export_inmem_mib: u32,

    /// Story 17-3c (DC5) — taille max d'un upload `.keshbackup` à l'**import**,
    /// en MiB binaires. Appliqué via `axum::extract::DefaultBodyLimit::max` sur
    /// la route `POST /api/v1/admin/full-import`. Lu depuis
    /// `KESH_ADMIN_IMPORT_MAX_MB` ; défaut [`DEFAULT_ADMIN_IMPORT_MAX_MIB`]
    /// (2048 depuis la Story 31-1a : la sauvegarde emporte les pièces), borne
    /// [1, 10240]. L'export prévient quand son archive le dépasse.
    pub admin_import_max_mib: u32,

    /// Story 17-3c (DC5) — dossier de la **sauvegarde de sécurité pré-import**
    /// (`.keshbackup` de l'état courant, pièces comprises, filet avant le
    /// restore destructeur) et, depuis la Story 31-1a, des **temporaires** de
    /// l'export (débordement) et de l'import (envoi reçu). Lu depuis
    /// `KESH_ADMIN_BACKUP_DIR` ; défaut [`DEFAULT_ADMIN_BACKUP_DIR`]
    /// (`/data/backup`), que les compose distribués montent sur `./backup`
    /// (Story 15-13b, #552 — l'ancien défaut `/tmp` mourait avec le
    /// conteneur). **Hors Docker**, poser la variable sur un dossier
    /// inscriptible : sinon la création du dossier échoue, et tout import et
    /// tout export sont refusés. Créé (en `0700`) s'il n'existe pas ; fichiers
    /// en `0600`. La purge des sauvegardes pré-import est à la charge de
    /// l'exploitant.
    pub admin_backup_dir: String,

    /// Story v0174-mise-a-jour (#847) — échappatoire de la **sauvegarde avant
    /// mise à jour** (`crate::pre_upgrade_backup`). Lu depuis
    /// `KESH_SKIP_PRE_UPGRADE_BACKUP` ; vide ou absente → `None` (la sauvegarde
    /// se fait). Elle ne vaut que si sa valeur est **exactement** la version du
    /// binaire (`CARGO_PKG_VERSION`) : oubliée dans le `.env`, elle s'éteint
    /// d'elle-même à la mise à jour suivante ; une autre valeur est ignorée, et
    /// le journal le dit.
    pub skip_pre_upgrade_backup: Option<String>,

    /// Story 12-5b (#194) — répertoire de stockage des **justificatifs**
    /// (copies des fichiers de factures importées, `{sha256hex}.{ext}`). Hors DB.
    /// Lu depuis `KESH_DOCUMENTS_DIR` ; défaut `/data/documents` (PAS `/tmp` :
    /// perte au redémarrage conteneur). À monter en volume persistant Docker.
    pub documents_dir: String,

    /// Story 12-5c (#194) — répertoire **inbox** scruté à l'import du répertoire
    /// de factures (`POST /api/v1/inbox-import`). Lu depuis `KESH_INBOX_DIR` ;
    /// défaut `/data/inbox` (volume persistant Docker). Les fichiers traités avec
    /// succès sont supprimés ; ceux en échec déplacés dans `<inbox>/failed/`.
    pub inbox_dir: String,
    /// Story 12-5c — taille max d'un fichier inbox (octets, stat avant lecture →
    /// anti-DoS mémoire). Lu depuis `KESH_INBOX_MAX_FILE_BYTES` ; défaut 25 Mo.
    pub inbox_max_file_bytes: u64,
    /// Story 12-5c — nombre max de fichiers traités par déclenchement d'import.
    /// Lu depuis `KESH_INBOX_MAX_FILES_PER_RUN` ; défaut 200.
    pub inbox_max_files_per_run: usize,
    /// Story 12-5c — nombre max de pages PDF rendues par fichier (câblé à
    /// `DecodeConfig.max_pages` 12-5b, anti-DoS pdfium). Lu depuis
    /// `KESH_INBOX_MAX_PDF_PAGES` ; défaut 20.
    pub inbox_max_pdf_pages: usize,

    // --- v0.1.3 hotfix (Issue #136) — cookies Secure flag override ---
    /// Émettre les cookies session (`kesh_access_token`, `kesh_refresh_token`)
    /// avec le flag `Secure` (requiert HTTPS côté client). **Défaut `true`**
    /// (sécurité maximale). Lu depuis `KESH_COOKIE_SECURE` (`"true"` / `"1"`
    /// → `true` ; `"false"` / `"0"` → `false`). Toute autre valeur fail-fast
    /// `ConfigError::InvalidCookieSecureValue`.
    ///
    /// **⚠️ Sécurité** : passer à `false` désactive la protection navigateur
    /// qui force HTTPS pour transmettre le cookie. Les cookies session
    /// deviennent sniffables sur tout réseau HTTP non-TLS (LAN privé compris).
    /// **Utiliser uniquement** pour les déploiements LAN strict HTTP-only
    /// (Docker dev local, NAS LAN privé sans reverse proxy HTTPS).
    /// **NE JAMAIS** activer en production exposée Internet sans HTTPS.
    ///
    /// L'alternative recommandée est de mettre HTTPS via reverse proxy
    /// (Traefik + Let's Encrypt, Caddy, nginx, Synology DSM intégré, ...).
    pub cookie_secure: bool,

    // --- Story 17-4b : recovery de mot de passe par email (SMTP) ---
    /// `KESH_SMTP_HOST` — hôte du serveur SMTP. Optionnel (None si recovery
    /// désactivé). **Invariant `from_env`** : `Some(s) ⟹ !s.is_empty()` (trim).
    pub smtp_host: Option<String>,
    /// `KESH_SMTP_PORT` — port SMTP. Défaut **587** (STARTTLS submission).
    /// Borne [1, 65535] (= `u16`, toute valeur non-nulle est valide).
    pub smtp_port: u16,
    /// `KESH_SMTP_USER` — utilisateur d'authentification SMTP. Optionnel.
    /// **Invariant `from_env`** : `Some(s) ⟹ !s.is_empty()`.
    pub smtp_user: Option<String>,
    /// `KESH_SMTP_PASSWORD` — secret d'authentification SMTP. **Champ privé,
    /// masqué dans `Debug`** (calque `jwt_secret`). Accès via
    /// [`Config::smtp_password`]. **Invariant `from_env`** : `Some ⟹ non vide`.
    smtp_password: Option<String>,
    /// `KESH_SMTP_FROM` — adresse expéditrice des emails. Optionnel ; si
    /// présent, validé comme email (`is_valid_email_simple`) au boot.
    pub smtp_from: Option<String>,
    /// `KESH_SMTP_TLS` — STARTTLS sur la connexion SMTP. **Défaut `true`**.
    /// Le `reset_url` contient le token brut → l'email transite en clair si
    /// SMTP non-TLS (la doc 17-4f recommande de garder `true`).
    pub smtp_tls: bool,
    /// `KESH_PUBLIC_BASE_URL` — base publique de l'URL du lien de reset
    /// (`{base}/reset-password?token=...`), consommée par 17-4c. Optionnel.
    /// **Invariant `from_env`** : `Some(s) ⟹ !s.is_empty()` (trim).
    pub public_base_url: Option<String>,
    /// `KESH_FEATURE_FORGOT_PASSWORD` — active le recovery self-service par
    /// email (DC7). **Défaut `false`**. Si `true`, la config SMTP complète est
    /// requise au boot (fail-fast [`ConfigError::IncompleteSmtpConfig`]). Si
    /// `false`, recovery = break-glass `KESH_ADMIN_USERNAME`/`KESH_ADMIN_PASSWORD` (#121).
    pub forgot_password_enabled: bool,
    /// Story 38-12a (socle S1) — identifiants des API de prestataires, lus par
    /// [`crate::provider_env`] ; secrets privés, masqués dans `Debug`.
    pub providers: crate::provider_env::ProvidersConfig,
}

// Debug personnalisé : masquer les secrets pour éviter toute fuite via logs
impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("database_url", &"***")
            .field("port", &self.port)
            .field("host", &self.host)
            .field("admin_username", &self.admin_username)
            .field(
                "admin_password",
                &self.admin_password.as_ref().map(|_| "***"),
            )
            .field("db_connect_timeout", &self.db_connect_timeout)
            .field("jwt_secret", &"***")
            .field("jwt_expiry", &self.jwt_expiry)
            .field(
                "refresh_token_max_lifetime",
                &self.refresh_token_max_lifetime,
            )
            .field("rate_limit_window", &self.rate_limit_window)
            .field("rate_limit_max_attempts", &self.rate_limit_max_attempts)
            .field("rate_limit_block_duration", &self.rate_limit_block_duration)
            .field("trusted_proxies", &self.trusted_proxies)
            .field("password_min_length", &self.password_min_length)
            .field("locale", &self.locale)
            .field("test_mode", &self.test_mode)
            .field("cookie_secure", &self.cookie_secure)
            .field("smtp_host", &self.smtp_host)
            .field("smtp_port", &self.smtp_port)
            .field("smtp_user", &self.smtp_user)
            .field("smtp_password", &self.smtp_password.as_ref().map(|_| "***"))
            .field("smtp_from", &self.smtp_from)
            .field("smtp_tls", &self.smtp_tls)
            .field("public_base_url", &self.public_base_url)
            .field("forgot_password_enabled", &self.forgot_password_enabled)
            .field("providers", &self.providers)
            .finish()
    }
}

impl Config {
    /// Accès aux bytes du secret JWT, point d'exposition unique.
    ///
    /// Utilisé par le middleware et les handlers auth — ne jamais
    /// exposer `jwt_secret` directement.
    pub fn jwt_secret_bytes(&self) -> &[u8] {
        self.jwt_secret.as_bytes()
    }

    /// Accès au secret SMTP (Story 17-4b), point d'exposition unique du champ
    /// privé `smtp_password`. Utilisé par `SmtpMailer` ; ne jamais exposer ni
    /// logger directement. `None` si `KESH_SMTP_PASSWORD` non configuré.
    pub fn smtp_password(&self) -> Option<&str> {
        self.smtp_password.as_deref()
    }

    /// La ligne de démarrage qui dit l'état de `KESH_TRUSTED_PROXIES`.
    pub fn ligne_des_proxys(&self) -> String {
        let declares: Vec<String> = self.trusted_proxies.iter().map(|r| r.to_string()).collect();
        let etat = if declares.is_empty() {
            "aucun".to_string()
        } else {
            declares.join(", ")
        };
        format!("Proxys de confiance : {etat}")
    }

    /// `true` si le transport SMTP est utilisable pour les e-mails métier
    /// (Story 20-3b1, décision #3 epic-20 — gate découplé du flag recovery
    /// `KESH_FEATURE_FORGOT_PASSWORD`) : les 4 vars `KESH_SMTP_HOST/USER/
    /// PASSWORD/FROM` sont présentes ET `KESH_SMTP_FROM` est une adresse
    /// valide (même validation `is_valid_email_simple` que le fail-fast
    /// recovery — le display-name reste injecté à l'envoi, jamais dans la
    /// var). `KESH_PUBLIC_BASE_URL` n'est PAS requis ici (spécifique au lien
    /// de reset). Exposé par `/health` (`smtpConfigured`) et vérifié par les
    /// endpoints d'envoi (412 sinon — un `NoopMailer` retournerait Ok et
    /// marquerait un envoi fantôme).
    pub fn smtp_configured(&self) -> bool {
        self.smtp_host.is_some()
            && self.smtp_user.is_some()
            && self.smtp_password.is_some()
            && self
                .smtp_from
                .as_deref()
                .is_some_and(crate::routes::contacts::is_valid_email_simple)
    }

    /// Constructeur pour les **tests d'intégration uniquement**.
    ///
    /// Permet de construire un `Config` directement sans passer par
    /// `from_env()`. À ne jamais utiliser en code de production.
    ///
    /// # Pourquoi `pub`
    ///
    /// Les tests d'intégration (`tests/*.rs`) ne peuvent pas accéder
    /// aux modules `#[cfg(test)]` internes du crate. Ce constructeur
    /// doit être `pub` pour être utilisable depuis `tests/auth_e2e.rs`,
    /// mais la docstring est explicite : **ne pas appeler depuis du
    /// code non-test**.
    ///
    /// # Validation
    ///
    /// Applique **les mêmes invariants** que `from_env()` :
    /// - `jwt_secret` ≥ 32 bytes
    /// - `jwt_expiry` strictement positif, ≤ 24 h
    /// - `refresh_token_max_lifetime` strictement positif, ≤ 365 jours
    /// - `admin_password` non vide
    ///
    /// Panique si un invariant est violé — c'est un constructeur de
    /// tests, la panique est le bon signal pour un setup de test
    /// incorrect.
    ///
    /// La durée d'inactivité de la session n'est pas un paramètre : elle vit en
    /// base (`_kesh_installation_settings`), réglée dans l'interface (0.17.3,
    /// C-v0172s-31 ; paramètre ignoré retiré à la 0.17.4, #896).
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub fn from_fields_for_test(
        database_url: String,
        admin_username: String,
        admin_password: String,
        jwt_secret: String,
        jwt_expiry: TimeDelta,
        refresh_token_max_lifetime: TimeDelta,
        rate_limit_window: TimeDelta,
        rate_limit_max_attempts: u32,
        rate_limit_block_duration: TimeDelta,
        password_min_length: u32,
    ) -> Self {
        assert!(
            jwt_secret.len() >= 32,
            "from_fields_for_test: jwt_secret must be ≥ 32 bytes (got {})",
            jwt_secret.len()
        );
        assert!(
            !admin_password.is_empty(),
            "from_fields_for_test: admin_password must not be empty"
        );
        assert!(
            jwt_expiry > TimeDelta::zero() && jwt_expiry <= TimeDelta::hours(24),
            "from_fields_for_test: jwt_expiry must be in (0, 24h], got {jwt_expiry}"
        );
        assert!(
            refresh_token_max_lifetime > TimeDelta::zero()
                && refresh_token_max_lifetime <= TimeDelta::days(365),
            "from_fields_for_test: refresh_token_max_lifetime must be in (0, 365d], got {refresh_token_max_lifetime}"
        );
        assert!(
            rate_limit_window > TimeDelta::zero() && rate_limit_window <= TimeDelta::hours(24),
            "from_fields_for_test: rate_limit_window must be in (0, 24h], got {rate_limit_window}"
        );
        assert!(
            (1..=100).contains(&rate_limit_max_attempts),
            "from_fields_for_test: rate_limit_max_attempts must be in [1, 100], got {rate_limit_max_attempts}"
        );
        assert!(
            rate_limit_block_duration > TimeDelta::zero()
                && rate_limit_block_duration <= TimeDelta::hours(24),
            "from_fields_for_test: rate_limit_block_duration must be in (0, 24h], got {rate_limit_block_duration}"
        );
        assert!(
            (8..=128).contains(&password_min_length),
            "from_fields_for_test: password_min_length must be in [8, 128], got {password_min_length}"
        );

        // Story v011-5 : `Config::admin_username`/`admin_password` sont
        // `Option<String>`. Le constructeur test wrap `Some(...)` après
        // l'assertion non-vide (cf. l.257) — la signature reste `String, String`
        // pour éviter la migration des 30 sites de tests d'intégration.
        Config {
            database_url,
            port: 80,
            host: "127.0.0.1".to_string(),
            admin_username: Some(admin_username),
            admin_password: Some(admin_password),
            db_connect_timeout: Duration::from_secs(10),
            jwt_secret,
            jwt_expiry,
            refresh_token_max_lifetime,
            rate_limit_window,
            rate_limit_max_attempts,
            rate_limit_block_duration,
            trusted_proxies: Vec::new(),
            password_min_length,
            locale: kesh_i18n::Locale::FrCh,
            test_mode: false,
            bank_import_max_mib: 10,
            admin_export_inmem_mib: 50,
            admin_import_max_mib: DEFAULT_ADMIN_IMPORT_MAX_MIB,
            admin_backup_dir: "/tmp".to_string(),
            skip_pre_upgrade_backup: None,
            documents_dir: "/tmp/kesh-documents-test".to_string(),
            inbox_dir: "/tmp/kesh-inbox-test".to_string(),
            inbox_max_file_bytes: 25 * 1024 * 1024,
            inbox_max_files_per_run: 200,
            inbox_max_pdf_pages: 20,
            cookie_secure: true,
            // Story 17-4b : recovery email désactivé par défaut en test (les
            // tests qui l'exercent muteront le champ ou utiliseront un Config
            // dédié). Défauts dans le corps → signature `from_fields_for_test`
            // inchangée, call-sites de test intacts.
            smtp_host: None,
            smtp_port: 587,
            smtp_user: None,
            smtp_password: None,
            smtp_from: None,
            smtp_tls: true,
            public_base_url: None,
            forgot_password_enabled: false,
            providers: crate::provider_env::ProvidersConfig::default(),
        }
    }

    /// Builder **test-only** : les identifiants d'API de prestataires (Story
    /// 38-12a, serveur simulé).
    #[doc(hidden)]
    pub fn with_providers(mut self, providers: crate::provider_env::ProvidersConfig) -> Self {
        self.providers = providers;
        self
    }

    /// Builder **test-only** (Story 66-1a, AC11) : une configuration SMTP complète, pour
    /// viser un faux serveur et porter l'utilisateur et le mot de passe que l'assainissement
    /// doit retirer (`from_fields_for_test` pose `smtp_password: None`).
    #[doc(hidden)]
    pub fn with_smtp_for_test(
        mut self,
        host: &str,
        port: u16,
        user: &str,
        password: &str,
        from: &str,
        tls: bool,
    ) -> Self {
        self.smtp_host = Some(host.to_string());
        self.smtp_port = port;
        self.smtp_user = Some(user.to_string());
        self.smtp_password = Some(password.to_string());
        self.smtp_from = Some(from.to_string());
        self.smtp_tls = tls;
        self
    }

    /// Retourne une copie avec la locale modifiée (builder pattern pour tests).
    pub fn with_locale(mut self, locale: kesh_i18n::Locale) -> Self {
        self.locale = locale;
        self
    }

    /// Builder **test-only** (cf. `#[doc(hidden)]`) pour activer
    /// `test_mode` sur un Config existant — utilisé par les tests
    /// d'intégration qui montent l'endpoint `/api/v1/_test/*`. Cf. Story
    /// 6.4 AC #6.
    ///
    /// **Panique** (code review P6) si `enabled == true` **et** `host`
    /// n'est pas loopback — miroir du garde-fou runtime `from_env`.
    /// Empêche qu'un caller de `from_fields_for_test` muté avec
    /// `host = "0.0.0.0"` active silencieusement `test_mode` en bypassant
    /// le check. La panic est intentionnelle et acceptable ici : le
    /// builder est `#[doc(hidden)]`, ne doit jamais être appelé depuis
    /// un chemin de production.
    #[doc(hidden)]
    pub fn with_test_mode(mut self, enabled: bool) -> Self {
        if enabled && !is_loopback_host(&self.host) {
            panic!(
                "with_test_mode(true) exige un bind loopback — host actuel: '{}' (interdit, cf. ConfigError::TestModeWithPublicBind)",
                self.host
            );
        }
        self.test_mode = enabled;
        self
    }

    /// Charge la configuration depuis les variables d'environnement.
    ///
    /// **Note isolation tests (Story 9-5-2)** : `dotenvy::dotenv()` n'est chargé
    /// qu'en mode non-test (`#[cfg(not(test))]`). En mode test, le module
    /// `#[cfg(test)] mod tests` ci-dessous gère l'environnement explicitement
    /// via `reset_env()` + `env::set_var(...)` per test ; recharger `.env`
    /// projet (qui peut contenir `KESH_HOST=0.0.0.0` + `KESH_TEST_MODE=true`)
    /// annulerait `reset_env()` et provoquerait des fails déterministes sur
    /// `ConfigError::TestModeWithPublicBind` (20/34 tests fail observé avant
    /// ce patch). Aucun test ne valide le comportement « lit `.env` » — tous
    /// set leurs vars explicitement.
    pub fn from_env() -> Result<Self, ConfigError> {
        #[cfg(not(test))]
        dotenvy::dotenv().ok();

        let database_url = env_nonempty("DATABASE_URL")
            .ok_or_else(|| ConfigError::MissingVar("DATABASE_URL".into()))?;

        // Story 15-13a (#551) : un mot de passe publié dans le dépôt, ou un
        // gabarit du manuel recopié, protège la base comme aucun mot de passe.
        // Avertir, jamais refuser (C-15-13-2) : la pile de dev et les tests
        // tournent sur `kesh_dev`.
        avertir_mot_de_passe_base(&database_url);

        let port = match env_nonempty("KESH_PORT") {
            Some(val) => match val.parse::<u16>() {
                Ok(0) => {
                    tracing::warn!("KESH_PORT=0 invalide, utilisation du port par défaut 80");
                    80
                }
                Ok(p) => p,
                Err(_) => {
                    tracing::warn!(
                        "KESH_PORT='{}' n'est pas un numéro de port valide, utilisation du port par défaut 80",
                        val
                    );
                    80
                }
            },
            None => 80,
        };

        // Défaut `127.0.0.1` (sécurité par défaut — Story 6.4 T7.6). Pour
        // un bind public en prod (reverse proxy en front), set explicitement
        // `KESH_HOST=0.0.0.0` dans `.env` ou docker-compose.prod.yml.
        let host = env_nonempty("KESH_HOST").unwrap_or_else(|| "127.0.0.1".into());

        // Story v011-5 — admin vars OPTIONNELLES (refactor AC #0).
        //
        // Comportement (lecture par `env_nonempty`, Story 15-11b) :
        // - Var absente OU vide après trim → `None`.
        // - Var renseignée non-vide → `Some(s)` trimée, validée sécu.
        //
        // Rationale : un opérateur qui set explicitement les vars s'engage à
        // respecter la politique sécu (longueur, pas "changeme"). Un opérateur
        // qui omet les vars délègue au flow self-service `/setup` (route web
        // au 1er boot sur DB vide). Cf. AC #0 / story v011-5.
        //
        // Préserve le trim (patch V1 — admin inloggable si username/password
        // trimmé côté client mais stocké brut côté DB).
        let admin_username: Option<String> = env_nonempty("KESH_ADMIN_USERNAME");

        let admin_password: Option<String> = env_nonempty("KESH_ADMIN_PASSWORD");

        // Validations sécu UNIQUEMENT si Some(non-empty) (l'invariant
        // « Some ⟹ !is_empty() » est garanti par `env_nonempty`).
        if let Some(ref p) = admin_password {
            // Story 10-1 T1.3 : refus fail-fast case-insensitive de "changeme".
            // Story 15-11a (#557) : et de tout placeholder du gabarit
            // (`GENERATE_ME`, forme `<…>`). AVANT le contrôle de longueur : un
            // placeholder court doit nommer le gabarit, pas « trop court ».
            if p.eq_ignore_ascii_case("changeme") || is_template_placeholder(p) {
                return Err(ConfigError::InsecureAdminPassword);
            }

            // Story 10-1 T1.4 : minimum 12 chars (OWASP / NIST SP 800-63B).
            // `.chars().count()` (pas `.len()`) pour Unicode correct.
            let admin_password_len = p.chars().count();
            if admin_password_len < 12 {
                return Err(ConfigError::WeakAdminPassword {
                    actual_chars: admin_password_len,
                });
            }
        }

        let db_connect_timeout = Duration::from_secs(10);

        // --- Story 1.5 : JWT ---

        // Story 15-11b : lu par `env_nonempty` — vide = absent (`MissingVar`),
        // et les espaces de tête et de fin ne font pas partie du secret.
        let jwt_secret = env_nonempty("KESH_JWT_SECRET")
            .ok_or_else(|| ConfigError::MissingVar("KESH_JWT_SECRET".into()))?;

        // Story 10-1 T1.5 : refus fail-fast si le secret contient le
        // placeholder `change-me` (défaut de garde de `docker-compose.yml`).
        // Code review Pass 1 ECH-4 : check **case-insensitive**, cohérent avec
        // le `eq_ignore_ascii_case("changeme")` du mot de passe admin ci-dessus.
        // Story 15-11a (#557) : et de tout placeholder du gabarit
        // (`GENERATE_ME`, forme `<…>`) — le secret `<GENERATE_ME: …>` de
        // `.env.example`, recopié tel quel, était accepté (35 caractères). Les
        // deux contrôles forment une seule condition, placée AVANT celui de la
        // longueur : un placeholder court nomme le gabarit, pas « trop court ».
        if jwt_secret.to_ascii_lowercase().contains("change-me")
            || is_template_placeholder(&jwt_secret)
        {
            return Err(ConfigError::InsecureJwtSecret);
        }

        if jwt_secret.len() < 32 {
            return Err(ConfigError::WeakJwtSecret {
                actual_bytes: jwt_secret.len(),
            });
        }

        // KESH_JWT_EXPIRY_MINUTES : optionnel, défaut 15, borne 1-1440
        let jwt_expiry_minutes = match env_nonempty("KESH_JWT_EXPIRY_MINUTES") {
            Some(val) => match val.parse::<i64>() {
                Ok(m) if (1..=1440).contains(&m) => m,
                Ok(m) => {
                    tracing::warn!(
                        "KESH_JWT_EXPIRY_MINUTES={} hors borne [1, 1440], utilisation du défaut 15",
                        m
                    );
                    15
                }
                Err(_) => {
                    tracing::warn!(
                        "KESH_JWT_EXPIRY_MINUTES='{}' invalide, utilisation du défaut 15",
                        val
                    );
                    15
                }
            },
            None => 15,
        };
        let jwt_expiry = TimeDelta::minutes(jwt_expiry_minutes);

        // KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS : optionnel, défaut 30, borne 1-365
        let refresh_token_days = match env_nonempty("KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS") {
            Some(val) => match val.parse::<i64>() {
                Ok(d) if (1..=365).contains(&d) => d,
                Ok(d) => {
                    tracing::warn!(
                        "KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS={} hors borne [1, 365], utilisation du défaut 30",
                        d
                    );
                    30
                }
                Err(_) => {
                    tracing::warn!(
                        "KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS='{}' invalide, utilisation du défaut 30",
                        val
                    );
                    30
                }
            },
            None => 30,
        };
        let refresh_token_max_lifetime = TimeDelta::days(refresh_token_days);

        // --- Story 1.6 : rate limiting ---
        //
        // Story v0172-session (0.17.3, C-v0172s-31) : l'ancienne variable de
        // durée d'inactivité n'est plus lue — ni lecture, ni avertissement ; la
        // durée se règle dans l'interface et vit en base
        // (`_kesh_installation_settings`).

        let rate_limit_window_minutes = match env_nonempty("KESH_RATE_LIMIT_WINDOW_MINUTES") {
            Some(val) => match val.parse::<i64>() {
                Ok(m) if (1..=1440).contains(&m) => m,
                Ok(m) => {
                    tracing::warn!(
                        "KESH_RATE_LIMIT_WINDOW_MINUTES={} hors borne [1, 1440], utilisation du défaut 15",
                        m
                    );
                    15
                }
                Err(_) => {
                    tracing::warn!(
                        "KESH_RATE_LIMIT_WINDOW_MINUTES='{}' invalide, utilisation du défaut 15",
                        val
                    );
                    15
                }
            },
            None => 15,
        };
        let rate_limit_window = TimeDelta::minutes(rate_limit_window_minutes);

        let rate_limit_max_attempts = match env_nonempty("KESH_RATE_LIMIT_MAX_ATTEMPTS") {
            Some(val) => match val.parse::<u32>() {
                Ok(n) if (1..=100).contains(&n) => n,
                Ok(n) => {
                    tracing::warn!(
                        "KESH_RATE_LIMIT_MAX_ATTEMPTS={} hors borne [1, 100], utilisation du défaut 5",
                        n
                    );
                    5
                }
                Err(_) => {
                    tracing::warn!(
                        "KESH_RATE_LIMIT_MAX_ATTEMPTS='{}' invalide, utilisation du défaut 5",
                        val
                    );
                    5
                }
            },
            None => 5,
        };

        let rate_limit_block_minutes = match env_nonempty("KESH_RATE_LIMIT_BLOCK_MINUTES") {
            Some(val) => match val.parse::<i64>() {
                Ok(m) if (1..=1440).contains(&m) => m,
                Ok(m) => {
                    tracing::warn!(
                        "KESH_RATE_LIMIT_BLOCK_MINUTES={} hors borne [1, 1440], utilisation du défaut 30",
                        m
                    );
                    30
                }
                Err(_) => {
                    tracing::warn!(
                        "KESH_RATE_LIMIT_BLOCK_MINUTES='{}' invalide, utilisation du défaut 30",
                        val
                    );
                    30
                }
            },
            None => 30,
        };
        let rate_limit_block_duration = TimeDelta::minutes(rate_limit_block_minutes);

        // --- #173 : les essais derrière un proxy ---
        let trusted_proxies = match env_nonempty("KESH_TRUSTED_PROXIES") {
            Some(val) => lire_proxys_de_confiance(&val)?,
            None => Vec::new(),
        };

        // --- Story 1.7 : politique de mot de passe ---
        let password_min_length = match env_nonempty("KESH_PASSWORD_MIN_LENGTH") {
            Some(val) => match val.parse::<u32>() {
                Ok(n) if (8..=128).contains(&n) => n,
                Ok(n) => {
                    tracing::warn!(
                        "KESH_PASSWORD_MIN_LENGTH={} hors borne [8, 128], utilisation du défaut 12",
                        n
                    );
                    12
                }
                Err(_) => {
                    tracing::warn!(
                        "KESH_PASSWORD_MIN_LENGTH='{}' invalide, utilisation du défaut 12",
                        val
                    );
                    12
                }
            },
            None => 12,
        };

        // --- Story 2.1 : internationalisation ---
        // Story 15-11a (revue P1, B1) — vide ou blanc = absente : les compose
        // transmettent `${KESH_LANG:-}`, la chaîne vide doit donner le défaut
        // `fr` sans l'avertissement « Locale '' non reconnue ».
        let locale_str = env_nonempty("KESH_LANG").unwrap_or_else(|| "fr".into());
        let locale = kesh_i18n::Locale::from(locale_str.as_str());
        tracing::info!("Locale instance : {}", locale);

        // --- Story 6.4 : mode test (endpoints /api/v1/_test/*) ---
        // Parsing strict (code review P7) : seules `"true"` et `"1"`
        // sont acceptées comme vérité (valeur trimée par `env_nonempty` :
        // `" true "` est accepté, Story 15-11b). Toute autre valeur non vide
        // (ex: `"True"`, `"yes"`) est rejetée avec une
        // erreur explicite — évite qu'un opérateur croie test_mode
        // actif alors que l'endpoint est 404.
        let test_mode = match env_nonempty("KESH_TEST_MODE") {
            Some(val) if val == "true" || val == "1" => true,
            Some(val) => return Err(ConfigError::InvalidTestModeValue { got: val }),
            None => false,
        };

        // Garde-fou sécurité (AC #6bis) : refus de démarrage si test_mode
        // actif avec un bind non-loopback. `0.0.0.0` explicitement rejeté.
        if test_mode && !is_loopback_host(&host) {
            return Err(ConfigError::TestModeWithPublicBind { host });
        }

        if test_mode {
            tracing::warn!(
                "KESH_TEST_MODE=true — /api/v1/_test/* sera exposé (DEV/CI ONLY, jamais en prod)"
            );
        }

        // KESH_BANK_IMPORT_MAX_MB : optionnel, défaut 10, borne [1, 100]
        // (Story 8-1b T6.10 + O4 validate Pass 3). Interprétation MiB
        // binaire (1 MiB = 1024² bytes), voir M3 validate Pass 2.
        let bank_import_max_mib = match env_nonempty("KESH_BANK_IMPORT_MAX_MB") {
            Some(val) => match val.parse::<u32>() {
                Ok(m) if (1..=100).contains(&m) => m,
                Ok(m) => {
                    tracing::warn!(
                        "KESH_BANK_IMPORT_MAX_MB={} hors borne [1, 100], utilisation du défaut 10",
                        m
                    );
                    10
                }
                Err(_) => {
                    tracing::warn!(
                        "KESH_BANK_IMPORT_MAX_MB='{}' invalide, utilisation du défaut 10",
                        val
                    );
                    10
                }
            },
            None => 10,
        };

        // Story 17-3a (DC8) — KESH_ADMIN_EXPORT_INMEM_MB : optionnel, défaut 50,
        // borne [1, 2048]. Au-delà du plafond, l'export `.keshbackup` déborde
        // dans un fichier anonyme de KESH_ADMIN_BACKUP_DIR (Story 31-1a), puis
        // est diffusé. Log WARN si > 500 (RAM à surveiller).
        let admin_export_inmem_mib = match env_nonempty("KESH_ADMIN_EXPORT_INMEM_MB") {
            Some(val) => match val.parse::<u32>() {
                Ok(m) if (1..=2048).contains(&m) => {
                    if m > 500 {
                        tracing::warn!(
                            "KESH_ADMIN_EXPORT_INMEM_MB={} > 500 MiB — assurez-vous d'avoir la RAM suffisante",
                            m
                        );
                    }
                    m
                }
                Ok(m) => {
                    tracing::warn!(
                        "KESH_ADMIN_EXPORT_INMEM_MB={} hors borne [1, 2048], utilisation du défaut 50",
                        m
                    );
                    50
                }
                Err(_) => {
                    tracing::warn!(
                        "KESH_ADMIN_EXPORT_INMEM_MB='{}' invalide, utilisation du défaut 50",
                        val
                    );
                    50
                }
            },
            None => 50,
        };

        // Story 17-3c (DC5) — KESH_ADMIN_IMPORT_MAX_MB : optionnel, défaut
        // DEFAULT_ADMIN_IMPORT_MAX_MIB (2048 depuis la Story 31-1a), borne
        // [1, 10240]. Plafond de l'upload `.keshbackup` à l'import
        // (DefaultBodyLimit). Pattern parse+borne+warn identique à bank-import.
        let admin_import_max_mib = match env_nonempty("KESH_ADMIN_IMPORT_MAX_MB") {
            Some(val) => match val.parse::<u32>() {
                Ok(m) if (1..=10240).contains(&m) => m,
                Ok(m) => {
                    tracing::warn!(
                        "KESH_ADMIN_IMPORT_MAX_MB={} hors borne [1, 10240], utilisation du défaut {}",
                        m,
                        DEFAULT_ADMIN_IMPORT_MAX_MIB
                    );
                    DEFAULT_ADMIN_IMPORT_MAX_MIB
                }
                Err(_) => {
                    tracing::warn!(
                        "KESH_ADMIN_IMPORT_MAX_MB='{}' invalide, utilisation du défaut {}",
                        val,
                        DEFAULT_ADMIN_IMPORT_MAX_MIB
                    );
                    DEFAULT_ADMIN_IMPORT_MAX_MIB
                }
            },
            None => DEFAULT_ADMIN_IMPORT_MAX_MIB,
        };

        // Story 17-3c (DC5) — KESH_ADMIN_BACKUP_DIR : dossier de la sauvegarde
        // de sécurité pré-import et, depuis la Story 31-1a, des temporaires de
        // l'export et de l'import. Défaut `DEFAULT_ADMIN_BACKUP_DIR`
        // (`/data/backup`, monté sur `./backup` par les compose distribués —
        // Story 15-13b, #552 ; hors Docker, poser la variable). Créé si absent
        // (au moment de l'import, pas au boot). Pas de borne (chemin arbitraire
        // opérateur). Story 15-11a (revue P1, B1/E-1) — vide ou blanc = absente :
        // les compose transmettent `${KESH_ADMIN_BACKUP_DIR:-}`, et un chemin vide
        // ferait écrire la sauvegarde dans le répertoire courant (`/app` dans
        // l'image) au lieu du défaut.
        let admin_backup_dir = env_nonempty("KESH_ADMIN_BACKUP_DIR")
            .unwrap_or_else(|| DEFAULT_ADMIN_BACKUP_DIR.to_string());

        // Story v0174-mise-a-jour (#847) — échappatoire de la sauvegarde avant
        // mise à jour : sans défaut, vide = absente (les compose transmettent
        // `${KESH_SKIP_PRE_UPGRADE_BACKUP:-}`). Sa valeur n'est comparée qu'au
        // démarrage, par `pre_upgrade_backup` (version exacte du binaire).
        let skip_pre_upgrade_backup = env_nonempty("KESH_SKIP_PRE_UPGRADE_BACKUP");

        // Story 12-5b (#194) — KESH_DOCUMENTS_DIR : stockage des justificatifs
        // importés. Défaut `/data/documents` (volume persistant Docker, PAS /tmp).
        let documents_dir =
            env_nonempty("KESH_DOCUMENTS_DIR").unwrap_or_else(|| "/data/documents".to_string());

        // Story 12-5c (#194) — KESH_INBOX_DIR : répertoire scruté à l'import.
        // Défaut `/data/inbox` (volume persistant Docker, PAS /tmp).
        let inbox_dir = env_nonempty("KESH_INBOX_DIR").unwrap_or_else(|| "/data/inbox".to_string());

        // KESH_INBOX_MAX_FILE_BYTES : optionnel, défaut 25 Mo, borne [1, 500] Mo.
        // Pattern parse+borne+warn (cf. KESH_BANK_IMPORT_MAX_MB). La borne haute
        // évite qu'un fichier multi-Go soit accepté (le check stat précède toute
        // lecture, mais le décodage image/pdfium charge ensuite en RAM).
        const INBOX_DEFAULT_MAX_FILE_BYTES: u64 = 25 * 1024 * 1024;
        let inbox_max_file_bytes = match env_nonempty("KESH_INBOX_MAX_FILE_BYTES") {
            Some(val) => match val.parse::<u64>() {
                Ok(n) if (1..=500 * 1024 * 1024).contains(&n) => n,
                Ok(n) => {
                    tracing::warn!(
                        "KESH_INBOX_MAX_FILE_BYTES={} hors borne [1, 524288000], défaut {}",
                        n,
                        INBOX_DEFAULT_MAX_FILE_BYTES
                    );
                    INBOX_DEFAULT_MAX_FILE_BYTES
                }
                Err(_) => {
                    tracing::warn!(
                        "KESH_INBOX_MAX_FILE_BYTES='{}' invalide, défaut {}",
                        val,
                        INBOX_DEFAULT_MAX_FILE_BYTES
                    );
                    INBOX_DEFAULT_MAX_FILE_BYTES
                }
            },
            None => INBOX_DEFAULT_MAX_FILE_BYTES,
        };

        // KESH_INBOX_MAX_FILES_PER_RUN : optionnel, défaut 200, borne [1, 10000].
        let inbox_max_files_per_run = match env_nonempty("KESH_INBOX_MAX_FILES_PER_RUN") {
            Some(val) => match val.parse::<usize>() {
                Ok(n) if (1..=10_000).contains(&n) => n,
                Ok(n) => {
                    tracing::warn!(
                        "KESH_INBOX_MAX_FILES_PER_RUN={} hors borne [1, 10000], défaut 200",
                        n
                    );
                    200
                }
                Err(_) => {
                    tracing::warn!(
                        "KESH_INBOX_MAX_FILES_PER_RUN='{}' invalide, défaut 200",
                        val
                    );
                    200
                }
            },
            None => 200,
        };

        // KESH_INBOX_MAX_PDF_PAGES : optionnel, défaut 20, borne [1, 500].
        // Câblé à DecodeConfig.max_pages (12-5b) côté service d'import.
        let inbox_max_pdf_pages = match env_nonempty("KESH_INBOX_MAX_PDF_PAGES") {
            Some(val) => match val.parse::<usize>() {
                Ok(n) if (1..=500).contains(&n) => n,
                Ok(n) => {
                    tracing::warn!(
                        "KESH_INBOX_MAX_PDF_PAGES={} hors borne [1, 500], défaut 20",
                        n
                    );
                    20
                }
                Err(_) => {
                    tracing::warn!("KESH_INBOX_MAX_PDF_PAGES='{}' invalide, défaut 20", val);
                    20
                }
            },
            None => 20,
        };

        // v0.1.3 hotfix (Issue #136) — KESH_COOKIE_SECURE override.
        // Parsing strict (cohérent KESH_TEST_MODE P7) : seules `"true"`/`"1"`/
        // `"false"`/`"0"` acceptées, après trim (`env_nonempty`, Story 15-11b :
        // `" true "` est accepté, vide ou blanc = absent). Toute autre valeur
        // (`"True"`, `"yes"`...) → fail-fast pour éviter qu'un opérateur croie avoir
        // désactivé Secure alors qu'il reste actif (= cookies sniffables
        // silencieusement OU UX broken silencieusement).
        let cookie_secure = match env_nonempty("KESH_COOKIE_SECURE") {
            Some(val) if val == "true" || val == "1" => true,
            Some(val) if val == "false" || val == "0" => false,
            Some(val) => return Err(ConfigError::InvalidCookieSecureValue { got: val }),
            None => true,
        };

        // Warning explicite au boot si Secure désactivé — l'opérateur doit voir
        // que les cookies session sont sniffables sur le LAN. Ne pas afficher
        // si Secure actif (régime nominal).
        if !cookie_secure {
            tracing::warn!(
                "KESH_COOKIE_SECURE=false — cookies session émis SANS le flag `Secure`. \
                 Acceptable uniquement pour déploiement HTTP-only LAN strict (e.g. domaine \
                 RFC 8375 `*.home.arpa`, NAS privé). NE JAMAIS activer en prod exposée \
                 Internet sans HTTPS — cookies sniffables sur tout réseau non-TLS."
            );
        }

        // Story 17-4b (DC7) — Recovery de mot de passe par email (SMTP).
        // Vars optionnelles tant que le feature est désactivé. Pattern
        // `env_nonempty` (trim + vide = absent) pour les strings.
        // Story 38-12a (socle S1) — identifiants des API de prestataires
        // (`KESH_PAYPAL_<n>_…`), validés sans condition : une série partielle
        // ou une URL refusée empêche le démarrage.
        let providers = crate::provider_env::ProvidersConfig::from_env()?;

        let smtp_host = env_nonempty("KESH_SMTP_HOST");
        let smtp_user = env_nonempty("KESH_SMTP_USER");
        let smtp_password = env_nonempty("KESH_SMTP_PASSWORD");
        let smtp_from = env_nonempty("KESH_SMTP_FROM");
        // Review 17-4b Pass 1 (P4-4 umbrella) — strip du slash final pour éviter
        // le double-slash `{base}//reset-password` côté 17-4c. Un base-url réduit
        // à "/" (ou "///") devient vide → None (re-filter après strip).
        let public_base_url = env_nonempty("KESH_PUBLIC_BASE_URL")
            .map(|s| s.trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty());

        // KESH_SMTP_PORT : int borné [1, 65535] (= u16), défaut 587 (STARTTLS
        // submission). Pattern parse+borne+warn (cf. KESH_ADMIN_EXPORT_INMEM_MB).
        // Valeur trimée par `env_nonempty` (Story 15-11b) : un espace dans
        // `.env` ne doit pas silencieusement retomber sur le défaut 587.
        let smtp_port: u16 = match env_nonempty("KESH_SMTP_PORT") {
            Some(val) => match val.parse::<u16>() {
                Ok(p) if p >= 1 => p,
                Ok(_) => {
                    tracing::warn!("KESH_SMTP_PORT=0 invalide, utilisation du défaut 587");
                    587
                }
                Err(_) => {
                    tracing::warn!(
                        "KESH_SMTP_PORT='{}' invalide, utilisation du défaut 587",
                        val
                    );
                    587
                }
            },
            None => 587,
        };

        // KESH_SMTP_TLS : strict bool, défaut true (STARTTLS).
        let smtp_tls = parse_strict_bool("KESH_SMTP_TLS", true)?;
        // KESH_FEATURE_FORGOT_PASSWORD : strict bool, défaut false (DC7).
        let forgot_password_enabled = parse_strict_bool("KESH_FEATURE_FORGOT_PASSWORD", false)?;

        // Fail-fast boot (DC7) : si le recovery par email est activé, la config
        // SMTP/recovery DOIT être complète. Sinon l'instance démarrerait avec un
        // recovery silencieusement cassé (oracle d'énumération côté 17-4c). Le
        // port a un défaut (toujours présent) ; on valide les 5 autres vars + le
        // format de smtp_from. NE LOGGUE JAMAIS le mot de passe SMTP.
        if forgot_password_enabled {
            let mut missing: Vec<&str> = Vec::new();
            if smtp_host.is_none() {
                missing.push("KESH_SMTP_HOST");
            }
            if smtp_user.is_none() {
                missing.push("KESH_SMTP_USER");
            }
            if smtp_password.is_none() {
                missing.push("KESH_SMTP_PASSWORD");
            }
            if smtp_from.is_none() {
                missing.push("KESH_SMTP_FROM");
            }
            if public_base_url.is_none() {
                missing.push("KESH_PUBLIC_BASE_URL");
            }
            if !missing.is_empty() {
                return Err(ConfigError::IncompleteSmtpConfig {
                    detail: format!("vars absentes/vides : {}", missing.join(", ")),
                });
            }
            // smtp_from présent ici (sinon déjà signalé manquant) → valider format.
            if let Some(ref from) = smtp_from
                && !crate::routes::contacts::is_valid_email_simple(from)
            {
                return Err(ConfigError::IncompleteSmtpConfig {
                    detail: "KESH_SMTP_FROM n'est pas un email valide (format attendu : \
                                 email@domaine.tld, sans display-name « Nom <email> »)"
                        .to_string(),
                });
            }
            // Review 17-4b Pass 1 — un `:` dans le host trahit un format
            // `host:port` copié d'une doc SMTP : le SNI rustls le refuserait
            // seulement au premier envoi (« domain isn't a valid DNS name »),
            // erreur cryptique non détectée au boot. Exception : IPv6 literal
            // (contient des `:` légitimes, utilisable en SMTP plaintext LAN).
            if let Some(ref host) = smtp_host
                && host.contains(':')
                && host.parse::<std::net::Ipv6Addr>().is_err()
            {
                return Err(ConfigError::IncompleteSmtpConfig {
                    detail: format!(
                        "KESH_SMTP_HOST='{}' contient un port — renseigner uniquement \
                             le nom d'hôte (le port va dans KESH_SMTP_PORT)",
                        host
                    ),
                });
            }
        }

        Ok(Config {
            database_url,
            port,
            host,
            admin_username,
            admin_password,
            db_connect_timeout,
            jwt_secret,
            jwt_expiry,
            refresh_token_max_lifetime,
            rate_limit_window,
            rate_limit_max_attempts,
            rate_limit_block_duration,
            trusted_proxies,
            password_min_length,
            locale,
            test_mode,
            bank_import_max_mib,
            admin_export_inmem_mib,
            admin_import_max_mib,
            admin_backup_dir,
            skip_pre_upgrade_backup,
            documents_dir,
            inbox_dir,
            inbox_max_file_bytes,
            inbox_max_files_per_run,
            inbox_max_pdf_pages,
            cookie_secure,
            smtp_host,
            smtp_port,
            smtp_user,
            smtp_password,
            smtp_from,
            smtp_tls,
            public_base_url,
            forgot_password_enabled,
            providers,
        })
    }
}

// =============================================================================
// Story v011-1 — Configuration des logs fichier (tracing-appender)
// =============================================================================
//
// `LogConfig` est volontairement **séparé** de `Config` : il est lu **avant**
// l'initialisation du subscriber tracing (cf. `main.rs`), alors que `Config`
// est validé après. Son parsing est **infaillible** (jamais de panic ni
// d'erreur fatale — tout est fallback) car une mauvaise valeur de log ne doit
// jamais empêcher le serveur de démarrer. Les messages de fallback sont
// **collectés** dans un `Vec<String>` retourné au caller, qui les rejoue via
// `tracing::warn!` une fois le subscriber installé (émettre `tracing::*` avant
// l'init les perdrait silencieusement).

/// Stratégie de rotation des fichiers de log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogRotation {
    Daily,
    Hourly,
    Never,
}

impl LogRotation {
    /// Parse case-insensitive avec fallback `Daily` sur valeur inconnue.
    fn parse(raw: &str, warnings: &mut Vec<String>) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "daily" => Self::Daily,
            "hourly" => Self::Hourly,
            "never" => Self::Never,
            other => {
                warnings.push(format!(
                    "KESH_LOG_FILE_ROTATION='{other}' invalide (attendu daily/hourly/never), fallback 'daily'"
                ));
                Self::Daily
            }
        }
    }
}

/// Format de sérialisation des entrées de log fichier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Pretty,
    Json,
}

impl LogFormat {
    /// Parse case-insensitive avec fallback `Pretty` sur valeur inconnue.
    fn parse(raw: &str, warnings: &mut Vec<String>) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "pretty" => Self::Pretty,
            "json" => Self::Json,
            other => {
                warnings.push(format!(
                    "KESH_LOG_FILE_FORMAT='{other}' invalide (attendu pretty/json), fallback 'pretty'"
                ));
                Self::Pretty
            }
        }
    }
}

/// Nombre de fichiers de log conservés par défaut (rotation).
const DEFAULT_LOG_MAX_FILES: usize = 7;

/// Story 31-1a (#503, AC12) — défaut de `KESH_ADMIN_IMPORT_MAX_MB`, en Mio :
/// 2048 (512 jusqu'à la 0.14.x) — une sauvegarde emporte désormais les pièces
/// du dossier des documents. Le relever exige de relever aussi la taille
/// admise par le proxy inverse (manuel d'administration).
pub const DEFAULT_ADMIN_IMPORT_MAX_MIB: u32 = 2048;

/// Story 15-13b (#552) — défaut de `KESH_ADMIN_BACKUP_DIR` : dossier de la
/// sauvegarde de sécurité prise avant chaque import d'installation, et depuis
/// la Story 31-1a des temporaires de l'export et de l'import. Les deux
/// compose distribués le montent sur `./backup` (le test `transmission` de
/// `configuration_transmise.rs` exige qu'une entrée de `MONTAGES` ait cette
/// cible) ; sa valeur est fixée par le test
/// `from_env_absent_backup_dir_takes_data_backup`. Publique pour ce lien.
pub const DEFAULT_ADMIN_BACKUP_DIR: &str = "/data/backup";

fn parse_max_files(raw: &str, warnings: &mut Vec<String>) -> usize {
    match raw.trim().parse::<usize>() {
        Ok(0) => {
            warnings.push(format!(
                "KESH_LOG_FILE_MAX_FILES=0 invalide, fallback {DEFAULT_LOG_MAX_FILES}"
            ));
            DEFAULT_LOG_MAX_FILES
        }
        Ok(n) => n,
        Err(_) => {
            warnings.push(format!(
                "KESH_LOG_FILE_MAX_FILES='{}' invalide, fallback {DEFAULT_LOG_MAX_FILES}",
                raw.trim()
            ));
            DEFAULT_LOG_MAX_FILES
        }
    }
}

/// Configuration des logs fichier (Story v011-1, Issue #119).
///
/// - `file_path == None` → logs fichier désactivés (stdout-only, comportement
///   identique à v0.1.0). Rétro-compatibilité totale.
/// - Toutes les valeurs invalides retombent sur un défaut sain avec un warning
///   collecté (cf. doc du module).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogConfig {
    /// Dossier, préfixe et suffixe du fichier de log (ex. `/var/log/kesh/kesh.log`) ;
    /// rotation `daily` ou `hourly` : le nom reçoit la date (`kesh.2026-11-27.log`) ;
    /// `never` : le nom reste tel quel ; sans suffixe, `/var/log/kesh/kesh` donne
    /// `kesh.2026-11-27`.
    /// `None` désactive la sortie fichier.
    pub file_path: Option<String>,
    pub rotation: LogRotation,
    pub max_files: usize,
    pub format: LogFormat,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            file_path: None,
            rotation: LogRotation::Daily,
            max_files: DEFAULT_LOG_MAX_FILES,
            format: LogFormat::Pretty,
        }
    }
}

impl LogConfig {
    /// Parsing pur depuis des valeurs déjà extraites de l'environnement.
    /// Testable sans toucher l'état global du process.
    ///
    /// Le trim et le filtre du vide de `file_path` sont **volontairement**
    /// redondants avec [`env_nonempty`] (Story 15-11b) : `from_env` ne passe
    /// que des valeurs non vides et trimées, mais les tests appellent
    /// `from_raw` directement avec des valeurs brutes (`Some("")`, `Some("  ")`),
    /// et la règle « vide = absent » doit tenir pour eux aussi. Ne pas retirer
    /// sans réécrire ces tests.
    fn from_raw(
        file_path: Option<String>,
        rotation: Option<String>,
        max_files: Option<String>,
        format: Option<String>,
    ) -> (LogConfig, Vec<String>) {
        let mut warnings = Vec::new();
        let file_path = file_path
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let rotation = rotation
            .map(|v| LogRotation::parse(&v, &mut warnings))
            .unwrap_or(LogRotation::Daily);
        let max_files = max_files
            .map(|v| parse_max_files(&v, &mut warnings))
            .unwrap_or(DEFAULT_LOG_MAX_FILES);
        let format = format
            .map(|v| LogFormat::parse(&v, &mut warnings))
            .unwrap_or(LogFormat::Pretty);
        (
            LogConfig {
                file_path,
                rotation,
                max_files,
                format,
            },
            warnings,
        )
    }

    /// Charge la config logging depuis l'environnement. **Infaillible** :
    /// retourne toujours une `LogConfig` valide + la liste des warnings de
    /// fallback à rejouer après l'init du subscriber.
    ///
    /// Précondition : `dotenvy::dotenv()` doit avoir été appelé en amont par
    /// `main.rs` pour que les vars d'un fichier `.env` soient visibles (cet
    /// appel précède `Config::from_env()` qui charge `.env` de son côté).
    pub fn from_env() -> (LogConfig, Vec<String>) {
        Self::from_raw(
            env_nonempty("KESH_LOG_FILE_PATH"),
            env_nonempty("KESH_LOG_FILE_ROTATION"),
            env_nonempty("KESH_LOG_FILE_MAX_FILES"),
            env_nonempty("KESH_LOG_FILE_FORMAT"),
        )
    }
}

/// **La seule fonction qui lit l'environnement** (Story 15-11b, C75) : tous
/// les lecteurs de production passent par elle, et le test
/// `configuration_transmise` (famille (L)) l'impose.
///
/// Contrat : une variable absente, vide ou faite d'espaces vaut `None` — une
/// ligne laissée vide dans `.env` (ou transmise vide par un compose en
/// `${NOM:-}`) produit le défaut du lecteur, comme une ligne absente. Sinon la
/// valeur est rendue **trimée** (espaces de tête et de fin retirés).
/// **Invariant** : `Some(s) ⟹ !s.is_empty()`.
///
/// Une valeur non-UTF-8 vaut `None`, précédée d'un avertissement émis par
/// `tracing` — perdu s'il précède l'installation de l'abonné (lecteurs du
/// journal fichier et du niveau de log, lus avant `init_tracing`).
pub fn env_nonempty(name: &str) -> Option<String> {
    match std::env::var_os(name)?.into_string() {
        Ok(v) => {
            let trimmed = v.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        }
        // Une var présente mais non-UTF-8 traitée silencieusement comme
        // absente produirait un message fail-fast trompeur (« var absente »).
        Err(_) => {
            tracing::warn!(
                "{} contient des octets non-UTF-8 — ignorée (traitée comme absente)",
                name
            );
            None
        }
    }
}

/// Lit la valeur de `KESH_TRUSTED_PROXIES` : des adresses ou des réseaux séparés par
/// des virgules, normalisés. La première entrée fausse refuse toute la liste.
fn lire_proxys_de_confiance(valeur: &str) -> Result<Vec<IpNet>, ConfigError> {
    valeur
        .split(',')
        .map(|entree| {
            let entree = entree.trim();
            lire_proxy(entree).map_err(|reason| ConfigError::InvalidTrustedProxies {
                entry: entree.to_string(),
                reason,
            })
        })
        .collect()
}

/// Un proxy de confiance, ou le motif du refus.
fn lire_proxy(entree: &str) -> Result<IpNet, String> {
    if entree.is_empty() {
        return Err("entrée vide, une virgule est de trop".into());
    }
    let Some(reseau) = analyser_reseau(entree) else {
        return Err(
            "ce n'est ni une adresse ni un réseau (un nom d'hôte, un port et une zone ne \
             conviennent pas)"
                .into(),
        );
    };
    // `/0` se juge après la normalisation (`::ffff:0:0/96` vaut toutes les IPv4) ; les
    // bits d'hôte sur l'entrée brute, car elle les effacerait d'un réseau mappé.
    if reseau.prefix_len() == 0 {
        return Err("ce réseau contient toutes les adresses".into());
    }
    if let Ok(brut) = entree.parse::<IpNet>()
        && brut.addr() != brut.network()
    {
        return Err(format!(
            "ce n'est pas l'adresse d'un réseau ; écrire {} pour cette seule adresse, ou {}/{} \
             pour tout le réseau",
            brut.addr().to_canonical(),
            reseau.network(),
            reseau.prefix_len()
        ));
    }
    Ok(reseau)
}

/// Mots de passe MariaDB que Kesh a lui-même **distribués comme défaut** d'une
/// installation (`docker-compose.yml` et `.env.example` jusqu'à la 0.12.1) :
/// publiés dans le dépôt, donc connus de tous. Liste fermée, comparaison
/// exacte et sensible à la casse. Story 15-13a (#551).
///
/// Angle mort assumé : d'autres littéraux du dépôt (`kesh_root` de la CI,
/// exemples du manuel hors Docker) n'y entrent pas — ils n'ont jamais été le
/// défaut d'une installation.
pub const MOTS_DE_PASSE_PUBLIES: &[&str] = &["kesh_dev", "kesh_dev_root"];

/// Avertissement émis quand le mot de passe de `DATABASE_URL` figure dans
/// [`MOTS_DE_PASSE_PUBLIES`]. Ne cite ni le mot de passe ni l'URL.
pub const AVERTISSEMENT_MOT_DE_PASSE_PUBLIE: &str = "Le mot de passe de DATABASE_URL est un mot de passe publié dans le dépôt Kesh (ancienne valeur par défaut) : acceptable pour le développement seulement. Le changer — manuel d'administration, § Passer à la 0.13.0 et § Changer un mot de passe MariaDB.";

/// Avertissement émis quand le mot de passe de `DATABASE_URL` est un
/// placeholder de gabarit (cf. [`is_template_placeholder`]). Distinct de
/// [`AVERTISSEMENT_MOT_DE_PASSE_PUBLIE`] : le remède n'est pas le même. Ne cite
/// ni le mot de passe ni l'URL.
pub const AVERTISSEMENT_MOT_DE_PASSE_GABARIT: &str = "Le mot de passe de DATABASE_URL est un placeholder de gabarit (par exemple une valeur entre chevrons <…> recopiée du manuel) : il protège la base comme un mot de passe publié. Le changer — manuel d'administration, § Changer un mot de passe MariaDB (ALTER USER d'abord, .env ensuite).";

/// Ce que le contrôle du mot de passe de `DATABASE_URL` reconnaît.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MotDePasseBase {
    /// Une entrée de [`MOTS_DE_PASSE_PUBLIES`].
    Publie,
    /// Un placeholder de gabarit ([`is_template_placeholder`]).
    Gabarit,
}

/// Qualifie le mot de passe de `database_url`.
///
/// L'URL est analysée par `url` ; [`url::Url::password`] rend la forme
/// **encodée**, décodée ici par `percent_decode_str` puis
/// `decode_utf8_lossy` — pas par `form_urlencoded` (qui lirait `+` comme un
/// espace), pas par `decode_utf8` (dont l'erreur sur `%FF` inviterait à faire
/// échouer le démarrage : une valeur non UTF-8 n'est ni publiée ni gabarit, et
/// sa forme décodée avec `U+FFFD` ne déclenche rien).
///
/// `None` pour une URL qui ne s'analyse pas (mot de passe contenant `/`, `?`
/// ou `#` non encodés : l'autorité est tronquée), sans mot de passe, ou au mot
/// de passe ni publié ni gabarit. Aucune des listes n'est entre chevrons : un
/// même mot de passe ne peut être les deux.
fn qualifier_mot_de_passe_base(database_url: &str) -> Option<MotDePasseBase> {
    let url = url::Url::parse(database_url).ok()?;
    let encode = url.password()?;
    let decode = percent_encoding::percent_decode_str(encode).decode_utf8_lossy();
    if MOTS_DE_PASSE_PUBLIES.contains(&decode.as_ref()) {
        Some(MotDePasseBase::Publie)
    } else if is_template_placeholder(&decode) {
        Some(MotDePasseBase::Gabarit)
    } else {
        None
    }
}

/// Émet au plus **un** `tracing::warn!` selon [`qualifier_mot_de_passe_base`].
/// N'empêche jamais le démarrage (AC 5 b de la Story 15-13a).
fn avertir_mot_de_passe_base(database_url: &str) {
    match qualifier_mot_de_passe_base(database_url) {
        Some(MotDePasseBase::Publie) => tracing::warn!("{}", AVERTISSEMENT_MOT_DE_PASSE_PUBLIE),
        Some(MotDePasseBase::Gabarit) => {
            tracing::warn!("{}", AVERTISSEMENT_MOT_DE_PASSE_GABARIT)
        }
        None => {}
    }
}

/// Numéro d'erreur MariaDB **1045** : *Access denied for user … (using
/// password: …)* — l'identifiant est refusé.
pub const MARIADB_ACCES_REFUSE: u16 = 1045;

/// Indice ajouté au message d'échec de connexion initiale quand MariaDB refuse
/// l'identifiant (1045). Ne cite ni `DATABASE_URL` ni son mot de passe.
pub const INDICE_ACCES_REFUSE: &str = "Indice : MariaDB refuse l'identifiant de DATABASE_URL. Avec docker-compose.yml : MARIADB_PASSWORD n'est lu qu'à la création de la base — changer sa valeur dans .env ne change pas le mot de passe enregistré (manuel d'administration, Passer à la 0.13.0).";

/// Extrait le numéro d'erreur MariaDB d'une erreur `sqlx`, s'il y en a un
/// (`Error::Database` d'origine MySQL/MariaDB). Story 15-13a (#551).
///
/// Séparée de [`indice_connexion`] parce que `MySqlDatabaseError` n'a pas de
/// constructeur public : seul un binaire réel (test `demarrage_mariadb`) peut
/// exercer l'extraction ; la décision, pure, se teste seule.
pub fn numero_erreur_mariadb(erreur: &sqlx::Error) -> Option<u16> {
    erreur
        .as_database_error()?
        .try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>()
        .map(|e| e.number())
}

/// Indice à joindre au message d'échec de connexion, selon le numéro d'erreur
/// MariaDB : [`INDICE_ACCES_REFUSE`] pour 1045, rien sinon (1044 — droits sur
/// la base —, 1049 — base absente —, erreur réseau). Pure.
pub fn indice_connexion(numero: Option<u16>) -> Option<&'static str> {
    (numero == Some(MARIADB_ACCES_REFUSE)).then_some(INDICE_ACCES_REFUSE)
}

/// Sous-chaînes (en minuscules) qui signalent un placeholder du gabarit
/// `.env.example` resté tel quel — comparées au texte passé par
/// `to_ascii_lowercase`. Story 15-11a (#557).
const TEMPLATE_PLACEHOLDERS: &[&str] = &["generate_me"];

/// Vrai si `value` est un placeholder de gabarit, non une vraie valeur :
/// elle contient une entrée de [`TEMPLATE_PLACEHOLDERS`] (sans égard à la
/// casse), **ou**, après trim, elle commence par `<` et finit par `>` — forme
/// de `<GENERATE_ME: …>` et des gabarits du manuel d'administration
/// (`<mot de passe fort, …>`, `<nouveau-mdp-12+>`…). Un secret engendré par
/// `openssl rand -hex`/`-base64` n'a jamais cette forme ; un `<` ou un `>` à
/// l'intérieur d'une valeur reste admis.
///
/// Le trim est local au contrôle : il ne présume pas de la lecture (depuis la
/// Story 15-11b, `env_nonempty` trime déjà les deux secrets), et `" <x> "` doit
/// être refusé quand même. Sert aux contrôles de
/// `KESH_JWT_SECRET` et de `KESH_ADMIN_PASSWORD` dans [`Config::from_env`],
/// et à l'avertissement sur le mot de passe de `DATABASE_URL`
/// ([`qualifier_mot_de_passe_base`], Story 15-13a).
pub(crate) fn is_template_placeholder(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    if TEMPLATE_PLACEHOLDERS.iter().any(|p| lower.contains(p)) {
        return true;
    }
    let trimmed = value.trim();
    trimmed.len() >= 2 && trimmed.starts_with('<') && trimmed.ends_with('>')
}

/// Story 17-4b — parse une var booléenne **stricte** (pattern `KESH_COOKIE_SECURE`).
/// `"true"`/`"1"` → `true` ; `"false"`/`"0"` → `false` ; vide/absente → `default` ;
/// toute autre valeur → `ConfigError::InvalidBoolValue` (refus fail-fast, évite
/// qu'un `"True"`/`"yes"` soit silencieusement interprété comme `false`).
fn parse_strict_bool(var: &str, default: bool) -> Result<bool, ConfigError> {
    // Lecture par `env_nonempty` (Story 15-11b) : valeur trimée — un espace
    // invisible dans un `.env` édité à la main (`KESH_SMTP_TLS=true `) ne doit
    // pas échouer le boot — et vide = absente.
    match env_nonempty(var).as_deref() {
        Some("true" | "1") => Ok(true),
        Some("false" | "0") => Ok(false),
        Some(other) => Err(ConfigError::InvalidBoolValue {
            var: var.to_string(),
            got: other.to_string(),
        }),
        None => Ok(default),
    }
}

/// Teste si le host est une adresse loopback stricte.
///
/// Accepte :
///
/// - `localhost` / `Localhost` / `LOCALHOST` / `localhost.` (case-insensitive + trailing dot FQDN, RFC 1035 hostname matching — code review pass 2 E5 pour compat Windows où `.env` et shell traitent les hostnames case-insensitive).
/// - Toute adresse qui parse via `IpAddr` et dont `is_loopback()` est vrai (127.0.0.0/8, ::1). Supporte les IPv6 bracketés (`[::1]`) et les zone IDs (`::1%eth0`).
///
/// **`0.0.0.0` est explicitement rejeté** car en Docker `-p 80:80`
/// avec bind interne `0.0.0.0` expose la route au réseau hôte.
/// `0.0.0.0` ne passe pas `is_loopback()` (c'est `is_unspecified()`).
///
/// **Note sur `localhost`** (code review P4) : accepter la chaîne littérale
/// `localhost` reste pragmatique pour les devs, mais une configuration
/// DNS / `/etc/hosts` compromise pourrait résoudre `localhost` vers une
/// IP non-loopback. Le risque est atténué par le fait que `KESH_TEST_MODE`
/// est gated par env-var (opt-in explicite).
fn is_loopback_host(host: &str) -> bool {
    // RFC 1035 : hostname matching case-insensitive. Trailing dot FQDN accepté.
    let normalized = host.strip_suffix('.').unwrap_or(host);
    if normalized.eq_ignore_ascii_case("localhost") {
        return true;
    }
    // Strip brackets IPv6 : `[::1]` → `::1`.
    let stripped = host
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(host);
    // Strip zone ID IPv6 link-local : `fe80::1%eth0` → `fe80::1`.
    let without_zone = stripped.split('%').next().unwrap_or(stripped);
    match without_zone.parse::<std::net::IpAddr>() {
        Ok(ip) => ip.is_loopback(),
        Err(_) => false,
    }
}

/// Helpers de construction de `Config` pour les tests unitaires.
///
/// Évite de passer par `Config::from_env()` (qui touche les variables
/// d'environnement globales) dans les tests qui n'ont pas besoin de
/// tester le chargement ENV lui-même.
#[cfg(test)]
pub(crate) mod test_helpers {
    use super::*;

    /// Construit un `Config` de test directement, sans passer par ENV.
    ///
    /// Valeurs par défaut raisonnables pour tests :
    /// - `jwt_secret` : 48 bytes constants
    /// - `jwt_expiry` : 15 min
    /// - `refresh_token_max_lifetime` : 30 jours
    pub fn make_test_config(admin_username: &str, admin_password: &str) -> Config {
        Config {
            database_url: "mysql://test:test@localhost:3306/test".to_string(),
            port: 80,
            host: "127.0.0.1".to_string(),
            // Story v011-5 : `Config::admin_username`/`admin_password` sont
            // `Option<String>`. Signature de `make_test_config` inchangée pour
            // ne pas migrer les call-sites tests existants — les callers
            // passent explicitement creds (AC #0 Pass 2 BH2-1).
            admin_username: Some(admin_username.to_string()),
            admin_password: Some(admin_password.to_string()),
            db_connect_timeout: Duration::from_secs(10),
            jwt_secret: "test-secret-32-bytes-minimum-test-secret-padding".to_string(),
            jwt_expiry: TimeDelta::minutes(15),
            refresh_token_max_lifetime: TimeDelta::days(30),
            rate_limit_window: TimeDelta::minutes(15),
            rate_limit_max_attempts: 5,
            rate_limit_block_duration: TimeDelta::minutes(30),
            trusted_proxies: Vec::new(),
            password_min_length: 12,
            locale: kesh_i18n::Locale::FrCh,
            test_mode: false,
            bank_import_max_mib: 10,
            admin_export_inmem_mib: 50,
            admin_import_max_mib: DEFAULT_ADMIN_IMPORT_MAX_MIB,
            admin_backup_dir: "/tmp".to_string(),
            skip_pre_upgrade_backup: None,
            documents_dir: "/tmp/kesh-documents-test".to_string(),
            inbox_dir: "/tmp/kesh-inbox-test".to_string(),
            inbox_max_file_bytes: 25 * 1024 * 1024,
            inbox_max_files_per_run: 200,
            inbox_max_pdf_pages: 20,
            cookie_secure: true,
            // Story 17-4b — recovery email off par défaut dans le helper test.
            smtp_host: None,
            smtp_port: 587,
            smtp_user: None,
            smtp_password: None,
            smtp_from: None,
            smtp_tls: true,
            public_base_url: None,
            forgot_password_enabled: false,
            providers: crate::provider_env::ProvidersConfig::default(),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::env;
    use std::sync::{Mutex, MutexGuard, OnceLock};

    /// Secret de test ≥ 32 bytes, utilisé dans tous les tests qui ont
    /// besoin d'un `KESH_JWT_SECRET` valide.
    const TEST_JWT_SECRET: &str = "test-secret-32-bytes-minimum-test-secret-padding";

    /// Mutex global pour sérialiser les tests qui touchent aux variables
    /// d'environnement. `cargo test` parallélise par défaut, et les env
    /// vars sont un état global process-wide : sans sérialisation, les
    /// tests se marchent dessus. On accepte un peu de poison safety :
    /// si un test panique en tenant le lock, on unwrap le poison et on
    /// continue (les tests suivants re-init l'état).
    ///
    /// Le garde rend **tout** l'environnement à son état d'avant quand il est
    /// relâché : `reset_env()` en efface une trentaine de variables, et sous
    /// `cargo test` (un seul processus, contrairement à nextest) les tests du
    /// même binaire qui tournent ensuite les liraient effacées — c'est ce que
    /// la CI de la 0.17.4 a constaté sur `pre_upgrade_backup::tests`, pour
    /// `DATABASE_URL` (Story 33-10, #925).
    ///
    /// ⚠️ **Ce qu'il ne couvre pas** : un `cargo test` local **parallèle** peut
    /// lire l'environnement pendant qu'un test le tient. Ni la CI
    /// (`--test-threads=1`) ni nextest (un processus par test) ne sont concernés.
    pub(super) fn env_lock() -> EnvGuard {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        let lock = LOCK
            .get_or_init(|| Mutex::new(()))
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        EnvGuard {
            environnement: env::vars_os().collect(),
            _lock: lock,
        }
    }

    /// Garde de [`env_lock`] : sérialise les tests d'environnement et restitue
    /// tout l'environnement au relâchement (avant le verrou, champ déclaré en
    /// dernier).
    pub(super) struct EnvGuard {
        environnement: Vec<(std::ffi::OsString, std::ffi::OsString)>,
        _lock: MutexGuard<'static, ()>,
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            // SAFETY: le verrou est encore tenu (le champ `_lock` est relâché
            // après ce corps).
            unsafe {
                for (nom, _) in env::vars_os() {
                    if !self.environnement.iter().any(|(n, _)| *n == nom) {
                        env::remove_var(nom);
                    }
                }
                for (nom, valeur) in &self.environnement {
                    if env::var_os(nom).as_ref() == Some(valeur) {
                        continue;
                    }
                    env::set_var(nom, valeur);
                }
            }
        }
    }

    /// Story 33-10 (#925) — le garde rend **tout** l'environnement : une `KESH_*` posée
    /// sous le garde disparaît, une variable effacée revient. Sous `cargo test` (un seul
    /// processus), ce qu'un test y laisserait, le suivant le lirait.
    #[test]
    fn env_lock_restitue_tout_l_environnement() {
        const SONDE: &str = "KESH_SONDE_ENV_LOCK_33_10";
        let chemin_avant = {
            let _g = env_lock();
            let chemin = env::var_os("PATH").expect("montage : PATH présent");
            // SAFETY: le verrou est tenu.
            unsafe {
                env::set_var(SONDE, "posée");
                env::remove_var("PATH");
            }
            assert!(env::var_os(SONDE).is_some(), "montage : la sonde est posée");
            chemin
        };
        let _g = env_lock();
        assert_eq!(env::var_os(SONDE), None, "la variable posée est retirée");
        assert_eq!(
            env::var_os("PATH"),
            Some(chemin_avant),
            "la variable effacée est rendue"
        );
    }

    /// #960 (point 4) — le garde rend aussi une variable `KESH_*`, pas seulement `PATH` :
    /// posée **hors** du garde (le verrou n'est pas réentrant), puis retirée sous un premier
    /// garde, elle revient au second. La sonde est retirée à la main à la fin : le garde,
    /// qui la croit de l'environnement d'origine, la rendrait encore.
    /// Limite écrite : sous `cargo test` à plusieurs fils, un autre test pourrait reprendre la
    /// sonde dans son instantané ; nextest et la CI (`--test-threads=1`) l'évitent.
    #[test]
    fn env_lock_restitue_une_variable_kesh_effacee() {
        const SONDE: &str = "KESH_SONDE_ENV_LOCK_94_7";
        // SAFETY: nom unique à ce test, que personne d'autre ne lit.
        unsafe { env::set_var(SONDE, "d'origine") };
        {
            let _g = env_lock();
            // SAFETY: le verrou est tenu.
            unsafe { env::remove_var(SONDE) };
            assert!(
                env::var_os(SONDE).is_none(),
                "montage : la sonde est effacée"
            );
        }
        let rendue = {
            let _g = env_lock();
            env::var_os(SONDE)
        };
        // SAFETY: même nom unique ; le verrou est relâché, personne d'autre ne lit la sonde.
        unsafe { env::remove_var(SONDE) };
        assert_eq!(
            rendue,
            Some("d'origine".into()),
            "la variable KESH_* effacée est rendue"
        );
    }

    /// Reset des variables d'environnement communes entre tests.
    pub(super) fn reset_env() {
        // SAFETY: caller must hold env_lock()
        unsafe {
            env::remove_var("DATABASE_URL");
            env::remove_var("KESH_PORT");
            env::remove_var("KESH_HOST");
            env::remove_var("KESH_ADMIN_USERNAME");
            env::remove_var("KESH_ADMIN_PASSWORD");
            env::remove_var("KESH_JWT_SECRET");
            env::remove_var("KESH_JWT_EXPIRY_MINUTES");
            env::remove_var("KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS");
            env::remove_var("KESH_RATE_LIMIT_WINDOW_MINUTES");
            env::remove_var("KESH_RATE_LIMIT_MAX_ATTEMPTS");
            env::remove_var("KESH_RATE_LIMIT_BLOCK_MINUTES");
            env::remove_var("KESH_TRUSTED_PROXIES");
            env::remove_var("KESH_PASSWORD_MIN_LENGTH");
            env::remove_var("KESH_TEST_MODE");
            // Code review Pass 1 ECH-6 : vars manquantes du reset.
            env::remove_var("KESH_BANK_IMPORT_MAX_MB");
            env::remove_var("KESH_LANG");
            // v0.1.3 hotfix Issue #136 — KESH_COOKIE_SECURE reset entre tests.
            env::remove_var("KESH_COOKIE_SECURE");
            // Story 17-4b — vars recovery/SMTP reset entre tests.
            env::remove_var("KESH_SMTP_HOST");
            env::remove_var("KESH_SMTP_PORT");
            env::remove_var("KESH_SMTP_USER");
            env::remove_var("KESH_SMTP_PASSWORD");
            env::remove_var("KESH_SMTP_FROM");
            env::remove_var("KESH_SMTP_TLS");
            env::remove_var("KESH_PUBLIC_BASE_URL");
            env::remove_var("KESH_FEATURE_FORGOT_PASSWORD");
            // Story 15-11a (revue P1) — variables du test « vide = défaut ».
            env::remove_var("KESH_ADMIN_EXPORT_INMEM_MB");
            env::remove_var("KESH_ADMIN_IMPORT_MAX_MB");
            env::remove_var("KESH_ADMIN_BACKUP_DIR");
            // Story 15-11b — variables des tests « valeur vide ».
            env::remove_var("KESH_DOCUMENTS_DIR");
            env::remove_var("KESH_INBOX_DIR");
            env::remove_var("KESH_LOG_FILE_PATH");
            env::remove_var("KESH_LOG_FILE_ROTATION");
            env::remove_var("KESH_LOG_FILE_MAX_FILES");
            env::remove_var("KESH_LOG_FILE_FORMAT");
        }
    }

    /// Story 15-11a (revue P1, B1/E-1) — les sept variables que les compose
    /// transmettent en `${NOM:-}` et dont la lecture ne traitait pas le vide
    /// comme une absence (chemin vide, ou avertissement « invalide »).
    const VIDE_EGALE_DEFAUT: [&str; 7] = [
        "KESH_ADMIN_BACKUP_DIR",
        "KESH_LANG",
        "KESH_PASSWORD_MIN_LENGTH",
        "KESH_BANK_IMPORT_MAX_MB",
        "KESH_ADMIN_EXPORT_INMEM_MB",
        "KESH_ADMIN_IMPORT_MAX_MB",
        "KESH_SMTP_PORT",
    ];

    /// Tampon partagé où un subscriber `tracing` local écrit ses lignes.
    #[derive(Clone, Default)]
    pub(crate) struct LogCapture(std::sync::Arc<Mutex<Vec<u8>>>);

    impl LogCapture {
        /// Joue `f` sous un subscriber local et rend son résultat avec le texte
        /// journalisé.
        pub(crate) fn pendant<T>(f: impl FnOnce() -> T) -> (T, String) {
            let capture = Self::default();
            let writer = capture.clone();
            let subscriber = tracing_subscriber::fmt()
                .with_writer(move || writer.clone())
                .with_ansi(false)
                .finish();
            let rendu = tracing::subscriber::with_default(subscriber, f);
            let logs = String::from_utf8_lossy(&capture.0.lock().unwrap()).into_owned();
            (rendu, logs)
        }
    }

    impl std::io::Write for LogCapture {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// Appelle `Config::from_env()` sous un subscriber local (jamais le global)
    /// et rend la config avec le texte de tous les événements émis, du niveau
    /// TRACE au niveau ERROR. Le caller tient `env_lock()`.
    fn from_env_with_logs() -> (Result<Config, ConfigError>, String) {
        let capture = LogCapture::default();
        let writer = capture.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(move || writer.clone())
            .with_ansi(false)
            .with_max_level(tracing::Level::TRACE)
            .finish();
        let result = tracing::subscriber::with_default(subscriber, Config::from_env);
        let logs = String::from_utf8_lossy(&capture.0.lock().unwrap()).into_owned();
        (result, logs)
    }

    /// Story 15-11a (revue P1, B1/E-1) — une variable transmise VIDE ou BLANCHE
    /// par les compose (`${NOM:-}`) prend le défaut du code, **sans**
    /// avertissement : `/data/backup` (et non un chemin vide, qui ferait écrire
    /// la sauvegarde pré-import dans le répertoire courant), `fr`, 12, 10, 50,
    /// 2048 (512 jusqu'à la Story 31-1a), 587.
    #[test]
    fn from_env_empty_or_blank_vars_take_code_default_silently() {
        for raw in ["", "   "] {
            let _guard = env_lock();
            reset_env();
            set_minimum_required();
            unsafe {
                env::set_var("KESH_HOST", "127.0.0.1");
                for var in VIDE_EGALE_DEFAUT {
                    env::set_var(var, raw);
                }
            }
            let (result, logs) = from_env_with_logs();
            let config = result.expect("Config should load");
            assert_eq!(
                config.admin_backup_dir, DEFAULT_ADMIN_BACKUP_DIR,
                "raw={raw:?}"
            );
            assert_eq!(config.locale, kesh_i18n::Locale::FrCh, "raw={raw:?}");
            assert_eq!(config.password_min_length, 12, "raw={raw:?}");
            assert_eq!(config.bank_import_max_mib, 10, "raw={raw:?}");
            assert_eq!(config.admin_export_inmem_mib, 50, "raw={raw:?}");
            assert_eq!(config.admin_import_max_mib, 2048, "raw={raw:?}");
            assert_eq!(config.smtp_port, 587, "raw={raw:?}");
            // Assertion de montage : la capture n'est pas muette (la ligne
            // « Locale instance » est toujours émise par `from_env`).
            assert!(
                logs.contains("Locale instance"),
                "capture des logs inopérante, got: {logs:?}"
            );
            for var in VIDE_EGALE_DEFAUT {
                assert!(
                    !logs.contains(var),
                    "{var} vide ({raw:?}) ne doit produire aucun message, got: {logs:?}"
                );
            }
            assert!(
                !logs.contains("non reconnue"),
                "KESH_LANG vide ne doit pas avertir, got: {logs:?}"
            );
            reset_env();
        }
    }

    /// Story 15-13b (#552) — `KESH_ADMIN_BACKUP_DIR` absente → `/data/backup`.
    /// Seul littéral voulu côté test : il fixe la valeur dont dépend la
    /// persistance de la sauvegarde (le montage `./backup:/data/backup` des
    /// compose). Le test précédent compare à la constante, qui ne se garde pas
    /// elle-même (mutation M15).
    #[test]
    fn from_env_absent_backup_dir_takes_data_backup() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_HOST", "127.0.0.1");
            env::remove_var("KESH_ADMIN_BACKUP_DIR");
        }
        let config = Config::from_env().expect("Config should load");
        assert_eq!(config.admin_backup_dir, "/data/backup");
        reset_env();
    }

    /// Témoin de la précédente : une valeur NON vide invalide garde son
    /// comportement — défaut ET avertissement « invalide » / « non reconnue ».
    #[test]
    fn from_env_non_empty_invalid_values_still_warn() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_HOST", "127.0.0.1");
            env::set_var("KESH_LANG", "xx");
            env::set_var("KESH_PASSWORD_MIN_LENGTH", "abc");
            env::set_var("KESH_BANK_IMPORT_MAX_MB", "abc");
            env::set_var("KESH_ADMIN_EXPORT_INMEM_MB", "abc");
            env::set_var("KESH_ADMIN_IMPORT_MAX_MB", "abc");
            env::set_var("KESH_SMTP_PORT", "abc");
        }
        let (result, logs) = from_env_with_logs();
        let config = result.expect("Config should load");
        assert_eq!(config.locale, kesh_i18n::Locale::FrCh);
        assert_eq!(config.password_min_length, 12);
        assert_eq!(config.smtp_port, 587);
        for var in [
            "KESH_PASSWORD_MIN_LENGTH",
            "KESH_BANK_IMPORT_MAX_MB",
            "KESH_ADMIN_EXPORT_INMEM_MB",
            "KESH_ADMIN_IMPORT_MAX_MB",
            "KESH_SMTP_PORT",
        ] {
            assert!(
                logs.contains(&format!("{var}='abc' invalide")),
                "{var} invalide doit avertir, got: {logs:?}"
            );
        }
        assert!(logs.contains("Locale 'xx' non reconnue"), "got: {logs:?}");
        reset_env();
    }

    // --- Story 15-11b (C75) : vide ou blanc = absent, valeur trimée, pour
    // TOUS les lecteurs. Chacun de ces tests était rouge avant `env_nonempty`
    // (sortie au Dev Agent Record de la fiche 15-11b).

    /// Prépare le minimum requis, pose `vars`, appelle `from_env` sous la
    /// capture locale. Le caller tient `env_lock()`.
    pub(super) fn from_env_with(vars: &[(&str, &str)]) -> (Result<Config, ConfigError>, String) {
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_HOST", "127.0.0.1");
            for (k, v) in vars {
                env::set_var(k, v);
            }
        }
        let out = from_env_with_logs();
        reset_env();
        out
    }

    /// `env_nonempty` : absente, vide, blanche → `None` ; valeur trimée.
    #[test]
    fn env_nonempty_contract() {
        const VAR: &str = "KESH_ADMIN_BACKUP_DIR";
        let _guard = env_lock();
        reset_env();
        assert_eq!(env_nonempty(VAR), None, "absente");
        for (raw, attendu) in [
            ("", None),
            ("   ", None),
            (" x ", Some("x")),
            ("x", Some("x")),
        ] {
            unsafe { env::set_var(VAR, raw) };
            assert_eq!(env_nonempty(VAR).as_deref(), attendu, "raw={raw:?}");
        }
        reset_env();
    }

    /// `env_nonempty` : une valeur non-UTF-8 vaut `None`, avec un avertissement.
    #[cfg(unix)]
    #[test]
    fn env_nonempty_non_utf8_is_none_with_warning() {
        use std::os::unix::ffi::OsStringExt;
        const VAR: &str = "KESH_ADMIN_BACKUP_DIR";
        let _guard = env_lock();
        reset_env();
        unsafe { env::set_var(VAR, std::ffi::OsString::from_vec(vec![b'a', 0xff])) };
        let (lu, logs) = LogCapture::pendant(|| env_nonempty(VAR));
        reset_env();
        assert_eq!(lu, None);
        assert!(
            logs.contains(VAR) && logs.contains("non-UTF-8"),
            "avertissement attendu : {logs:?}"
        );
    }

    #[test]
    fn from_env_empty_host_takes_loopback_default() {
        let _guard = env_lock();
        let (r, _) = from_env_with(&[("KESH_HOST", "")]);
        assert_eq!(r.expect("Config should load").host, "127.0.0.1");
    }

    #[test]
    fn from_env_empty_jwt_secret_is_missing() {
        let _guard = env_lock();
        let (r, _) = from_env_with(&[("KESH_JWT_SECRET", "")]);
        assert!(
            matches!(&r, Err(ConfigError::MissingVar(v)) if v == "KESH_JWT_SECRET"),
            "got {r:?}"
        );
    }

    #[test]
    fn from_env_empty_database_url_is_missing() {
        let _guard = env_lock();
        let (r, _) = from_env_with(&[("DATABASE_URL", "")]);
        assert!(
            matches!(&r, Err(ConfigError::MissingVar(v)) if v == "DATABASE_URL"),
            "got {r:?}"
        );
    }

    #[test]
    fn from_env_port_is_trimmed() {
        let _guard = env_lock();
        let (r, _) = from_env_with(&[("KESH_PORT", " 8080 ")]);
        assert_eq!(r.expect("Config should load").port, 8080);
    }

    #[test]
    fn from_env_empty_documents_and_inbox_dirs_take_defaults() {
        let _guard = env_lock();
        let (r, _) = from_env_with(&[("KESH_DOCUMENTS_DIR", ""), ("KESH_INBOX_DIR", "")]);
        let config = r.expect("Config should load");
        assert_eq!(config.documents_dir, "/data/documents");
        assert_eq!(config.inbox_dir, "/data/inbox");
    }

    /// Le trim d'une valeur NON blanche des numériques (que la 15-11a ne
    /// faisait pas) : lue, sans avertissement.
    #[test]
    fn from_env_numeric_values_are_trimmed_silently() {
        let _guard = env_lock();
        let (r, logs) = from_env_with(&[
            ("KESH_PASSWORD_MIN_LENGTH", " 14 "),
            ("KESH_SMTP_PORT", " 2525 "),
        ]);
        let config = r.expect("Config should load");
        assert_eq!(config.password_min_length, 14);
        assert_eq!(config.smtp_port, 2525);
        // Assertion de montage : la capture n'est pas muette.
        assert!(
            logs.contains("Locale instance"),
            "capture inopérante : {logs:?}"
        );
        for var in ["KESH_PASSWORD_MIN_LENGTH", "KESH_SMTP_PORT"] {
            assert!(!logs.contains(var), "{var} ne doit pas avertir : {logs:?}");
        }
    }

    /// Espaces seuls : défaut (cookie `Secure`, mode test inactif), au lieu
    /// du refus de démarrer.
    #[test]
    fn from_env_blank_strict_bools_take_defaults() {
        let _guard = env_lock();
        let (r, _) = from_env_with(&[("KESH_COOKIE_SECURE", "   "), ("KESH_TEST_MODE", "   ")]);
        let config = r.expect("blank is treated as absent");
        assert!(config.cookie_secure);
        assert!(!config.test_mode);
    }

    /// Revue P1 (B1) : les espaces de tête et de fin ne font pas partie du
    /// secret JWT — 31 caractères bordés d'un espace font 31 octets, et le
    /// démarrage est refusé (`WeakJwtSecret`), comme le disent le manuel et
    /// le CHANGELOG. Rouge si le secret est lu brut (mutation au Change Log
    /// de la fiche 15-11b).
    #[test]
    fn from_env_jwt_secret_blank_edges_do_not_count() {
        let _guard = env_lock();
        let corps = "a".repeat(31);
        for brut in [format!(" {corps}"), format!("{corps} ")] {
            assert_eq!(brut.len(), 32, "montage : 32 octets bruts");
            let (r, _) = from_env_with(&[("KESH_JWT_SECRET", brut.as_str())]);
            assert!(
                matches!(r, Err(ConfigError::WeakJwtSecret { actual_bytes: 31 })),
                "brut={brut:?}, got {r:?}"
            );
        }
    }

    /// Revue P1 (B1) : `KESH_TEST_MODE=" true "` est accepté (valeur trimée),
    /// la garde loopback restant inchangée (`from_env_with` pose
    /// `KESH_HOST=127.0.0.1`). Rouge si la valeur est lue brute.
    #[test]
    fn from_env_test_mode_trimmed_true_is_accepted() {
        let _guard = env_lock();
        let (r, _) = from_env_with(&[("KESH_TEST_MODE", " true ")]);
        assert!(r.expect("\" true \" est accepté").test_mode);
    }

    /// Le journal fichier : une valeur vide vaut une absence, sans
    /// avertissement « invalide ».
    #[test]
    fn log_config_empty_values_take_defaults_silently() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("KESH_LOG_FILE_PATH", "");
            env::set_var("KESH_LOG_FILE_ROTATION", "");
            env::set_var("KESH_LOG_FILE_MAX_FILES", "");
            env::set_var("KESH_LOG_FILE_FORMAT", "");
        }
        let (config, warnings) = LogConfig::from_env();
        reset_env();
        assert_eq!(config.file_path, None);
        assert_eq!(config.rotation, LogRotation::Daily);
        assert_eq!(config.max_files, DEFAULT_LOG_MAX_FILES);
        assert_eq!(config.format, LogFormat::Pretty);
        assert!(
            warnings.is_empty(),
            "aucun avertissement attendu : {warnings:?}"
        );
    }

    fn set_minimum_required() {
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
            // Story 10-1 T1.2.1 : KESH_ADMIN_PASSWORD désormais obligatoire
            // (suppression du fallback `"changeme"` ligne 358 T1.2). Sans ce
            // set, les 24 tests appelant `set_minimum_required()` cassent par
            // `ConfigError::MissingVar("KESH_ADMIN_PASSWORD")`.
            env::set_var("KESH_ADMIN_PASSWORD", "valid-test-pw-12chars");
        }
    }

    // --- #173 : KESH_TRUSTED_PROXIES ---

    /// Les proxys que `from_env` lit de `valeur`, écrits en texte.
    fn proxys_lus(valeur: &str) -> Vec<String> {
        let _guard = env_lock();
        let (config, _) = from_env_with(&[("KESH_TRUSTED_PROXIES", valeur)]);
        let config = config.unwrap_or_else(|e| panic!("{valeur:?} : {e}"));
        config
            .trusted_proxies
            .iter()
            .map(|r| r.to_string())
            .collect()
    }

    #[test]
    fn proxys_de_confiance_absents_ou_vides_valent_aucun() {
        {
            let _guard = env_lock();
            let (config, _) = from_env_with(&[]);
            assert!(config.unwrap().trusted_proxies.is_empty(), "absente");
        }
        for valeur in ["", "   "] {
            assert!(proxys_lus(valeur).is_empty(), "{valeur:?}");
        }
    }

    #[test]
    fn proxys_de_confiance_adresses_et_reseaux() {
        assert_eq!(
            proxys_lus(" 192.168.1.5 ,172.18.0.0/16,2001:db8::1, 2001:db8:1::/48 "),
            [
                "192.168.1.5/32",
                "172.18.0.0/16",
                "2001:db8::1/128",
                "2001:db8:1::/48"
            ]
        );
    }

    #[test]
    fn proxys_de_confiance_ipv4_mappee_normalisee() {
        assert_eq!(
            proxys_lus("::ffff:172.18.0.1,::ffff:172.18.0.0/112"),
            ["172.18.0.1/32", "172.18.0.0/16"]
        );
    }

    /// Une ligne par cause ; le message nomme la variable et l'entrée.
    #[test]
    fn proxys_de_confiance_valeur_fausse_refuse_le_demarrage() {
        const NI_L_UN_NI_L_AUTRE: &str = "ce n'est ni une adresse ni un réseau";
        const VIDE: &str = "entrée vide";
        const TOUTES: &str = "ce réseau contient toutes les adresses";
        for (valeur, entree, motif) in [
            ("traefik", "traefik", NI_L_UN_NI_L_AUTRE),
            ("10.0.0.1:443", "10.0.0.1:443", NI_L_UN_NI_L_AUTRE),
            ("fe80::1%eth0", "fe80::1%eth0", NI_L_UN_NI_L_AUTRE),
            ("10.0.0.1,mandataire", "mandataire", NI_L_UN_NI_L_AUTRE),
            ("10.0.0.1,,10.0.0.2", "", VIDE),
            ("10.0.0.1,", "", VIDE),
            (
                "172.18.0.1/16",
                "172.18.0.1/16",
                "écrire 172.18.0.1 pour cette seule adresse, ou 172.18.0.0/16 pour tout le réseau",
            ),
            (
                "::ffff:172.18.0.1/112",
                "::ffff:172.18.0.1/112",
                "écrire 172.18.0.1 pour cette seule adresse, ou 172.18.0.0/16 pour tout le réseau",
            ),
            ("0.0.0.0/0", "0.0.0.0/0", TOUTES),
            ("::/0", "::/0", TOUTES),
            ("::ffff:0:0/96", "::ffff:0:0/96", TOUTES),
            ("10.0.0.1/0", "10.0.0.1/0", TOUTES),
        ] {
            let _guard = env_lock();
            let (lu, _) = from_env_with(&[("KESH_TRUSTED_PROXIES", valeur)]);
            let erreur = match lu {
                Ok(c) => panic!("{valeur:?} acceptée : {:?}", c.trusted_proxies),
                Err(e) => e,
            };
            assert!(
                matches!(&erreur, ConfigError::InvalidTrustedProxies { entry, .. } if entry == entree),
                "{valeur:?} : {erreur:?}"
            );
            let message = erreur.to_string();
            assert!(message.contains("KESH_TRUSTED_PROXIES"), "{message}");
            assert!(message.contains(&format!("« {entree} »")), "{message}");
            assert!(message.contains(motif), "{valeur:?} : {message}");
        }
    }

    #[test]
    fn la_ligne_de_demarrage_dit_les_proxys() {
        let mut config = test_helpers::make_test_config("admin", "valid-test-pw-12chars");
        assert_eq!(config.ligne_des_proxys(), "Proxys de confiance : aucun");
        config.trusted_proxies = lire_proxys_de_confiance("172.18.0.1, 10.0.0.0/24").unwrap();
        assert_eq!(
            config.ligne_des_proxys(),
            "Proxys de confiance : 172.18.0.1/32, 10.0.0.0/24"
        );
    }

    #[test]
    fn config_from_env_with_database_url() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        // Set explicite pour neutraliser un éventuel `.env` local qui porterait
        // `KESH_HOST=0.0.0.0` (dotenvy charge `.env` avant de lire les vars).
        // Story 6.4 T7.6 : le défaut Rust est désormais `127.0.0.1`.
        unsafe {
            env::set_var("KESH_HOST", "127.0.0.1");
        }

        let config = Config::from_env().expect("Config should load");
        assert_eq!(config.database_url, "mysql://test:test@localhost:3306/test");
        assert_eq!(config.port, 80);
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.jwt_expiry, TimeDelta::minutes(15));
        assert_eq!(config.refresh_token_max_lifetime, TimeDelta::days(30));
        assert!(!config.test_mode);
    }

    #[test]
    fn config_from_env_missing_database_url() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
        }

        let result = Config::from_env();
        assert!(result.is_err());
        match result.unwrap_err() {
            ConfigError::MissingVar(var) => assert_eq!(var, "DATABASE_URL"),
            other => panic!("expected MissingVar(DATABASE_URL), got {other:?}"),
        }
    }

    #[test]
    fn config_debug_hides_secrets() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://user:s3cret_pass@localhost/db");
            env::set_var("KESH_ADMIN_PASSWORD", "my_s3cret_admin");
            env::set_var("KESH_JWT_SECRET", "super-secret-jwt-key-32-bytes-minimum");
        }

        let config = Config::from_env().expect("Config should load");
        let debug_output = format!("{:?}", config);
        assert!(
            !debug_output.contains("s3cret_pass"),
            "DATABASE_URL leaked in debug"
        );
        assert!(
            !debug_output.contains("my_s3cret_admin"),
            "admin_password leaked in debug"
        );
        assert!(
            !debug_output.contains("super-secret-jwt-key"),
            "jwt_secret leaked in debug: {}",
            debug_output
        );
        assert!(debug_output.contains("***"), "secrets should be masked");
    }

    #[test]
    fn config_rejects_missing_jwt_secret() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            // Story 10-1 T1.2.2 : KESH_ADMIN_PASSWORD désormais obligatoire,
            // check ADMIN_PASSWORD intervient AVANT JWT_SECRET dans from_env().
            // Sans ce set, le test reçoit MissingVar(KESH_ADMIN_PASSWORD) au
            // lieu de MissingVar(KESH_JWT_SECRET) qu'il attend.
            env::set_var("KESH_ADMIN_PASSWORD", "valid-test-pw-12chars");
        }

        let result = Config::from_env();
        match result {
            Err(ConfigError::MissingVar(var)) => assert_eq!(var, "KESH_JWT_SECRET"),
            other => panic!("expected MissingVar(KESH_JWT_SECRET), got {other:?}"),
        }
    }

    #[test]
    fn config_rejects_weak_jwt_secret() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_JWT_SECRET", "too-short");
            // Story 10-1 T1.2.2 : ADMIN_PASSWORD check intervient avant
            // WeakJwtSecret check → set pour atteindre l'assertion attendue.
            env::set_var("KESH_ADMIN_PASSWORD", "valid-test-pw-12chars");
        }

        let result = Config::from_env();
        match result {
            Err(ConfigError::WeakJwtSecret { actual_bytes }) => {
                assert_eq!(actual_bytes, 9);
            }
            other => panic!("expected WeakJwtSecret, got {other:?}"),
        }
    }

    #[test]
    fn config_jwt_secret_bytes_matches_configured_value() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();

        let config = Config::from_env().expect("Config should load");
        assert_eq!(config.jwt_secret_bytes(), TEST_JWT_SECRET.as_bytes());
    }

    #[test]
    fn config_jwt_expiry_respects_env_override() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_JWT_EXPIRY_MINUTES", "60");
        }

        let config = Config::from_env().expect("Config should load");
        assert_eq!(config.jwt_expiry, TimeDelta::minutes(60));
    }

    #[test]
    fn config_jwt_expiry_out_of_bounds_falls_back_to_default() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_JWT_EXPIRY_MINUTES", "99999");
        }

        let config = Config::from_env().expect("Config should load");
        assert_eq!(config.jwt_expiry, TimeDelta::minutes(15));
    }

    /// Story v011-5 AC #0 — vars admin OPTIONNELLES.
    /// Var `KESH_ADMIN_PASSWORD` vide après trim → `Config::admin_password = None`
    /// (plus d'erreur `EmptyAdminPassword`). Le flow setup-UI prend le relais sur DB vide.
    #[test]
    fn from_env_admin_vars_empty_returns_none() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
            env::set_var("KESH_ADMIN_USERNAME", "");
            env::set_var("KESH_ADMIN_PASSWORD", "");
        }

        let config = Config::from_env().expect("empty admin vars should be Ok (Option=None)");
        assert!(config.admin_username.is_none());
        assert!(config.admin_password.is_none());
    }

    /// Story v011-5 AC #0 — admin_username trim. `Some("  admin  ")` après
    /// trim devient `Some("admin")`, non-vide après trim.
    #[test]
    fn config_trims_admin_username() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
            env::set_var("KESH_ADMIN_USERNAME", "  admin  ");
            env::set_var("KESH_ADMIN_PASSWORD", "valid-test-pw-12chars");
        }

        let config = Config::from_env().expect("should load");
        assert_eq!(
            config.admin_username.as_deref(),
            Some("admin"),
            "admin_username should be trimmed to avoid unreachable admin"
        );
    }

    /// Story v011-5 AC #0 — `KESH_ADMIN_PASSWORD="   "` (whitespace-only) →
    /// trim donne string vide → `None` (cohérent avec absent). Pas d'erreur.
    #[test]
    fn from_env_admin_password_whitespace_only_returns_none() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
            env::set_var("KESH_ADMIN_PASSWORD", "   ");
        }

        let config = Config::from_env().expect("whitespace-only password should be Ok (None)");
        assert!(config.admin_password.is_none());
    }

    /// Story v011-5 AC #0 — vars admin ABSENTES → `None`/`None`.
    /// Vérifie qu'on peut booter sans aucun `KESH_ADMIN_*` (le flow setup-UI
    /// au 1er boot DB-vide prend le relais).
    #[test]
    fn from_env_admin_vars_absent_returns_none_none() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
            // KESH_ADMIN_* NOT set
        }

        let config = Config::from_env().expect("absent admin vars should be Ok");
        assert!(config.admin_username.is_none(), "username should be None");
        assert!(config.admin_password.is_none(), "password should be None");
    }

    /// Story v011-5 AC #0 — vars admin renseignées valides → `Some`/`Some`.
    /// Le check « bootstrap déclaratif » downstream lit `has_admin_env`.
    #[test]
    fn from_env_admin_vars_set_valid_returns_some() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
            env::set_var("KESH_ADMIN_USERNAME", "admin");
            env::set_var("KESH_ADMIN_PASSWORD", "valid-test-pw-12chars");
        }

        let config = Config::from_env().expect("valid admin vars should be Ok");
        assert_eq!(config.admin_username.as_deref(), Some("admin"));
        assert_eq!(
            config.admin_password.as_deref(),
            Some("valid-test-pw-12chars")
        );
    }

    // --- Story 10-1 T1.7 : 4 nouveaux tests fail-fast secrets ---

    /// Story 10-1 AC #17(a) — `KESH_JWT_SECRET` ≥ 32 chars contenant le
    /// placeholder `change-me` → `InsecureJwtSecret`. Depuis la Story 15-11a
    /// (F2-8), le contrôle `change-me` précède celui de la longueur : un secret
    /// court qui le contient rend aussi `InsecureJwtSecret` (test
    /// `config_rejects_jwt_secret_generate_me_case_insensitive`, `xchange-mex`).
    #[test]
    fn config_rejects_jwt_secret_containing_change_me() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_ADMIN_PASSWORD", "valid-test-pw-12chars");
            // 34 chars, contient "change-me" → InsecureJwtSecret (contrôlé avant
            // la longueur depuis la Story 15-11a)
            env::set_var("KESH_JWT_SECRET", "abcdefghij-change-me-abcdefghijabc");
        }

        let result = Config::from_env();
        assert!(
            matches!(result, Err(ConfigError::InsecureJwtSecret)),
            "expected InsecureJwtSecret, got {result:?}"
        );
    }

    /// Story 10-1 AC #17(b) — `KESH_ADMIN_PASSWORD` égale (case-insensitive
    /// après trim) le placeholder `"changeme"` → `InsecureAdminPassword`.
    /// Couvre lowercase, uppercase, et variantes avec whitespace.
    #[test]
    fn config_rejects_admin_password_changeme_case_insensitive() {
        // Code review Pass 1 BH-5 : acquérir env_lock() UNE fois avant la
        // boucle pour éviter qu'un autre test ne s'intercale entre 2 itérations
        // (sinon `_guard` drop en fin de scope de chaque itération → fenêtre
        // de race condition sur env vars process-global).
        let _guard = env_lock();
        for value in &[
            "changeme",
            "CHANGEME",
            "Changeme",
            "  changeme  ",
            "  CHANGEME  ",
        ] {
            reset_env();
            unsafe {
                env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
                env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
                env::set_var("KESH_ADMIN_PASSWORD", value);
            }

            let result = Config::from_env();
            assert!(
                matches!(result, Err(ConfigError::InsecureAdminPassword)),
                "expected InsecureAdminPassword for {value:?}, got {result:?}"
            );
        }
    }

    /// Story 10-1 AC #17(c) — `KESH_ADMIN_PASSWORD` < 12 chars (après trim)
    /// → `WeakAdminPassword`. Utilise `chars().count()` (pas `len()`) pour
    /// gérer Unicode correctement.
    #[test]
    fn config_rejects_admin_password_short() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
            env::set_var("KESH_ADMIN_PASSWORD", "short-pw-11"); // 11 chars
        }

        let result = Config::from_env();
        match result {
            Err(ConfigError::WeakAdminPassword { actual_chars }) => {
                assert_eq!(actual_chars, 11);
            }
            other => panic!("expected WeakAdminPassword(11), got {other:?}"),
        }
    }

    /// Story 10-1 AC #17(d) — `KESH_ADMIN_PASSWORD` = 12 chars exactement
    /// passe (limite basse acceptée).
    #[test]
    fn config_accepts_admin_password_exactly_12_chars() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
            env::set_var("KESH_ADMIN_PASSWORD", "abcdefghijkl"); // 12 chars exact
        }

        let config = Config::from_env().expect("12-char password should pass");
        assert_eq!(config.admin_password.as_deref(), Some("abcdefghijkl"));
    }

    /// Code review Pass 1 ECH-3 + BH-1 : `admin_password` doit être trimmé
    /// AVANT stockage pour éviter l'admin lock-out (login `routes/auth.rs:139`
    /// ne trim PAS le password, donc si bootstrap hash `"  pw  "` avec espaces,
    /// l'admin tape `pw` (sans espaces) et le hash ne match jamais).
    #[test]
    fn config_trims_admin_password_before_storage() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
            env::set_var("KESH_ADMIN_PASSWORD", "  pw-12-chars-x  "); // 17 chars avec spaces, 13 après trim
        }

        let config = Config::from_env().expect("trimmed password should pass");
        assert_eq!(
            config.admin_password.as_deref(),
            Some("pw-12-chars-x"),
            "admin_password must be trimmed before storage to avoid admin lock-out at login"
        );
    }

    /// Code review Pass 1 ECH-4 : `KESH_JWT_SECRET` contenant `"CHANGE-ME"`
    /// (majuscules) doit aussi être rejeté → cohérent avec le check
    /// admin_password case-insensitive (`eq_ignore_ascii_case`).
    #[test]
    fn config_rejects_jwt_secret_containing_change_me_case_insensitive() {
        let _guard = env_lock();
        for variant in &[
            "abcdefghij-CHANGE-ME-abcdefghijabc", // uppercase
            "abcdefghij-Change-Me-abcdefghijabc", // mixed case
            "abcdefghij-cHaNgE-mE-abcdefghijabc", // alternating
        ] {
            reset_env();
            unsafe {
                env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
                env::set_var("KESH_ADMIN_PASSWORD", "valid-test-pw-12chars");
                env::set_var("KESH_JWT_SECRET", variant);
            }
            let result = Config::from_env();
            assert!(
                matches!(result, Err(ConfigError::InsecureJwtSecret)),
                "expected InsecureJwtSecret for {variant:?}, got {result:?}"
            );
        }
    }

    // --- Story 15-11a (AC16, #557) : placeholders du gabarit refusés ---

    /// Le gabarit `.env.example`, lu tel qu'il est versionné : les tests
    /// ci-dessous suivent ses placeholders au lieu d'en garder une copie.
    /// `include_str!` dans `mod tests` : jamais compilé hors test.
    const ENV_EXAMPLE: &str = include_str!("../../../.env.example");

    /// Valeur de **la seule** ligne du gabarit qui commence, en colonne 0, par
    /// `prefixe` (`KESH_JWT_SECRET=` non commentée, `#KESH_ADMIN_PASSWORD=`
    /// commentée — le `#` n'est retiré que par le test).
    ///
    /// Deux assertions de montage, sans lesquelles ces tests passeraient à vide :
    /// exactement une ligne (un doublon ou une ligne décommentée rougit), et une
    /// valeur qui contient `GENERATE_ME` (un gabarit sans placeholder rougit).
    fn valeur_du_gabarit(prefixe: &str) -> String {
        let lignes: Vec<&str> = ENV_EXAMPLE
            .lines()
            .filter(|l| l.starts_with(prefixe))
            .collect();
        assert_eq!(
            lignes.len(),
            1,
            "`.env.example` doit porter exactement une ligne commençant par `{prefixe}`, trouvé {lignes:?}"
        );
        let valeur = lignes[0][prefixe.len()..].to_string();
        assert!(
            valeur.contains("GENERATE_ME"),
            "la ligne `{prefixe}` du gabarit ne porte plus le placeholder `GENERATE_ME` \
             (trouvé `{valeur}`) — ce test suit le gabarit : l'adapter au nouveau placeholder"
        );
        valeur
    }

    /// #557 — le secret JWT du gabarit, recopié tel quel, est refusé (il était
    /// accepté : 35 caractères, sans `change-me`). Le placeholder est contrôlé
    /// avant la longueur.
    #[test]
    fn config_rejects_jwt_secret_left_at_template_placeholder() {
        let _guard = env_lock();
        reset_env();
        let placeholder = valeur_du_gabarit("KESH_JWT_SECRET=");
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_ADMIN_PASSWORD", "valid-test-pw-12chars");
            env::set_var("KESH_JWT_SECRET", &placeholder);
        }
        let result = Config::from_env();
        assert!(
            matches!(result, Err(ConfigError::InsecureJwtSecret)),
            "expected InsecureJwtSecret for the template placeholder, got {result:?}"
        );
    }

    /// #557 — la ligne `#KESH_ADMIN_PASSWORD=` du gabarit, décommentée sans
    /// remplacer son placeholder, est refusée (elle créait sur une base vide un
    /// administrateur au mot de passe publié).
    #[test]
    fn config_rejects_admin_password_left_at_template_placeholder() {
        let _guard = env_lock();
        reset_env();
        let placeholder = valeur_du_gabarit("#KESH_ADMIN_PASSWORD=");
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
            env::set_var("KESH_ADMIN_PASSWORD", &placeholder);
        }
        let result = Config::from_env();
        assert!(
            matches!(result, Err(ConfigError::InsecureAdminPassword)),
            "expected InsecureAdminPassword for the template placeholder, got {result:?}"
        );
    }

    /// `GENERATE_ME` sans égard à la casse ; et l'ordre : un secret court qui
    /// porte un placeholder (`GENERATE_ME`, `change-me`) rend
    /// `InsecureJwtSecret`, qui nomme le gabarit, et non `WeakJwtSecret`.
    #[test]
    fn config_rejects_jwt_secret_generate_me_case_insensitive() {
        let _guard = env_lock();
        let mut ecarts = Vec::new();
        for secret in [
            "abcdefghij-generate_me-abcdefghijabcdefg",
            "abcdefghij-Generate_Me-abcdefghijabcdefg",
            "abcdefghij-GENERATE_ME-abcdefghijabcdefg",
            "GENERATE_ME",
            "xchange-mex",
        ] {
            reset_env();
            unsafe {
                env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
                env::set_var("KESH_ADMIN_PASSWORD", "valid-test-pw-12chars");
                env::set_var("KESH_JWT_SECRET", secret);
            }
            let result = Config::from_env();
            // Écarts collectés, non assertés un à un : une régression d'ordre
            // doit nommer TOUS les cas atteints (`GENERATE_ME` et `xchange-mex`).
            if !matches!(result, Err(ConfigError::InsecureJwtSecret)) {
                ecarts.push(format!("{secret:?} → {result:?}"));
            }
        }
        assert!(
            ecarts.is_empty(),
            "expected InsecureJwtSecret for: {ecarts:#?}"
        );
    }

    /// Même règle pour le mot de passe admin ; `generate_me` seul (11
    /// caractères) rend `InsecureAdminPassword`, non `WeakAdminPassword`.
    #[test]
    fn config_rejects_admin_password_generate_me_case_insensitive() {
        let _guard = env_lock();
        for password in [
            "pw-generate_me-12345",
            "pw-Generate_Me-12345",
            "pw-GENERATE_ME-12345",
            "generate_me",
        ] {
            reset_env();
            unsafe {
                env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
                env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
                env::set_var("KESH_ADMIN_PASSWORD", password);
            }
            let result = Config::from_env();
            assert!(
                matches!(result, Err(ConfigError::InsecureAdminPassword)),
                "expected InsecureAdminPassword for {password:?}, got {result:?}"
            );
        }
    }

    /// Toute valeur de la forme `<…>` (après trim) est un gabarit — les
    /// exemples du manuel d'administration n'ont pas `GENERATE_ME`. Un `<` ou
    /// un `>` à l'intérieur d'une valeur reste admis (témoins).
    #[test]
    fn config_rejects_jwt_secret_and_admin_password_in_angle_brackets() {
        let _guard = env_lock();
        for secret in ["<un-gabarit-de-plus-de-32-caracteres-ici>", "<x>", " <x> "] {
            reset_env();
            unsafe {
                env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
                env::set_var("KESH_ADMIN_PASSWORD", "valid-test-pw-12chars");
                env::set_var("KESH_JWT_SECRET", secret);
            }
            let result = Config::from_env();
            assert!(
                matches!(result, Err(ConfigError::InsecureJwtSecret)),
                "expected InsecureJwtSecret for {secret:?}, got {result:?}"
            );
        }
        for password in [
            "<mot de passe fort, min. 12 caracteres>",
            "<mot-de-passe-fort-12-chars>",
            "<nouveau-mdp-12+>",
            "<x>",
            " <x> ",
        ] {
            reset_env();
            unsafe {
                env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
                env::set_var("KESH_JWT_SECRET", TEST_JWT_SECRET);
                env::set_var("KESH_ADMIN_PASSWORD", password);
            }
            let result = Config::from_env();
            assert!(
                matches!(result, Err(ConfigError::InsecureAdminPassword)),
                "expected InsecureAdminPassword for {password:?}, got {result:?}"
            );
        }
        // Témoins : la règle porte sur la forme, pas sur la présence d'un chevron.
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var(
                "KESH_JWT_SECRET",
                "abc<def>0123456789abcdef0123456789abcdef",
            );
            env::set_var("KESH_ADMIN_PASSWORD", "pw<valide>12chars");
        }
        let result = Config::from_env();
        assert!(
            result.is_ok(),
            "a value with inner chevrons must be accepted, got {result:?}"
        );
    }

    /// Témoin : un secret engendré par `openssl rand -hex 32` (64 caractères
    /// hexadécimaux) est accepté — la garde ne refuse pas un vrai secret.
    #[test]
    fn config_accepts_generated_jwt_secret() {
        let _guard = env_lock();
        reset_env();
        let secret = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";
        assert_eq!(secret.len(), 64);
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var("KESH_ADMIN_PASSWORD", "valid-test-pw-12chars");
            env::set_var("KESH_JWT_SECRET", secret);
        }
        let config = Config::from_env().expect("a generated secret must be accepted");
        assert_eq!(config.jwt_secret_bytes(), secret.as_bytes());
    }

    #[test]
    fn config_refresh_token_lifetime_respects_env_override() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS", "7");
        }

        let config = Config::from_env().expect("Config should load");
        assert_eq!(config.refresh_token_max_lifetime, TimeDelta::days(7));
    }

    // --- Story 1.6 : tests config rate limiting ---
    //
    // Story v0172-session (0.17.3, C-v0172s-31) : les trois tests de l'ancienne
    // variable de durée d'inactivité sont retirés avec sa lecture — la durée
    // vit en base, réglée dans l'interface (tests du dépôt
    // `installation_settings` et `tests/session_settings_e2e.rs`).

    #[test]
    fn config_rate_limit_defaults() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();

        let config = Config::from_env().expect("Config should load");
        assert_eq!(config.rate_limit_window, TimeDelta::minutes(15));
        assert_eq!(config.rate_limit_max_attempts, 5);
        assert_eq!(config.rate_limit_block_duration, TimeDelta::minutes(30));
    }

    #[test]
    fn config_rate_limit_respects_env_overrides() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_RATE_LIMIT_WINDOW_MINUTES", "10");
            env::set_var("KESH_RATE_LIMIT_MAX_ATTEMPTS", "3");
            env::set_var("KESH_RATE_LIMIT_BLOCK_MINUTES", "60");
        }

        let config = Config::from_env().expect("Config should load");
        assert_eq!(config.rate_limit_window, TimeDelta::minutes(10));
        assert_eq!(config.rate_limit_max_attempts, 3);
        assert_eq!(config.rate_limit_block_duration, TimeDelta::minutes(60));
    }

    #[test]
    fn config_rate_limit_out_of_bounds_falls_back() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_RATE_LIMIT_MAX_ATTEMPTS", "999");
            env::set_var("KESH_RATE_LIMIT_BLOCK_MINUTES", "0");
        }

        let config = Config::from_env().expect("Config should load");
        assert_eq!(config.rate_limit_max_attempts, 5);
        assert_eq!(config.rate_limit_block_duration, TimeDelta::minutes(30));
    }

    // --- Story 1.7 : password_min_length ---

    #[test]
    fn config_password_min_length_defaults_to_12() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();

        let config = Config::from_env().expect("Config should load");
        assert_eq!(config.password_min_length, 12);
    }

    #[test]
    fn config_password_min_length_respects_env() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_PASSWORD_MIN_LENGTH", "20");
        }

        let config = Config::from_env().expect("Config should load");
        assert_eq!(config.password_min_length, 20);
    }

    #[test]
    fn config_password_min_length_out_of_bounds_falls_back() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_PASSWORD_MIN_LENGTH", "5");
        }

        let config = Config::from_env().expect("Config should load");
        assert_eq!(config.password_min_length, 12);
    }

    #[test]
    fn config_password_min_length_too_high_falls_back() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_PASSWORD_MIN_LENGTH", "200");
        }

        let config = Config::from_env().expect("Config should load");
        assert_eq!(config.password_min_length, 12);
    }

    // --- Story 6.4 : test_mode + garde-fou bind public ---

    #[test]
    fn config_test_mode_defaults_to_false() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();

        let config = Config::from_env().expect("Config should load");
        assert!(!config.test_mode);
    }

    #[test]
    fn config_test_mode_true_accepted_with_loopback_host() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_TEST_MODE", "true");
            env::set_var("KESH_HOST", "127.0.0.1");
        }

        let config = Config::from_env().expect("Config should load with loopback host");
        assert!(config.test_mode);
        assert_eq!(config.host, "127.0.0.1");
    }

    #[test]
    fn config_test_mode_accepts_one_as_true() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_TEST_MODE", "1");
            // Set explicite pour éviter que `dotenvy::dotenv()` charge un
            // `.env` local avec `KESH_HOST=0.0.0.0` (qui échouerait le
            // garde-fou TestModeWithPublicBind).
            env::set_var("KESH_HOST", "127.0.0.1");
        }

        let config = Config::from_env().expect("Config should load");
        assert!(config.test_mode);
    }

    #[test]
    fn config_test_mode_rejects_public_bind_0_0_0_0() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_TEST_MODE", "true");
            env::set_var("KESH_HOST", "0.0.0.0");
        }

        let result = Config::from_env();
        match result {
            Err(ConfigError::TestModeWithPublicBind { host }) => {
                assert_eq!(host, "0.0.0.0");
            }
            other => panic!("expected TestModeWithPublicBind, got {other:?}"),
        }
    }

    #[test]
    fn config_test_mode_rejects_ip_other_than_loopback() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_TEST_MODE", "true");
            env::set_var("KESH_HOST", "192.168.1.10");
        }

        let result = Config::from_env();
        assert!(
            matches!(result, Err(ConfigError::TestModeWithPublicBind { .. })),
            "public IP must be rejected when test_mode=true, got {result:?}"
        );
    }

    #[test]
    fn config_test_mode_accepts_ipv6_loopback() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_TEST_MODE", "true");
            env::set_var("KESH_HOST", "::1");
        }

        let config = Config::from_env().expect("::1 loopback must be accepted");
        assert!(config.test_mode);
    }

    #[test]
    fn config_test_mode_off_allows_public_bind() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_TEST_MODE", "");
            env::set_var("KESH_HOST", "0.0.0.0");
        }

        let config = Config::from_env().expect("public bind OK when test_mode off");
        assert!(!config.test_mode);
        assert_eq!(config.host, "0.0.0.0");
    }

    /// Code review P7 : parsing strict de `KESH_TEST_MODE`. Les variantes
    /// `"True"`, `"yes"` ne doivent PAS être silencieusement
    /// interprétées comme `false` — elles produisent `InvalidTestModeValue`
    /// pour éviter l'ambiguïté "je pensais que test_mode était actif".
    #[test]
    fn config_test_mode_rejects_capital_true_value() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_TEST_MODE", "True");
        }

        let result = Config::from_env();
        match result {
            Err(ConfigError::InvalidTestModeValue { got }) => assert_eq!(got, "True"),
            other => panic!("expected InvalidTestModeValue, got {other:?}"),
        }
    }

    #[test]
    fn config_test_mode_rejects_yes() {
        let _guard = env_lock();
        reset_env();
        set_minimum_required();
        unsafe {
            env::set_var("KESH_TEST_MODE", "yes");
        }

        let result = Config::from_env();
        assert!(
            matches!(result, Err(ConfigError::InvalidTestModeValue { .. })),
            "`yes` should be rejected, got {result:?}"
        );
    }

    /// Code review P4 + pass 2 E5 : `is_loopback_host` reconnaît IPv6
    /// bracketé, zone ID, et `localhost` case-insensitive + trailing dot.
    #[test]
    fn is_loopback_host_accepts_ipv6_variants() {
        assert!(is_loopback_host("127.0.0.1"));
        assert!(is_loopback_host("::1"));
        assert!(is_loopback_host("localhost"));
        assert!(is_loopback_host("[::1]"), "bracketed IPv6 loopback");
        assert!(is_loopback_host("127.0.0.2"), "any 127.0.0.0/8 is loopback");
        // Pass 2 E5 : RFC 1035 hostname case-insensitive + trailing dot FQDN.
        assert!(is_loopback_host("Localhost"), "case-insensitive localhost");
        assert!(is_loopback_host("LOCALHOST"), "case-insensitive localhost");
        assert!(is_loopback_host("localhost."), "trailing dot FQDN");
        assert!(
            is_loopback_host("LocalHost."),
            "case-insensitive + trailing dot"
        );
        // Rejets explicites.
        assert!(!is_loopback_host("0.0.0.0"));
        assert!(!is_loopback_host("192.168.1.1"));
        assert!(!is_loopback_host("::"), "unspecified IPv6 must be rejected");
        assert!(
            !is_loopback_host("localhost.evil.com"),
            "FQDN with domain suffix must be rejected"
        );
    }

    /// Code review P6 : `with_test_mode(true)` doit paniquer si host
    /// n'est pas loopback — miroir du garde-fou runtime.
    #[test]
    #[should_panic(expected = "with_test_mode(true) exige un bind loopback")]
    fn with_test_mode_panics_on_public_host() {
        // Construit un Config via from_fields_for_test (host="127.0.0.1"
        // par défaut) puis mute le host pour simuler un caller fautif.
        let mut config = Config::from_fields_for_test(
            "mysql://test:test@localhost:3306/test".to_string(),
            "admin".to_string(),
            "admin123".to_string(),
            TEST_JWT_SECRET.to_string(),
            TimeDelta::minutes(15),
            TimeDelta::days(30),
            TimeDelta::minutes(15),
            100,
            TimeDelta::minutes(30),
            12,
        );
        config.host = "0.0.0.0".to_string();
        let _ = config.with_test_mode(true);
    }

    #[test]
    fn with_test_mode_ok_on_loopback() {
        let config = Config::from_fields_for_test(
            "mysql://test:test@localhost:3306/test".to_string(),
            "admin".to_string(),
            "admin123".to_string(),
            TEST_JWT_SECRET.to_string(),
            TimeDelta::minutes(15),
            TimeDelta::days(30),
            TimeDelta::minutes(15),
            100,
            TimeDelta::minutes(30),
            12,
        )
        .with_test_mode(true);
        assert!(config.test_mode);
    }

    // --- Story v011-1 : parsing LogConfig (pur, sans env) ---

    #[test]
    fn log_config_defaults_when_all_absent() {
        let (cfg, warnings) = LogConfig::from_raw(None, None, None, None);
        assert_eq!(cfg, LogConfig::default());
        assert_eq!(cfg.file_path, None);
        assert_eq!(cfg.rotation, LogRotation::Daily);
        assert_eq!(cfg.max_files, 7);
        assert_eq!(cfg.format, LogFormat::Pretty);
        assert!(warnings.is_empty());
    }

    #[test]
    fn log_config_empty_path_disables_file_output() {
        let (cfg, warnings) = LogConfig::from_raw(Some("   ".to_string()), None, None, None);
        assert_eq!(cfg.file_path, None, "whitespace-only path → opt-out");
        assert!(warnings.is_empty());
    }

    #[test]
    fn log_config_path_is_trimmed() {
        let (cfg, _) = LogConfig::from_raw(
            Some("  /var/log/kesh/kesh.log  ".to_string()),
            None,
            None,
            None,
        );
        assert_eq!(cfg.file_path.as_deref(), Some("/var/log/kesh/kesh.log"));
    }

    #[test]
    fn log_config_rotation_valid_values_case_insensitive() {
        for (raw, expected) in [
            ("daily", LogRotation::Daily),
            ("HOURLY", LogRotation::Hourly),
            ("Never", LogRotation::Never),
        ] {
            let mut w = Vec::new();
            assert_eq!(LogRotation::parse(raw, &mut w), expected);
            assert!(w.is_empty(), "valeur valide ne doit pas warner: {raw}");
        }
    }

    #[test]
    fn log_config_rotation_invalid_falls_back_with_warning() {
        let (cfg, warnings) = LogConfig::from_raw(None, Some("weekly".to_string()), None, None);
        assert_eq!(cfg.rotation, LogRotation::Daily);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("KESH_LOG_FILE_ROTATION"));
    }

    #[test]
    fn log_config_format_valid_and_invalid() {
        let mut w = Vec::new();
        assert_eq!(LogFormat::parse("JSON", &mut w), LogFormat::Json);
        assert_eq!(LogFormat::parse("pretty", &mut w), LogFormat::Pretty);
        assert!(w.is_empty());
        let (cfg, warnings) = LogConfig::from_raw(None, None, None, Some("xml".to_string()));
        assert_eq!(cfg.format, LogFormat::Pretty);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("KESH_LOG_FILE_FORMAT"));
    }

    #[test]
    fn log_config_max_files_valid_zero_and_invalid() {
        // valeur valide
        let (cfg, w) = LogConfig::from_raw(None, None, Some("30".to_string()), None);
        assert_eq!(cfg.max_files, 30);
        assert!(w.is_empty());
        // zéro → fallback 7 + warning
        let (cfg, w) = LogConfig::from_raw(None, None, Some("0".to_string()), None);
        assert_eq!(cfg.max_files, 7);
        assert_eq!(w.len(), 1);
        // non-numérique → fallback 7 + warning
        let (cfg, w) = LogConfig::from_raw(None, None, Some("abc".to_string()), None);
        assert_eq!(cfg.max_files, 7);
        assert_eq!(w.len(), 1);
    }

    #[test]
    fn log_config_accumulates_multiple_warnings() {
        let (cfg, warnings) = LogConfig::from_raw(
            Some("/tmp/k.log".to_string()),
            Some("bad".to_string()),
            Some("nope".to_string()),
            Some("bad".to_string()),
        );
        assert_eq!(cfg.file_path.as_deref(), Some("/tmp/k.log"));
        assert_eq!(cfg.rotation, LogRotation::Daily);
        assert_eq!(cfg.max_files, 7);
        assert_eq!(cfg.format, LogFormat::Pretty);
        assert_eq!(warnings.len(), 3, "3 vars invalides → 3 warnings");
    }
}

// =============================================================================
// v0.1.3 hotfix (Issue #136) — KESH_COOKIE_SECURE tests
// =============================================================================

#[cfg(test)]
mod cookie_secure_tests {
    use super::tests::{env_lock, from_env_with, reset_env};
    use super::*;
    use std::env;

    /// Cas nominal : var absente → cookie_secure = true (défaut sécurisé).
    #[test]
    fn cookie_secure_defaults_to_true_when_var_absent() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::remove_var("KESH_COOKIE_SECURE");
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var(
                "KESH_JWT_SECRET",
                "test-secret-32-bytes-minimum-test-secret-padding",
            );
            env::set_var("KESH_HOST", "127.0.0.1");
        }
        let config = Config::from_env().expect("config should load");
        assert!(config.cookie_secure, "défaut sécurisé = true");
    }

    /// `KESH_COOKIE_SECURE=true` → cookie_secure = true.
    #[test]
    fn cookie_secure_true_string_parses_true() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var(
                "KESH_JWT_SECRET",
                "test-secret-32-bytes-minimum-test-secret-padding",
            );
            env::set_var("KESH_HOST", "127.0.0.1");
            env::set_var("KESH_COOKIE_SECURE", "true");
        }
        let config = Config::from_env().expect("true is valid");
        assert!(config.cookie_secure);
    }

    /// `KESH_COOKIE_SECURE=1` → cookie_secure = true (équivalent à "true").
    #[test]
    fn cookie_secure_one_parses_true() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var(
                "KESH_JWT_SECRET",
                "test-secret-32-bytes-minimum-test-secret-padding",
            );
            env::set_var("KESH_HOST", "127.0.0.1");
            env::set_var("KESH_COOKIE_SECURE", "1");
        }
        let config = Config::from_env().expect("1 is valid");
        assert!(config.cookie_secure);
    }

    /// `KESH_COOKIE_SECURE=false` → cookie_secure = false (override LAN HTTP).
    #[test]
    fn cookie_secure_false_string_parses_false() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var(
                "KESH_JWT_SECRET",
                "test-secret-32-bytes-minimum-test-secret-padding",
            );
            env::set_var("KESH_HOST", "127.0.0.1");
            env::set_var("KESH_COOKIE_SECURE", "false");
        }
        let config = Config::from_env().expect("false is valid");
        assert!(!config.cookie_secure, "explicit override pour LAN HTTP");
    }

    /// `KESH_COOKIE_SECURE=0` → cookie_secure = false (équivalent à "false").
    #[test]
    fn cookie_secure_zero_parses_false() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var(
                "KESH_JWT_SECRET",
                "test-secret-32-bytes-minimum-test-secret-padding",
            );
            env::set_var("KESH_HOST", "127.0.0.1");
            env::set_var("KESH_COOKIE_SECURE", "0");
        }
        let config = Config::from_env().expect("0 is valid");
        assert!(!config.cookie_secure);
    }

    /// `KESH_COOKIE_SECURE=True` (capitalisé) → fail-fast.
    /// Strict parse pour éviter ambiguïté (cohérent KESH_TEST_MODE).
    #[test]
    fn cookie_secure_invalid_value_fails_fast() {
        let _guard = env_lock();
        // Story 15-11b : `"  true  "` est désormais trimé et accepté (test
        // `cookie_secure_trimmed_true_is_accepted`) ; `"True "` reste refusé.
        for invalid_val in &["True", "TRUE", "yes", "on", "True ", "no"] {
            unsafe {
                env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
                env::set_var(
                    "KESH_JWT_SECRET",
                    "test-secret-32-bytes-minimum-test-secret-padding",
                );
                env::set_var("KESH_HOST", "127.0.0.1");
                env::set_var("KESH_COOKIE_SECURE", invalid_val);
            }
            let result = Config::from_env();
            assert!(
                matches!(result, Err(ConfigError::InvalidCookieSecureValue { .. })),
                "value '{}' should fail-fast, got {:?}",
                invalid_val,
                result
            );
        }
    }

    /// Story 15-11b — `KESH_COOKIE_SECURE` est trimé : `"  true  "` et
    /// `"  false  "` sont acceptés.
    #[test]
    fn cookie_secure_trimmed_value_is_accepted() {
        let _guard = env_lock();
        for (raw, attendu) in [("  true  ", true), ("  false  ", false)] {
            let (r, _) = from_env_with(&[("KESH_COOKIE_SECURE", raw)]);
            let config = r.unwrap_or_else(|e| panic!("{raw:?} should be valid, got {e:?}"));
            assert_eq!(config.cookie_secure, attendu, "raw={raw:?}");
        }
    }

    /// `KESH_COOKIE_SECURE` vide → traité comme absent (défaut true).
    #[test]
    fn cookie_secure_empty_string_defaults_to_true() {
        let _guard = env_lock();
        reset_env();
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var(
                "KESH_JWT_SECRET",
                "test-secret-32-bytes-minimum-test-secret-padding",
            );
            env::set_var("KESH_HOST", "127.0.0.1");
            env::set_var("KESH_COOKIE_SECURE", "");
        }
        let config = Config::from_env().expect("empty is treated as absent");
        assert!(config.cookie_secure);
    }
}

// =============================================================================
// Story 17-4b — KESH_SMTP_* / KESH_FEATURE_FORGOT_PASSWORD (recovery email)
// =============================================================================

#[cfg(test)]
mod smtp_config_tests {
    use super::tests::{env_lock, reset_env};
    use super::*;
    use std::env;

    /// Pose les vars minimales requises pour un boot config valide (hors SMTP).
    fn set_minimum() {
        unsafe {
            env::set_var("DATABASE_URL", "mysql://test:test@localhost:3306/test");
            env::set_var(
                "KESH_JWT_SECRET",
                "test-secret-32-bytes-minimum-test-secret-padding",
            );
            env::set_var("KESH_HOST", "127.0.0.1");
        }
    }

    /// Pose une config SMTP complète et valide.
    fn set_complete_smtp() {
        unsafe {
            env::set_var("KESH_SMTP_HOST", "smtp.example.com");
            env::set_var("KESH_SMTP_USER", "kesh@example.com");
            env::set_var("KESH_SMTP_PASSWORD", "s3cr3t-app-password");
            env::set_var("KESH_SMTP_FROM", "noreply@example.com");
            env::set_var("KESH_PUBLIC_BASE_URL", "https://kesh.example.com");
        }
    }

    /// Feature off + SMTP absent → OK, recovery désactivé (défauts).
    #[test]
    fn feature_off_without_smtp_loads_ok() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        let config = Config::from_env().expect("feature off → SMTP optionnel");
        assert!(!config.forgot_password_enabled);
        assert!(config.smtp_host.is_none());
        assert_eq!(config.smtp_port, 587, "défaut STARTTLS submission");
        assert!(config.smtp_tls, "défaut true");
        assert!(!config.smtp_configured(), "SMTP absent → non configuré");
    }

    /// Story 20-3b1 — `smtp_configured()` : complet (sans PUBLIC_BASE_URL ni
    /// feature recovery) → true ; partiel → false ; from invalide → false.
    #[test]
    fn smtp_configured_cases() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        unsafe {
            env::set_var("KESH_SMTP_HOST", "smtp.example.com");
            env::set_var("KESH_SMTP_USER", "kesh@example.com");
            env::set_var("KESH_SMTP_PASSWORD", "s3cr3t");
            env::set_var("KESH_SMTP_FROM", "noreply@example.com");
            // Volontairement PAS de KESH_PUBLIC_BASE_URL ni de feature
            // recovery : le gate 20-3b1 est découplé (décision #3 epic-20).
        }
        let config = Config::from_env().expect("SMTP seul, feature off → OK");
        assert!(config.smtp_configured(), "4 vars + from valide → configuré");
        assert!(!config.forgot_password_enabled);

        // Partiel : password manquant → non configuré.
        unsafe {
            env::remove_var("KESH_SMTP_PASSWORD");
        }
        let config = Config::from_env().expect("partiel, feature off → boot OK");
        assert!(
            !config.smtp_configured(),
            "password manquant → non configuré (et pas de fail-fast feature off)"
        );

        // From invalide (display-name dans la var) → non configuré.
        unsafe {
            env::set_var("KESH_SMTP_PASSWORD", "s3cr3t");
            env::set_var("KESH_SMTP_FROM", "Kesh <noreply@example.com>");
        }
        let config = Config::from_env().expect("from invalide, feature off → boot OK");
        assert!(
            !config.smtp_configured(),
            "display-name dans KESH_SMTP_FROM → non configuré (il s'injecte à l'envoi)"
        );
    }

    /// Feature on + SMTP complet → OK, champs renseignés.
    #[test]
    fn feature_on_with_complete_smtp_loads_ok() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        set_complete_smtp();
        unsafe {
            env::set_var("KESH_FEATURE_FORGOT_PASSWORD", "true");
            env::set_var("KESH_SMTP_PORT", "2525");
        }
        let config = Config::from_env().expect("feature on + complet → OK");
        assert!(config.forgot_password_enabled);
        assert_eq!(config.smtp_host.as_deref(), Some("smtp.example.com"));
        assert_eq!(config.smtp_port, 2525);
        assert_eq!(config.smtp_password(), Some("s3cr3t-app-password"));
        assert_eq!(
            config.public_base_url.as_deref(),
            Some("https://kesh.example.com")
        );
    }

    /// Feature on + une var manquante (PUBLIC_BASE_URL) → fail-fast.
    #[test]
    fn feature_on_missing_var_fails_fast() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        set_complete_smtp();
        unsafe {
            env::set_var("KESH_FEATURE_FORGOT_PASSWORD", "true");
            env::remove_var("KESH_PUBLIC_BASE_URL");
        }
        let err = Config::from_env().expect_err("var manquante → Err");
        assert!(
            matches!(err, ConfigError::IncompleteSmtpConfig { .. }),
            "attendu IncompleteSmtpConfig, obtenu {err:?}"
        );
    }

    /// Feature on + SMTP_FROM invalide → fail-fast.
    #[test]
    fn feature_on_invalid_from_fails_fast() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        set_complete_smtp();
        unsafe {
            env::set_var("KESH_FEATURE_FORGOT_PASSWORD", "true");
            env::set_var("KESH_SMTP_FROM", "pas-un-email");
        }
        let err = Config::from_env().expect_err("from invalide → Err");
        assert!(
            matches!(err, ConfigError::IncompleteSmtpConfig { .. }),
            "attendu IncompleteSmtpConfig, obtenu {err:?}"
        );
    }

    /// Feature flag avec valeur non-stricte → InvalidBoolValue.
    #[test]
    fn feature_flag_invalid_bool_fails_fast() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        unsafe {
            env::set_var("KESH_FEATURE_FORGOT_PASSWORD", "yes");
        }
        let err = Config::from_env().expect_err("'yes' non strict → Err");
        assert!(
            matches!(err, ConfigError::InvalidBoolValue { .. }),
            "attendu InvalidBoolValue, obtenu {err:?}"
        );
    }

    /// `smtp_password` masqué dans `Debug` (jamais en clair dans les logs).
    #[test]
    fn smtp_password_masked_in_debug() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        set_complete_smtp();
        unsafe {
            env::set_var("KESH_FEATURE_FORGOT_PASSWORD", "true");
        }
        let config = Config::from_env().expect("complet → OK");
        let dbg = format!("{config:?}");
        assert!(
            !dbg.contains("s3cr3t-app-password"),
            "le mot de passe SMTP ne doit JAMAIS apparaître dans Debug"
        );
        // Review Pass 1 — vérifier la présence du masque lui-même, pas
        // seulement l'absence du secret (détecte une régression du masquage).
        assert!(dbg.contains("***"), "masque *** présent dans Debug");
        assert!(dbg.contains("smtp_password"), "champ présent (masqué ***)");
    }

    /// SMTP_TLS strict bool : 'false' → false.
    #[test]
    fn smtp_tls_false_parses() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        unsafe {
            env::set_var("KESH_SMTP_TLS", "false");
        }
        let config = Config::from_env().expect("tls=false valide");
        assert!(!config.smtp_tls);
    }

    /// Review Pass 1 — bool strict avec espaces parasites (`.env` édité à la
    /// main) : trim avant comparaison, cohérent avec `env_nonempty`.
    #[test]
    fn strict_bool_trims_whitespace() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        unsafe {
            env::set_var("KESH_SMTP_TLS", " false ");
        }
        let config = Config::from_env().expect("' false ' trimé → valide");
        assert!(!config.smtp_tls);
    }

    /// Review Pass 1 (P4-4 umbrella) — trailing slash strippé de
    /// PUBLIC_BASE_URL pour éviter `{base}//reset-password` côté 17-4c.
    #[test]
    fn public_base_url_trailing_slash_stripped() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        unsafe {
            env::set_var("KESH_PUBLIC_BASE_URL", "https://kesh.example.com/");
        }
        let config = Config::from_env().expect("base url valide");
        assert_eq!(
            config.public_base_url.as_deref(),
            Some("https://kesh.example.com")
        );
    }

    /// Review Pass 1 — base url réduite à des slashes → None (pas une string
    /// vide qui fabriquerait des reset_url relatifs).
    #[test]
    fn public_base_url_only_slashes_is_none() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        unsafe {
            env::set_var("KESH_PUBLIC_BASE_URL", "///");
        }
        let config = Config::from_env().expect("hors feature, pas de fail-fast");
        assert!(config.public_base_url.is_none());
    }

    /// Review Pass 1 — `KESH_SMTP_HOST=host:port` (copié d'une doc SMTP)
    /// détecté au boot plutôt qu'au premier envoi (erreur SNI cryptique).
    #[test]
    fn feature_on_host_with_port_fails_fast() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        set_complete_smtp();
        unsafe {
            env::set_var("KESH_FEATURE_FORGOT_PASSWORD", "true");
            env::set_var("KESH_SMTP_HOST", "smtp.example.com:587");
        }
        let err = Config::from_env().expect_err("host:port → Err au boot");
        match err {
            ConfigError::IncompleteSmtpConfig { detail } => {
                assert!(
                    detail.contains("KESH_SMTP_PORT"),
                    "message guide : {detail}"
                );
            }
            other => panic!("attendu IncompleteSmtpConfig, obtenu {other:?}"),
        }
    }

    /// Review Pass 2 — port avec espaces parasites trimé avant parse (pas de
    /// fallback silencieux au défaut 587).
    #[test]
    fn smtp_port_trims_whitespace() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        unsafe {
            env::set_var("KESH_SMTP_PORT", " 2525 ");
        }
        let config = Config::from_env().expect("port trimé valide");
        assert_eq!(config.smtp_port, 2525);
    }

    /// Review Pass 2 — port 0 hors borne → warn + défaut 587 (pas de panic).
    #[test]
    fn smtp_port_zero_falls_back_to_default() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        unsafe {
            env::set_var("KESH_SMTP_PORT", "0");
        }
        let config = Config::from_env().expect("port 0 → défaut");
        assert_eq!(config.smtp_port, 587);
    }

    /// Review Pass 1 — IPv6 literal accepté comme host (SMTP plaintext LAN) :
    /// les `:` d'une adresse IPv6 ne sont pas un port imbriqué.
    #[test]
    fn feature_on_ipv6_host_allowed() {
        let _guard = env_lock();
        reset_env();
        set_minimum();
        set_complete_smtp();
        unsafe {
            env::set_var("KESH_FEATURE_FORGOT_PASSWORD", "true");
            env::set_var("KESH_SMTP_HOST", "fd00::25");
        }
        let config = Config::from_env().expect("IPv6 literal accepté");
        assert_eq!(config.smtp_host.as_deref(), Some("fd00::25"));
    }
}

/// Story 15-13a (#551) — avertissement sur le mot de passe de `DATABASE_URL`
/// et indice du refus 1045.
#[cfg(test)]
mod mot_de_passe_base_tests {
    use super::tests::{env_lock, from_env_with};
    use super::*;

    /// Compte les deux avertissements dans `logs`.
    fn compte(logs: &str) -> (usize, usize) {
        (
            logs.matches(AVERTISSEMENT_MOT_DE_PASSE_PUBLIE).count(),
            logs.matches(AVERTISSEMENT_MOT_DE_PASSE_GABARIT).count(),
        )
    }

    /// Test 7 de la fiche — AC 5 a, a-bis, b. Chaque cas averti l'est **une**
    /// fois, par le bon message ; les témoins ne déclenchent rien ; aucun
    /// message capturé ne contient le mot de passe (formes encodée et décodée)
    /// ni l'URL ; `from_env` réussit toujours.
    #[test]
    fn from_env_warns_on_published_database_password() {
        // (URL, mot de passe encodé, mot de passe décodé)
        let publies = [
            ("mysql://kesh:kesh_dev@h/kesh", "kesh_dev", "kesh_dev"),
            (
                "mysql://kesh:kesh_dev_root@h/kesh",
                "kesh_dev_root",
                "kesh_dev_root",
            ),
            ("mysql://kesh:kesh%5Fdev@h/kesh", "kesh%5Fdev", "kesh_dev"),
        ];
        let gabarits = [
            (
                "mysql://kesh:%3Cmot%20de%20passe%20utilisateur%20applicatif%3E@h/kesh",
                "%3Cmot%20de%20passe%20utilisateur%20applicatif%3E",
                "<mot de passe utilisateur applicatif>",
            ),
            // Forme non encodée, telle que Compose la compose depuis `.env` :
            // `url` encode l'espace et les chevrons de l'identifiant.
            (
                "mysql://kesh:<mot de passe utilisateur applicatif>@h/kesh",
                "%3Cmot%20de%20passe%20utilisateur%20applicatif%3E",
                "<mot de passe utilisateur applicatif>",
            ),
            (
                "mysql://kesh:%3CMARIADB_PASSWORD%3E@h/kesh",
                "%3CMARIADB_PASSWORD%3E",
                "<MARIADB_PASSWORD>",
            ),
        ];
        let temoins = [
            "mysql://kesh_dev:fort-7f3a9c2e@h/kesh", // l'utilisateur, pas le mot de passe
            "mysql://kesh:Kesh_Dev@h/kesh",          // casse
            "mysql://kesh:a%3Cb%3Ec@h/kesh",         // chevrons intérieurs
            "mysql://kesh:%FF@h/kesh",               // octet non UTF-8
            "mysql://kesh:9f2c4e7a1b3d5f60@h/kesh",  // mot de passe fort
            "mysql://kesh@h/kesh",                   // sans mot de passe
        ];

        let _guard = env_lock();
        for (attendu, cas) in [((1, 0), &publies[..]), ((0, 1), &gabarits[..])] {
            for (url, encode, decode) in cas {
                let (result, logs) = from_env_with(&[("DATABASE_URL", url)]);
                assert!(result.is_ok(), "{url} : Kesh démarre quand même");
                assert_eq!(compte(&logs), attendu, "{url} : logs = {logs}");
                for interdit in [*url, *encode, *decode] {
                    assert!(
                        !logs.contains(interdit),
                        "{url} : le journal cite « {interdit} » : {logs}"
                    );
                }
            }
        }
        for url in temoins {
            let (result, logs) = from_env_with(&[("DATABASE_URL", url)]);
            assert!(result.is_ok(), "{url} : Kesh démarre");
            assert_eq!(compte(&logs), (0, 0), "{url} : logs = {logs}");
        }
    }

    /// Test 9 de la fiche — AC 6 b : la décision pure.
    #[test]
    fn indice_connexion_refusee() {
        assert_eq!(indice_connexion(Some(1045)), Some(INDICE_ACCES_REFUSE));
        for autre in [Some(1049), Some(1044), None] {
            assert_eq!(indice_connexion(autre), None, "{autre:?}");
        }
        assert!(!INDICE_ACCES_REFUSE.contains("mysql://"));
    }
}
