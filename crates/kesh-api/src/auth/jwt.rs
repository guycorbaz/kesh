//! Encode/decode JWT HS256 pour l'authentification.
//!
//! Claims conformes RFC 7519 : `sub` (user_id en String), `role`,
//! `iat`, `exp`. Validation avec `leeway = 60s` pour absorber le
//! clock drift NTP.

use std::collections::HashSet;
use std::sync::LazyLock;

use chrono::{TimeDelta, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use kesh_db::entities::Role;
use serde::{Deserialize, Serialize};

use crate::errors::AppError;

/// Set des claims requis par la validation JWT.
///
/// `LazyLock` évite la **reconstruction** (hashing de strings, insertion
/// dans un HashMap bucket) à chaque decode. Le `.clone()` au point d'usage
/// reste une allocation — `jsonwebtoken::Validation` possède son champ
/// `required_spec_claims` par valeur, donc le clone est inévitable sans
/// changer l'API du crate.
///
/// Story 6.2: `company_id` ajouté à la liste (multi-tenant scoping).
///
/// Story 113-5 : `jsonwebtoken` ne contrôle par cette liste que `exp`, `nbf`,
/// `aud`, `iss` et `sub` (`validation.rs` de la 12, les autres noms sont
/// ignorés) : ici, `exp` et `sub`. `iat` et `company_id` sont imposés par serde
/// (champs non facultatifs de [`Claims`]), non par la bibliothèque.
static REQUIRED_SPEC_CLAIMS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    ["exp", "sub", "iat", "company_id"]
        .iter()
        .map(|s| s.to_string())
        .collect()
});

/// Claims portés par le JWT d'accès.
///
/// `sub` est un String (RFC 7519 §4.1.2 impose `StringOrURI`).
/// Le user_id i64 est sérialisé via `.to_string()` au moment de l'encode
/// et parsé côté middleware avec `.parse::<i64>()`.
///
/// Story 6.2: `company_id` ajouté pour multi-tenant scoping.
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// Subject — user_id sérialisé en String (conformité RFC 7519).
    pub sub: String,
    /// Rôle RBAC : `Admin`, `Comptable`, `Consultation`.
    pub role: String,
    /// Company ID — lié au user au moment du login (Story 6.2).
    pub company_id: i64,
    /// Issued at — unix timestamp (seconds).
    pub iat: i64,
    /// Expires at — unix timestamp (seconds).
    pub exp: i64,
}

/// Story v0172-session (0.17.3, #876, C-v0172s-43) — les revendications d'un
/// jeton de **session** : celles de [`Claims`], plus l'échéance d'inactivité
/// `idle_exp` (secondes Unix), copie de `refresh_tokens.expires_at`.
///
/// [`Claims`] n'est pas modifiée (les tests qui la construisent en littéral
/// restent intacts) : un jeton qui ne porte que `Claims` — forgé par un test,
/// ou émis par une version antérieure — se décode avec `idle_exp = None`, et
/// reste accepté jusqu'à son `exp`. Le middleware ([`decode_session`]) refuse
/// sans tolérance un jeton dont l'`idle_exp` est passée.
#[derive(Debug, Serialize, Deserialize)]
pub struct SessionClaims {
    /// Les revendications ordinaires, à plat dans le jeton.
    #[serde(flatten)]
    pub claims: Claims,
    /// Échéance d'inactivité de la session (secondes Unix), `None` pour un
    /// jeton sans échéance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_exp: Option<i64>,
    /// Story 2067a — session « rester connecté » : `idle_exp` porte alors
    /// l'échéance **absolue**. Absente des jetons ordinaires et de ceux d'avant la
    /// 0.27 (se décode `false`, `#[serde(default)]`), non sérialisée si fausse.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub remember: bool,
}

/// Clé de signature HMAC tirée du secret. `jsonwebtoken` 12 refuse un secret
/// vide (`InvalidKeyFormat`) : l'erreur devient `AppError::Internal`, faute du
/// serveur, sans panique. En production le secret compte au moins 32 octets
/// (refus au démarrage, `ConfigError::WeakJwtSecret`) : ce chemin ne sert que de
/// garde.
fn cle_hmac_encodage(secret: &[u8]) -> Result<EncodingKey, AppError> {
    EncodingKey::from_secret(secret).map_err(|e| AppError::Internal(format!("jwt key: {e}")))
}

