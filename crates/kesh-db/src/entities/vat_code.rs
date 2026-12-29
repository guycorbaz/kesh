//! Entités `VatCode` et `VatCodeEquivalence` : les codes TVA d'une société
//! (Story tva1-1a, #394).
//!
//! Un code dit ce qu'est l'opération pour le formulaire de l'AFC (genre `kind`,
//! chiffre `form_box`) ; le taux en découle à la date par la catégorie datée de
//! `vat_rates` (`rate_category`). Règles de cohérence :
//! `kesh_core::accounting::vat_codes::valider_code`.
//!
//! `kind` et `method` sont lus en `String` (et non en énumération) pour qu'une
//! valeur inconnue ne casse jamais le décodage ; [`VatCode::kind`] et
//! [`VatCode::methods`] les convertissent.
//!
//! Story 81-1c : un code porte sa **juridiction** (`jurisdiction`, `CH` pour le
//! décompte suisse ; [`VatCode::juridiction`]). `form_box` est, pour **tout**
//! code, le **chiffre du décompte suisse** (fixe ; `None` quand il se déduit du
//! taux à la date, `kesh_core::accounting::vat_chiffres`).

use chrono::NaiveDateTime;
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_codes::{MethodSet, VatCodeKind, VatMethod};
use rust_decimal::Decimal;

/// Code TVA persisté, scopé `company_id`.
///
/// **Pas de dérivation `Serialize`** (comme `VatRate`) : toute exposition REST
/// passe par la projection de `routes/vat_codes`, qui ne rend jamais `companyId`.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct VatCode {
    pub id: i64,
    pub company_id: i64,
    pub code: String,
    pub label: String,
    pub kind: String,
    /// Chiffre fixe du décompte suisse, quelle que soit la juridiction ; `None`
    /// pour un chiffre déduit du taux à la date ou un régime sans chiffre.
    pub form_box: Option<i16>,
    pub rate_category: Option<String>,
    pub valid_effective: bool,
    pub valid_net_tax_rate: bool,
    pub valid_flat_rate: bool,
    pub deductible_pct: Decimal,
    pub active: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    /// Juridiction du code (`CH` = décompte suisse ; Story 81-1c).
    pub jurisdiction: String,
    /// Attribut « autoliquidation par le preneur » (Story 85-6b1) : le code propose
    /// la case de la facture.
    pub reverse_charge: bool,
    /// Code d'activité (Story 86-1a) : l'activité TVA dont le taux net de
    /// l'année sert au décompte, en TDFN ou au taux forfaitaire ; le taux de la
    /// ligne reste le taux légal de `rate_category` (le taux net ne s'applique
    /// jamais sur un document : art. 37 LTVA). `None` hors de ces méthodes.
    pub activity_id: Option<i64>,
}

impl VatCode {
    /// La juridiction, si elle est bien formée (la base n'admet que deux
    /// lettres majuscules).
    pub fn juridiction(&self) -> Option<Juridiction> {
        self.jurisdiction.parse().ok()
    }

    /// Le genre, s'il est connu (la base n'admet que les cinq genres).
    pub fn kind(&self) -> Option<VatCodeKind> {
        self.kind.parse().ok()
    }

    /// L'ensemble des méthodes de validité.
    pub fn methods(&self) -> MethodSet {
        MethodSet {
            effective: self.valid_effective,
            net_tax_rate: self.valid_net_tax_rate,
            flat_rate: self.valid_flat_rate,
        }
    }

    /// Le chiffre du formulaire en `u16` (la base le borne de 100 à 999).
    pub fn form_box_u16(&self) -> Option<u16> {
        self.form_box.and_then(|b| u16::try_from(b).ok())
    }
}

/// Équivalence d'un code : pour la méthode `method`, où le code n'est pas
/// valide, le code `equivalent_code_id` s'emploie à sa place.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct VatCodeEquivalence {
    pub id: i64,
    pub code_id: i64,
    pub method: String,
    pub equivalent_code_id: i64,
}

impl VatCodeEquivalence {
    /// La méthode, si elle est connue (la base n'admet que les trois méthodes).
    pub fn method(&self) -> Option<VatMethod> {
        self.method.parse().ok()
    }
}

/// Champs d'un code à créer ou à remplacer (`POST`, `PUT`), validés par
/// l'appelant (`valider_code`, catégorie existante, longueurs).
#[derive(Debug, Clone)]
pub struct VatCodeFields {
    /// Code, déjà rogné.
    pub code: String,
    pub label: String,
    pub kind: VatCodeKind,
    pub form_box: Option<u16>,
    pub rate_category: Option<String>,
    pub methods: MethodSet,
    pub deductible_pct: Decimal,
    pub active: bool,
    /// Attribut d'autoliquidation (Story 85-6b1, règle de `valider_code`).
    pub reverse_charge: bool,
    /// Code d'activité (Story 86-1a) ; sa règle est posée par `valider_code` en
    /// Story 86-1b. En attendant, les routes posent `None` à la création et
    /// gardent la valeur lue à la modification (C-1-18).
    pub activity_id: Option<i64>,
}
