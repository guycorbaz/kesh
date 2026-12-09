//! Extracteurs de corps JSON partagés — Story v016-2a (#816), Story 94-5 (#829).
//!
//! La macro [`impl_validation_extractor`] vivait dans `routes/bank_accounts.rs`
//! (Story 8-5a-zero), locale à ce fichier. Elle en est **extraite**, sans
//! changement de comportement, pour servir aussi la saisie d'un relevé à la main
//! (`routes/bank_statements_manual.rs`) — décision de l'orchestrateur à la
//! validation P3 de la v016-2a (C-v016-2-19, a). Les copies du dépôt
//! (`routes/reconciliation.rs`, `routes/provider_accept.rs`, `routes/test_endpoints.rs`)
//! sont réunies (#829) : elles lisent [`message_de_rejet`] et gardent leur message de
//! corps. `routes/email_test.rs::rejet_du_corps` reste une **forme propre** (son `413`
//! distinct, corps trop volumineux) : angle mort assumé, non une copie.
//!
//! **Une seule règle** : tout rejet du corps — JSON illisible, champ requis absent
//! ou d'un autre type, `Content-Type` absent, corps au-delà de la limite
//! (`DefaultBodyLimit`) — rend `400 VALIDATION_ERROR` (`AppError::Validation`),
//! et non le `422` natif d'Axum 0.8, statut des refus métier.

use axum::extract::rejection::JsonRejection;

use crate::errors::AppError;

/// Le message d'un rejet de corps JSON, par les trois bras communs : corps illisible
/// ou champ requis absent (`JsonDataError`, `JsonSyntaxError`) → `message_corps()`,
/// propre à chaque extracteur ; `Content-Type` absent → « Content-Type attendu :
/// application/json » ; tout autre rejet → message générique (les détails, que le
/// `Display` d'un `BytesRejection` pourrait emprunter à hyper/h2, vont au journal, avec
/// le nom de l'`extracteur`).
pub(crate) fn message_de_rejet(
    rej: &JsonRejection,
    extracteur: &str,
    message_corps: impl FnOnce() -> String,
) -> String {
    match rej {
        JsonRejection::JsonDataError(_) | JsonRejection::JsonSyntaxError(_) => message_corps(),
        JsonRejection::MissingJsonContentType(_) => {
            "Content-Type attendu : application/json".to_string()
        }
        _ => {
            tracing::warn!(
                rejection = %rej,
                extracteur,
                "BodyExtractor: unhandled JsonRejection variant"
            );
            "requête invalide (corps non-parsable)".to_string()
        }
    }
}

/// [`message_de_rejet`] en `AppError::Validation` (`400 VALIDATION_ERROR`).
pub(crate) fn rejet_json(
    rej: &JsonRejection,
    extracteur: &str,
    message_corps: impl FnOnce() -> String,
) -> AppError {
    AppError::Validation(message_de_rejet(rej, extracteur, message_corps))
}

/// Déclare un extracteur `$extractor(pub $body)` qui désérialise le corps JSON
/// en `$body` et convertit tout rejet en `AppError::Validation` (`400`).
/// `$field_doc` décrit les champs attendus dans le message d'erreur.
macro_rules! impl_validation_extractor {
    ($extractor:ident, $body:ty, $field_doc:expr) => {
        pub struct $extractor(pub $body);

        impl<S> ::axum::extract::FromRequest<S> for $extractor
        where
            S: Send + Sync,
        {
            type Rejection = ::axum::response::Response;

            async fn from_request(
                req: ::axum::extract::Request,
                state: &S,
            ) -> Result<Self, Self::Rejection> {
                use ::axum::response::IntoResponse;
                match ::axum::Json::<$body>::from_request(req, state).await {
                    Ok(::axum::Json(body)) => Ok(Self(body)),
                    Err(rej) => {
                        Err(
                            $crate::extractors::rejet_json(&rej, stringify!($extractor), || {
                                format!(
                                    "corps JSON malformé ou champ requis manquant ({})",
                                    $field_doc
                                )
                            })
                            .into_response(),
                        )
                    }
                }
            }
        }
    };
}