/// Clé de vérification HMAC tirée du secret, même règle que
/// [`cle_hmac_encodage`] : un secret invalide est une faute du serveur
/// (`AppError::Internal`), non du client.
fn cle_hmac_decodage(secret: &[u8]) -> Result<DecodingKey, AppError> {
    DecodingKey::from_secret(secret).map_err(|e| AppError::Internal(format!("jwt key: {e}")))
}

/// Encode un JWT HS256 **sans échéance d'inactivité**.
///
/// Force `Algorithm::HS256` explicitement (pas `Header::default()`)
/// pour éviter toute attaque via `alg: none`.
///
/// Story 6.2: `company_id` paramètre ajouté (multi-tenant scoping).
/// Story v0172-session (C-v0172s-43) : réservé aux tests — tout site de
/// production passe par [`encode_session`], dont l'échéance est obligatoire,
/// si bien qu'un oubli ne compile pas.
#[cfg(test)]
pub fn encode(
    user_id: i64,
    role: Role,
    company_id: i64,
    secret: &[u8],
    lifetime: TimeDelta,
) -> Result<String, AppError> {
    let now = Utc::now();
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.as_str().to_owned(),
        company_id,
        iat: now.timestamp(),
        exp: (now + lifetime).timestamp(),
    };

    jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &cle_hmac_encodage(secret)?,
    )
    .map_err(|e| AppError::Internal(format!("jwt encode: {e}")))
}

/// Encode un jeton de session (HS256) : `exp = now + lifetime` et l'échéance
/// d'inactivité `idle_exp` (secondes Unix), **obligatoire**.
pub fn encode_session(
    user_id: i64,
    role: Role,
    company_id: i64,
    secret: &[u8],
    lifetime: TimeDelta,
    idle_exp: i64,
    remember: bool,
) -> Result<String, AppError> {
    let now = Utc::now();
    encode_session_claims(
        &SessionClaims {
            claims: Claims {
                sub: user_id.to_string(),
                role: role.as_str().to_owned(),
                company_id,
                iat: now.timestamp(),
                exp: (now + lifetime).timestamp(),
            },
            idle_exp: Some(idle_exp),
            remember,
        },
        secret,
    )
}

/// Encode des revendications de session déjà construites — partagé par
/// [`encode_session`] et le battement d'activité, qui réémet un jeton au même
/// `exp` que celui qu'on lui présente.
pub fn encode_session_claims(claims: &SessionClaims, secret: &[u8]) -> Result<String, AppError> {
    jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        claims,
        &cle_hmac_encodage(secret)?,
    )
    .map_err(|e| AppError::Internal(format!("jwt encode: {e}")))
}

/// Décode et valide un JWT HS256, revendications de session comprises.
///
/// - Algo HS256 forcé (protection `alg: none`).
/// - `leeway = 60s` pour absorber le clock drift NTP — sur `exp` seulement :
///   `idle_exp` n'est **pas** contrôlée ici, mais par l'appelant, sans
///   tolérance.
/// - Claims `exp`, `sub`, `iat`, `company_id` obligatoires ; `idle_exp`
///   facultative.
/// - Erreurs : jeton invalide, expiré ou mal signé → `AppError::Unauthenticated` ;
///   clé HMAC refusée par la bibliothèque (secret vide) → `AppError::Internal`.
pub fn decode_session(token: &str, secret: &[u8]) -> Result<SessionClaims, AppError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.leeway = 60; // Tolérance clock drift NTP
    validation.required_spec_claims = REQUIRED_SPEC_CLAIMS.clone();

    let cle = cle_hmac_decodage(secret)?;
    jsonwebtoken::decode::<SessionClaims>(token, &cle, &validation)
        .map(|data| data.claims)
        .map_err(|e| AppError::Unauthenticated(format!("jwt decode: {e}")))
}

