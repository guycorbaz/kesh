//! Désérialisation d'un champ à **trois états** (absent, `null`, valeur).
//!
//! Déplacé de `kesh-api` (`helpers.rs`, Story 19-5) par la Story 82-5a
//! (C-82-5-15) pour servir aussi `kesh-reconciliation` (le champ `vatCodeId`
//! des propositions d'acceptation) : une seule définition, que `kesh-api`
//! ré-exporte.

/// Deserializer « double option » : distingue un champ **absent** (→ `None`)
/// d'un champ **présent à `null`** (→ `Some(None)`). Sans lui, serde replie
/// `null` sur le `None` externe. À combiner avec `#[serde(default)]` pour le cas
/// absent :
///
/// ```
/// #[derive(serde::Deserialize)]
/// struct Corps {
///     #[serde(default, deserialize_with = "kesh_core::serde_option::double_option")]
///     champ: Option<Option<i64>>,
/// }
/// let absent: Corps = serde_json::from_str("{}").unwrap();
/// let nul: Corps = serde_json::from_str(r#"{"champ":null}"#).unwrap();
/// let valeur: Corps = serde_json::from_str(r#"{"champ":3}"#).unwrap();
/// assert_eq!(absent.champ, None);
/// assert_eq!(nul.champ, Some(None));
/// assert_eq!(valeur.champ, Some(Some(3)));
/// ```
pub fn double_option<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    serde::Deserialize::deserialize(deserializer).map(Some)
}