pub(crate) use impl_validation_extractor;

/// Désérialise un champ en distinguant **absent** de **`null`**.
///
/// `Option<Option<T>>` seul ne suffit pas : serde mappe `null` sur le `None`
/// **externe**, rendant les deux cas indiscernables. En déléguant à
/// `Option<T>` puis en enveloppant systématiquement dans `Some`, on obtient
/// `None` uniquement quand serde n'appelle pas ce désérialiseur — c'est-à-dire
/// quand la clé est absente (grâce à `#[serde(default)]`).
///
/// Déplacé de `routes/accounts.rs` par la Story 82-2a (DRY) : le geste
/// « attributs de ligne » l'emploie aussi (`description`, `vat`, `projectId`).
pub(crate) fn present_or_null<'de, T, D>(de: D) -> Result<Option<Option<T>>, D::Error>
where
    T: serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    <Option<T> as serde::Deserialize>::deserialize(de).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::Json;
    use axum::body::Body;
    use axum::extract::{FromRequest, Request};

    #[derive(Debug, serde::Deserialize)]
    struct Corps {
        #[allow(dead_code)]
        a: i32,
    }

    /// `JsonRejection` n'est pas constructible hors d'axum : chaque bras se produit par
    /// `Json::<T>::from_request` sur une `Request` fabriquée.
    async fn rejet(req: Request) -> JsonRejection {
        match Json::<Corps>::from_request(req, &()).await {
            Err(rej) => rej,
            Ok(_) => panic!("le corps aurait dû être rejeté"),
        }
    }

    fn requete(content_type: Option<&str>, corps: &'static str) -> Request {
        let mut b = Request::builder().method("POST").uri("/");
        if let Some(ct) = content_type {
            b = b.header("content-type", ct);
        }
        b.body(Body::from(corps)).unwrap()
    }

    /// #829 — bras « corps illisible » : syntaxe JSON fausse, puis champ requis absent.
    #[tokio::test]
    async fn message_de_rejet_corps_illisible_rend_le_message_du_corps() {
        for corps in ["{pas du json", "{\"b\": 1}"] {
            let rej = rejet(requete(Some("application/json"), corps)).await;
            let m = message_de_rejet(&rej, "Essai", || "MESSAGE DU CORPS".to_string());
            assert_eq!(m, "MESSAGE DU CORPS", "{corps}");
        }
    }

    /// #829 — bras `Content-Type` absent : le message commun, sans appeler `message_corps`.
    #[tokio::test]
    async fn message_de_rejet_sans_content_type() {
        let rej = rejet(requete(None, "{\"a\": 1}")).await;
        let m = message_de_rejet(&rej, "Essai", || {
            panic!("message_corps ne doit pas être lu")
        });
        assert_eq!(m, "Content-Type attendu : application/json");
    }

    /// #829 — bras « autre » : un corps qui échoue à la lecture (au-delà d'une limite) ;
    /// message générique, sans détail interne.
    #[tokio::test]
    async fn message_de_rejet_autre_rend_le_message_generique() {
        let corps = http_body_util::Limited::new(Body::from("{\"a\": 1}"), 2);
        let req = Request::builder()
            .method("POST")
            .uri("/")
            .header("content-type", "application/json")
            .body(Body::new(corps))
            .unwrap();
        let rej = rejet(req).await;
        assert!(matches!(rej, JsonRejection::BytesRejection(_)), "{rej:?}");
        let m = message_de_rejet(&rej, "Essai", || {
            panic!("message_corps ne doit pas être lu")
        });
        assert_eq!(m, "requête invalide (corps non-parsable)");
    }

    /// #829 — `rejet_json` rend `AppError::Validation` avec ce même message.
    #[tokio::test]
    async fn rejet_json_est_une_validation() {
        let rej = rejet(requete(None, "{}")).await;
        match rejet_json(&rej, "Essai", String::new) {
            AppError::Validation(m) => assert_eq!(m, "Content-Type attendu : application/json"),
            autre => panic!("Validation attendue : {autre:?}"),
        }
    }
}