/// Décode et valide un JWT HS256 ([`decode_session`], sans l'échéance
/// d'inactivité).
///
/// Réservé aux tests (revue de code P1, S-B5/S-E7), comme [`encode`] : un
/// point d'authentification de production qui l'appellerait ignorerait
/// `idle_exp` sans bruit ; il doit passer par [`decode_session`] et contrôler
/// l'échéance, comme `middleware::auth`.
#[cfg(test)]
pub fn decode(token: &str, secret: &[u8]) -> Result<Claims, AppError> {
    decode_session(token, secret).map(|s| s.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

    #[test]
    fn encode_decode_round_trip() {
        let token = encode(42, Role::Comptable, 7, TEST_SECRET, TimeDelta::minutes(15))
            .expect("encode should succeed");

        let claims = decode(&token, TEST_SECRET).expect("decode should succeed");
        assert_eq!(claims.sub, "42");
        assert_eq!(claims.role, "Comptable");
        assert_eq!(claims.company_id, 7);
        // `exp` doit être dans ~15 minutes (tolérance 60s)
        let now = Utc::now().timestamp();
        let expected_exp = now + 15 * 60;
        assert!((claims.exp - expected_exp).abs() < 5);
    }

    /// Story v0172-session (C-v0172s-43) — forme de `SessionClaims` : aller-retour
    /// avec `idle_exp`, et un jeton `Claims` seul se décode avec `None`.
    #[test]
    fn session_claims_round_trip_with_and_without_idle_exp() {
        let token = encode_session(
            42,
            Role::Comptable,
            7,
            TEST_SECRET,
            TimeDelta::minutes(15),
            1_900_000_000,
            false,
        )
        .unwrap();
        let s = decode_session(&token, TEST_SECRET).unwrap();
        assert_eq!(s.idle_exp, Some(1_900_000_000));
        assert_eq!(s.claims.sub, "42");
        assert_eq!(s.claims.company_id, 7);
        // La revendication est à plat dans le jeton, sous ce nom.
        let payload: serde_json::Value = serde_json::to_value(&s).unwrap();
        assert_eq!(payload["idle_exp"], 1_900_000_000);
        assert_eq!(payload["sub"], "42");

        let ancien = encode(42, Role::Comptable, 7, TEST_SECRET, TimeDelta::minutes(15)).unwrap();
        let s = decode_session(&ancien, TEST_SECRET).unwrap();
        assert_eq!(s.idle_exp, None, "jeton sans idle_exp");
        let sans = SessionClaims {
            claims: s.claims,
            idle_exp: None,
            remember: false,
        };
        assert!(
            serde_json::to_value(&sans)
                .unwrap()
                .get("idle_exp")
                .is_none(),
            "idle_exp absente n'est pas sérialisée"
        );
    }

    /// Story 2067a (T-21, AC 12, M10) — un jeton émis par la 0.26.1 (sans `remember`)
    /// se décode `remember = false` ; un jeton marqué porte et rend la revendication ;
    /// un jeton ordinaire ne la sérialise pas.
    #[test]
    fn jeton_sans_remember_se_decode_faux() {
        let ancien = encode(42, Role::Comptable, 7, TEST_SECRET, TimeDelta::minutes(15)).unwrap();
        assert!(!decode_session(&ancien, TEST_SECRET).unwrap().remember);
        // Un jeton de 0.26.1 avec `idle_exp` mais sans `remember`.
        let ordinaire = encode_session(
            42,
            Role::Comptable,
            7,
            TEST_SECRET,
            TimeDelta::minutes(15),
            1_900_000_000,
            false,
        )
        .unwrap();
        let s = decode_session(&ordinaire, TEST_SECRET).unwrap();
        assert!(!s.remember);
        assert!(
            serde_json::to_value(&s).unwrap().get("remember").is_none(),
            "remember fausse n'est pas sérialisée"
        );
        let marque = encode_session(
            42,
            Role::Comptable,
            7,
            TEST_SECRET,
            TimeDelta::minutes(15),
            1_900_000_000,
            true,
        )
        .unwrap();
        let s = decode_session(&marque, TEST_SECRET).unwrap();
        assert!(s.remember);
        assert_eq!(serde_json::to_value(&s).unwrap()["remember"], true);
    }

    #[test]
    fn decode_fails_on_wrong_secret() {
        let token = encode(1, Role::Admin, 5, TEST_SECRET, TimeDelta::minutes(15))
            .expect("encode should succeed");

        let wrong_secret = b"wrong-secret-32-bytes-minimum-padding-long-enough";
        let result = decode(&token, wrong_secret);
        assert!(matches!(result, Err(AppError::Unauthenticated(_))));
    }

    #[test]
    fn decode_fails_on_expired_token_beyond_leeway() {
        // lifetime négatif : token émis maintenant, expiré il y a 120s
        let token = encode(1, Role::Admin, 5, TEST_SECRET, TimeDelta::seconds(-120))
            .expect("encode should succeed");

        let result = decode(&token, TEST_SECRET);
        assert!(
            matches!(result, Err(AppError::Unauthenticated(_))),
            "expired token beyond leeway should fail, got {:?}",
            result
        );
    }

    #[test]
    fn decode_succeeds_on_expired_token_within_leeway() {
        // Token expiré il y a 30s, dans le leeway 60s → doit passer
        let token = encode(1, Role::Admin, 5, TEST_SECRET, TimeDelta::seconds(-30))
            .expect("encode should succeed");

        let result = decode(&token, TEST_SECRET);
        assert!(
            result.is_ok(),
            "expired token within leeway should succeed, got {:?}",
            result
        );
    }

    #[test]
    fn decode_fails_on_garbage_token() {
        let result = decode("not-a-jwt", TEST_SECRET);
        assert!(matches!(result, Err(AppError::Unauthenticated(_))));
    }

    #[test]
    fn decode_succeeds_but_sub_is_parseable_as_i64() {
        let token = encode(
            9999,
            Role::Consultation,
            5,
            TEST_SECRET,
            TimeDelta::minutes(5),
        )
        .expect("encode should succeed");

        let claims = decode(&token, TEST_SECRET).expect("decode should succeed");
        let user_id: i64 = claims.sub.parse().expect("sub should parse as i64");
        assert_eq!(user_id, 9999);
    }

    #[test]
    fn encode_includes_company_id_in_claims() {
        let company_id = 123i64;
        let token = encode(
            1,
            Role::Admin,
            company_id,
            TEST_SECRET,
            TimeDelta::minutes(15),
        )
        .expect("encode should succeed");

        let claims = decode(&token, TEST_SECRET).expect("decode should succeed");
        assert_eq!(claims.company_id, company_id);
    }

    #[test]
    fn decode_fails_on_missing_company_id_claim() {
        // Manually craft a token without company_id claim (legacy token)
        let now = Utc::now();
        let legacy_claims = serde_json::json!({
            "sub": "1",
            "role": "Admin",
            "iat": now.timestamp(),
            "exp": (now + chrono::Duration::minutes(15)).timestamp(),
        });

        let token = jsonwebtoken::encode(
            &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256),
            &legacy_claims,
            &jsonwebtoken::EncodingKey::from_secret(TEST_SECRET).expect("secret de test"),
        )
        .expect("crafted token should encode");

        let result = decode(&token, TEST_SECRET);
        assert!(
            matches!(result, Err(AppError::Unauthenticated(_))),
            "token without company_id should fail, got {:?}",
            result
        );
    }

    /// Story 113-5 (AC3, #1383) — jetons **émis par `jsonwebtoken` 9.3.1** (secret
    /// `TEST_SECRET`, `exp` = 4102444800, an 2100), produits par
    /// `encode_session_claims` avant la montée de version et collés tels quels :
    /// une session ouverte avant la mise à jour reste valable après. Tue M1a.
    #[test]
    fn decode_session_lit_un_jeton_emis_par_la_9_3_1() {
        const SANS_IDLE: &str = "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI0MiIsInJvbGUiOiJDb21wdGFibGUiLCJjb21wYW55X2lkIjo3LCJpYXQiOjE3NjY0MDAwMDAsImV4cCI6NDEwMjQ0NDgwMH0.O_kIqD536k6-qumqs_ZsgLdOepd8g6eu1U1kmciYfZY";
        const AVEC_IDLE: &str = "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI0MiIsInJvbGUiOiJDb21wdGFibGUiLCJjb21wYW55X2lkIjo3LCJpYXQiOjE3NjY0MDAwMDAsImV4cCI6NDEwMjQ0NDgwMCwiaWRsZV9leHAiOjQxMDI0NDQwMDB9.BSqK7qcyxML_gqxnq_UeCjzakhfML3_5YR-szB7ozoA";
        const REMEMBER: &str = "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI0MiIsInJvbGUiOiJDb21wdGFibGUiLCJjb21wYW55X2lkIjo3LCJpYXQiOjE3NjY0MDAwMDAsImV4cCI6NDEwMjQ0NDgwMCwiaWRsZV9leHAiOjQxMDI0NDQwMDAsInJlbWVtYmVyIjp0cnVlfQ.ZIDt6FEI9ExbBuavsdxxZvmgH_-zfPlLAWctmEbMpFo";
        for (jeton, idle, remember) in [
            (SANS_IDLE, None, false),
            (AVEC_IDLE, Some(4_102_444_000), false),
            (REMEMBER, Some(4_102_444_000), true),
        ] {
            let s = decode_session(jeton, TEST_SECRET).expect("jeton de la 9.3.1 accepté");
            assert_eq!(s.claims.sub, "42");
            assert_eq!(s.claims.role, "Comptable");
            assert_eq!(s.claims.company_id, 7);
            assert_eq!(s.claims.iat, 1_766_400_000);
            assert_eq!(s.claims.exp, 4_102_444_800);
            assert_eq!(s.idle_exp, idle);
            assert_eq!(s.remember, remember);
        }
    }

    /// Story 113-5 (AC4) — un jeton signé en HS384 avec le bon secret est refusé :
    /// HS256 seul est admis. Tue M1b (`validation.algorithms` élargi à HS384).
    #[test]
    fn decode_session_refuse_un_jeton_hs384() {
        let now = Utc::now();
        let claims = Claims {
            sub: "1".into(),
            role: "Admin".into(),
            company_id: 5,
            iat: now.timestamp(),
            exp: (now + TimeDelta::minutes(15)).timestamp(),
        };
        let token = jsonwebtoken::encode(
            &Header::new(Algorithm::HS384),
            &claims,
            &EncodingKey::from_secret(TEST_SECRET).expect("secret de test"),
        )
        .expect("jeton HS384 encodé");
        let result = decode_session(&token, TEST_SECRET);
        assert!(
            matches!(result, Err(AppError::Unauthenticated(_))),
            "un jeton HS384 doit être refusé, reçu {result:?}"
        );
    }

    /// Story 113-5 (AC4) — le jeton de session porte l'en-tête HS256. Tue M4
    /// (`Header::new(Algorithm::HS512)` dans `encode_session_claims`).
    #[test]
    fn encode_session_emet_un_en_tete_hs256() {
        let token = encode_session(
            42,
            Role::Comptable,
            7,
            TEST_SECRET,
            TimeDelta::minutes(15),
            1_900_000_000,
            false,
        )
        .expect("encode_session");
        let header = jsonwebtoken::decode_header(&token).expect("en-tête lisible");
        assert_eq!(header.alg, Algorithm::HS256);
    }

    /// Story 113-5 (AC5) — un secret vide est une faute du serveur : l'encodage
    /// rend `AppError::Internal`, sans panique. Tue M6b.
    #[test]
    fn encode_session_claims_refuse_un_secret_vide() {
        let claims = SessionClaims {
            claims: Claims {
                sub: "42".into(),
                role: "Comptable".into(),
                company_id: 7,
                iat: 1_766_400_000,
                exp: 4_102_444_800,
            },
            idle_exp: None,
            remember: false,
        };
        let result = encode_session_claims(&claims, b"");
        assert!(
            matches!(result, Err(AppError::Internal(_))),
            "un secret vide doit rendre Internal, reçu {result:?}"
        );
    }

    /// Story 113-5 (AC5) — au décodage, un secret vide rend `AppError::Internal`
    /// (faute du serveur), et non `Unauthenticated` (faute du client). Tue M6a.
    #[test]
    fn decode_session_refuse_un_secret_vide() {
        let token = encode(42, Role::Comptable, 7, TEST_SECRET, TimeDelta::minutes(15))
            .expect("encode should succeed");
        let result = decode_session(&token, b"");
        assert!(
            matches!(result, Err(AppError::Internal(_))),
            "un secret vide doit rendre Internal, reçu {result:?}"
        );
    }
}
