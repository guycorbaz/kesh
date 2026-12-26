//! Entités des immeubles et de leurs objets (Story 80-4a, #223).
//!
//! Un objet ne porte pas de société : il est à celle de son immeuble. Les
//! champs à écrire, déjà normalisés et jugés, sont ceux de
//! [`kesh_core::buildings`].

use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Un immeuble persisté.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Building {
    pub id: i64,
    pub company_id: i64,
    /// Unique dans la société, archivés compris (collation de la base).
    pub name: String,
    pub address: Option<String>,
    pub active: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Un objet persisté.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct BuildingUnit {
    pub id: i64,
    /// Ne change jamais.
    pub building_id: i64,
    /// Unique dans l'immeuble, archivés compris (collation de la base).
    pub label: String,
    /// `dwelling`, `commercial`, `annex` ou `other`
    /// ([`kesh_core::buildings::UnitUsage`]) ; l'API le nomme `usage`.
    pub unit_usage: String,
    pub description: Option<String>,
    /// En m².
    pub floor_area: Option<Decimal>,
    /// En m³.
    pub volume: Option<Decimal>,
    pub active: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Un immeuble lu avec le nombre de ses objets, archivés compris.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct BuildingWithCount {
    #[sqlx(flatten)]
    pub building: Building,
    pub unit_count: i64,
}

/// Un objet lu avec le nom et l'état de son immeuble.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct BuildingUnitWithBuilding {
    #[sqlx(flatten)]
    pub unit: BuildingUnit,
    pub building_name: String,
    pub building_active: bool,
}
