//! Immeubles et objets — la part **pure** (Story 80-4a, #223).
//!
//! Un immeuble réunit des objets (logement, local, annexe), loués ou non. Ce
//! module dit ce qui est recevable à la saisie, sans base : il retire les blancs
//! de bord, réduit un texte facultatif vide à `None` et juge les bornes. Ce que
//! seule la base sait (unicité du nom ou du libellé, archivage) est jugé par le
//! dépôt.

use rust_decimal::Decimal;

use crate::text::is_invisible;

/// Longueur maximale (en caractères) du nom d'un immeuble et du libellé d'un
/// objet.
pub const MAX_NAME_LEN: usize = 150;
/// Longueur maximale de l'adresse d'un immeuble et de la description d'un objet.
pub const MAX_TEXT_LEN: usize = 500;
/// Nombre maximal de décimales d'une surface ou d'un volume.
pub const MAX_SCALE: u32 = 2;

/// Surface maximale, en m² : 9 999 999.99 (`DECIMAL(9,2)`).
pub fn max_floor_area() -> Decimal {
    Decimal::new(999_999_999, MAX_SCALE)
}

/// Volume maximal, en m³ : 99 999 999.99 (`DECIMAL(10,2)`).
pub fn max_volume() -> Decimal {
    Decimal::new(9_999_999_999, MAX_SCALE)
}

/// L'usage d'un objet ; il ne change aucun calcul.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UnitUsage {
    /// Logement.
    #[default]
    Dwelling,
    /// Local commercial.
    Commercial,
    /// Annexe (cave, garage, dépôt).
    Annex,
    /// Autre.
    Other,
}

impl UnitUsage {
    /// La valeur de l'API et de la colonne `building_units.unit_usage`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dwelling => "dwelling",
            Self::Commercial => "commercial",
            Self::Annex => "annex",
            Self::Other => "other",
        }
    }

    /// L'usage que nomme `s`, casse comprise ; `None` s'il est inconnu.
    pub fn parse(s: &str) -> Option<Self> {
        [Self::Dwelling, Self::Commercial, Self::Annex, Self::Other]
            .into_iter()
            .find(|u| u.as_str() == s)
    }
}

/// Un champ refusé ; `field` est son nom JSON.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildingRuleError {
    /// Un champ de l'immeuble (`name`, `address`).
    Building {
        /// Nom JSON du champ.
        field: &'static str,
    },
    /// Un champ de l'objet (`label`, `usage`, `description`, `floorArea`,
    /// `volume`).
    Unit {
        /// Nom JSON du champ.
        field: &'static str,
    },
}

impl BuildingRuleError {
    /// Le code d'erreur de l'API.
    pub fn code(self) -> &'static str {
        match self {
            Self::Building { .. } => "BUILDING_FIELD_INVALID",
            Self::Unit { .. } => "BUILDING_UNIT_FIELD_INVALID",
        }
    }

    /// Le nom JSON du champ refusé.
    pub fn field(self) -> &'static str {
        match self {
            Self::Building { field } | Self::Unit { field } => field,
        }
    }
}

/// Les champs d'un immeuble, normalisés et recevables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildingFields {
    /// Nom, unique dans la société.
    pub name: String,
    /// Adresse, texte libre.
    pub address: Option<String>,
}

impl BuildingFields {
    /// Normalise et juge les champs reçus ; rend le premier refus.
    pub fn new(name: &str, address: Option<&str>) -> Result<Self, BuildingRuleError> {
        let refus = |field| BuildingRuleError::Building { field };
        Ok(Self {
            name: required_name(name).ok_or(refus("name"))?,
            address: optional_text(address).map_err(|()| refus("address"))?,
        })
    }
}

/// Les champs d'un objet, normalisés et recevables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildingUnitFields {
    /// Libellé, unique dans l'immeuble.
    pub label: String,
    /// Usage.
    pub usage: UnitUsage,
    /// Ce que l'objet comprend (places de parc, cave), texte libre.
    pub description: Option<String>,
    /// Surface, en m².
    pub floor_area: Option<Decimal>,
    /// Volume, en m³.
    pub volume: Option<Decimal>,
}

impl BuildingUnitFields {
    /// Normalise et juge les champs reçus ; rend le premier refus. Un usage
    /// absent est un logement.
    pub fn new(
        label: &str,
        usage: Option<&str>,
        description: Option<&str>,
        floor_area: Option<Decimal>,
        volume: Option<Decimal>,
    ) -> Result<Self, BuildingRuleError> {
        let refus = |field| BuildingRuleError::Unit { field };
        let fields = Self {
            label: required_name(label).ok_or(refus("label"))?,
            usage: match usage {
                None => UnitUsage::default(),
                Some(u) => UnitUsage::parse(u).ok_or(refus("usage"))?,
            },
            description: optional_text(description).map_err(|()| refus("description"))?,
            floor_area,
            volume,
        };
        if floor_area.is_some_and(|v| !measure_ok(v, max_floor_area())) {
            return Err(refus("floorArea"));
        }
        if volume.is_some_and(|v| !measure_ok(v, max_volume())) {
            return Err(refus("volume"));
        }
        Ok(fields)
    }
}

/// Un nom ou un libellé sans ses blancs de bord ; `None` s'il est vide, trop
/// long, ou fait de seuls caractères invisibles ([`is_invisible`] : `trim`
/// garde un U+200B, et le nom serait vide à l'écran).
fn required_name(s: &str) -> Option<String> {
    let s = s.trim();
    if s.chars().all(is_invisible) {
        return None;
    }
    (1..=MAX_NAME_LEN)
        .contains(&s.chars().count())
        .then(|| s.to_string())
}

/// Un texte facultatif sans ses blancs de bord ; vide → `None`, trop long →
/// `Err`.
fn optional_text(s: Option<&str>) -> Result<Option<String>, ()> {
    match s.map(str::trim) {
        None | Some("") => Ok(None),
        Some(t) if t.chars().count() > MAX_TEXT_LEN => Err(()),
        Some(t) => Ok(Some(t.to_string())),
    }
}

/// `true` si `v` est une mesure admise : supérieure à zéro, au plus `max`, deux
/// décimales au plus — jugées sur la valeur (`85.500` en compte une).
fn measure_ok(v: Decimal, max: Decimal) -> bool {
    v > Decimal::ZERO && v <= max && v.normalize().scale() <= MAX_SCALE
}

#[cfg(test)]
mod tests;
