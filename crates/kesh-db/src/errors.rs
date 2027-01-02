//! Erreurs de la couche de persistance.

use thiserror::Error;

use crate::entities::AccountType;

/// Story tva1-2a (#395) — la date qui juge les taux d'un refus
/// [`DbError::VatRatesNotValidAtDate`] (`details.basis`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VatRateBasis {
    /// La date du document (facture : création, modification, validation).
    DocumentDate,
    /// La date de la facture créditée (avoir, choix C-2-2).
    InvoiceDate,
    /// Le jour de Zurich (article : taux non échu au jour, choix C-2-3).
    Today,
}

impl VatRateBasis {
    /// La valeur côté API (`details.basis`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DocumentDate => "documentDate",
            Self::InvoiceDate => "invoiceDate",
            Self::Today => "today",
        }
    }
}

/// Story tva1-2a (#395) — un taux de TVA tel qu'un refus l'écrit
/// (`details.rates`, message) : **normalisé**, zéros de fin retirés, puis
/// complété à deux décimales, **sans arrondi** au-delà — `8.1`, `8.10`, `8.100`
/// → `8.10` ; `8.101`, `8.1010` → `8.101`. L'écriture ne dépend donc pas de la
/// graphie du premier de deux taux égaux qu'un `BTreeSet` garde.
pub fn taux_affiche(rate: &rust_decimal::Decimal) -> String {
    let mut n = rate.normalize();
    if n.scale() < 2 {
        n.rescale(2);
    }
    n.to_string()
}

/// Le champ d'un compte de différence de change refusé (Story 37-1, AC-3,
/// AC-4 bis) — `details.field` de `FX_ACCOUNT_INVALID`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FxAccountField {
    /// Compte des gains de change (`fxGainAccountId`).
    Gain,
    /// Compte des pertes de change (`fxLossAccountId`).
    Loss,
    /// Compte de conversion entre devises (`fxTransitAccountId`), réglage de
    /// la société seul.
    Transit,
}

impl FxAccountField {
    /// Le nom du champ côté API (`details.field`).
    pub fn as_api_field(self) -> &'static str {
        match self {
            Self::Gain => "fxGainAccountId",
            Self::Loss => "fxLossAccountId",
            Self::Transit => "fxTransitAccountId",
        }
    }
}

/// Raison du refus d'un compte de différence de change (Story 37-1, AC-3) —
/// `details.reason` de `FX_ACCOUNT_INVALID`. **Liste close**, reprise par la
/// 37-5 : aucune raison ne s'y ajoute sans changer le contrat de l'API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FxAccountReason {
    /// Champ requis absent (activation sans l'un des comptes, compte vidé
    /// alors que le mode est actif, paire de comptes propres incomplète).
    Missing,
    /// Identifiant posé alors que la société reste mono-devise.
    Unexpected,
    /// Comptes propres donnés à la **création** d'un compte sans devise, dans
    /// une société multi-devises (#1281). Même code d'API que
    /// [`Self::Unexpected`] (`unexpected`) : seul le message diffère, celui du
    /// mode mono-devise y serait faux.
    UnexpectedOnCreate,
    /// Compte introuvable ou d'une autre société (non distingués, anti-IDOR).
    Unknown,
    /// Compte archivé.
    Archived,
    /// Compte non imputable.
    NotPostable,
    /// Mauvais type : `Expense`/`Revenue` attendu pour les gains et pertes,
    /// `Asset`/`Liability` pour la conversion.
    AccountType,
    /// Le compte porte une devise étrangère : un compte de différence est en CHF.
    ForeignCurrency,
    /// Le compte est un compte de chiffre d'affaires (rôle `DefaultRevenue`,
    /// ou désigné `default_revenue_account_id` des réglages de facturation ou
    /// d'un article, ou compte du loyer d'un bail, Story 80-1a) — les gains de
    /// change n'y vont pas (CO 959b).
    RevenueAccount,
}

impl FxAccountReason {
    /// Le code de la raison côté API (`details.reason`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Unexpected | Self::UnexpectedOnCreate => "unexpected",
            Self::Unknown => "unknown",
            Self::Archived => "archived",
            Self::NotPostable => "notPostable",
            Self::AccountType => "accountType",
            Self::ForeignCurrency => "foreignCurrency",
            Self::RevenueAccount => "revenueAccount",
        }
    }

    /// La liste close, dans l'ordre où les gardes d'un compte sont jugées
    /// (après `missing` et `unexpected`, qui portent sur la forme du corps).
    /// [`Self::UnexpectedOnCreate`] n'y figure pas : elle partage le code
    /// `unexpected`.
    pub const ALL: [Self; 8] = [
        Self::Missing,
        Self::Unexpected,
        Self::Unknown,
        Self::Archived,
        Self::NotPostable,
        Self::AccountType,
        Self::ForeignCurrency,
        Self::RevenueAccount,
    ];
}

/// Pourquoi une référence à un code TVA est refusée (Story tva1-4a, AC-4,
/// AC-7) — porté par [`DbError::VatCodeReferenceRefused`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VatCodeReferenceReason {
    /// Code inexistant, d'une autre société (non distingués, anti-IDOR), ou
    /// supprimé entre-temps (1452 traduite).
    Unknown,
    /// Code inactif (sauf s'il est déjà le défaut du compte).
    Inactive,
}

/// Le motif d'un refus `ACCOUNT_GROUP_INVALID` de la route groupée du plan
/// (`POST /api/v1/accounts/groups`, Story 46-5a, AC-3) — `details.reason`.
/// Ce que ni la création ni la modification d'un compte ne contrôlent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccountGroupReason {
    /// Les membres d'une proposition sont de types différents.
    MixedTypes,
    /// Le groupe rattaché ou réutilisé est d'un autre type que ses membres.
    GroupTypeMismatch,
    /// Le numéro d'un groupe à créer est déjà porté, archivé compris.
    NumberTaken,
    /// Le compte d'un rattachement n'est pas un compte de groupe (inactif, ou
    /// sans sous-compte actif).
    NotAGroup,
    /// Le compte d'une réutilisation a des sous-comptes actifs ou n'est pas actif.
    NotReusable,
    /// Un membre figure deux fois dans la demande.
    AccountInTwoGroups,
    /// Le compte d'un rattachement ou d'une réutilisation est aussi membre d'une
    /// proposition de la demande.
    GroupIsMember,
    /// Le compte d'un rattachement ou d'une réutilisation est déjà visé par une
    /// proposition précédente de la demande (revue P1 de la 46-5a, L2).
    GroupInTwoProposals,
    /// Un membre est le compte même du rattachement ou de la réutilisation de
    /// sa proposition.
    MemberIsOwnGroup,
    /// Une proposition n'a aucun membre.
    Empty,
    /// Plus de 100 propositions, ou plus de 1000 membres, dans la demande.
    TooMany,
}

impl AccountGroupReason {
    /// Le code du motif côté API (`details.reason`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MixedTypes => "mixedTypes",
            Self::GroupTypeMismatch => "groupTypeMismatch",
            Self::NumberTaken => "numberTaken",
            Self::NotAGroup => "notAGroup",
            Self::NotReusable => "notReusable",
            Self::AccountInTwoGroups => "accountInTwoGroups",
            Self::GroupIsMember => "groupIsMember",
            Self::GroupInTwoProposals => "groupInTwoProposals",
            Self::MemberIsOwnGroup => "memberIsOwnGroup",
            Self::Empty => "empty",
            Self::TooMany => "tooMany",
        }
    }

    /// La liste close des onze motifs.
    pub const ALL: [Self; 11] = [
        Self::MixedTypes,
        Self::GroupTypeMismatch,
        Self::NumberTaken,
        Self::NotAGroup,
        Self::NotReusable,
        Self::AccountInTwoGroups,
        Self::GroupIsMember,
        Self::GroupInTwoProposals,
        Self::MemberIsOwnGroup,
        Self::Empty,
        Self::TooMany,
    ];
}

/// Raison du refus d'un compte miroir (Story 47-1, AC-4) — `details.reason` de
/// `MIRROR_ACCOUNT_INVALID`. **Liste close**, dans l'ordre où les règles sont
/// jugées par [`crate::repositories::accounts::check_mirror`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MirrorReason {
    /// La cible est le compte lui-même.
    SelfLink,
    /// Cible introuvable ou d'une autre société (non distingués, anti-IDOR).
    Unknown,
    /// Cible archivée.
    Archived,
    /// La cible n'est pas de l'autre côté du même rapport (actif ↔ passif,
    /// produit ↔ charge).
    AccountType,
    /// Le compte source porte un rôle de fonds propres (D8).
    Equity,
    /// La cible n'est pas un compte de présentation : imputable, ou porteuse
    /// d'un rôle, ou d'au moins une ligne d'écriture (C-47-1-2).
    NotPresentationAccount,
    /// La cible a des sous-comptes : un compte de groupe (Epic 46) n'est pas
    /// un compte miroir (revue d'intégration P1 de l'Epic 47, M-1).
    HasChildren,
    /// La cible a elle-même un miroir, ou la source est déjà le miroir d'un
    /// autre compte.
    Chain,
}

impl MirrorReason {
    /// Le code de la raison côté API (`details.reason`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SelfLink => "self",
            Self::Unknown => "unknown",
            Self::Archived => "archived",
            Self::AccountType => "accountType",
            Self::Equity => "equity",
            Self::NotPresentationAccount => "notPresentationAccount",
            Self::HasChildren => "hasChildren",
            Self::Chain => "chain",
        }
    }

    /// La liste close, dans l'ordre de jugement.
    pub const ALL: [Self; 8] = [
        Self::SelfLink,
        Self::Unknown,
        Self::Archived,
        Self::AccountType,
        Self::Equity,
        Self::NotPresentationAccount,
        Self::HasChildren,
        Self::Chain,
    ];
}

/// Le geste refusé sur un compte désigné comme miroir (Story 47-1, AC-5) —
/// `details.reason` de `ACCOUNT_IS_MIRROR`. **Liste close.**
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccountIsMirrorReason {
    /// L'archiver (`confirm_designated` ne le lève pas).
    Archive,
    /// Le rendre imputable.
    Postable,
    /// Le retyper.
    AccountType,
    /// Lui poser un rôle.
    Role,
    /// Lui donner un sous-compte (création sous lui, ou changement de parent
    /// vers lui) : un compte miroir ne devient pas un compte de groupe (revue
    /// d'intégration P1 de l'Epic 47, M-1).
    Child,
}

impl AccountIsMirrorReason {
    /// Le code de la raison côté API (`details.reason`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Archive => "archive",
            Self::Postable => "postable",
            Self::AccountType => "accountType",
            Self::Role => "role",
            Self::Child => "child",
        }
    }

    /// La liste close.
    pub const ALL: [Self; 5] = [
        Self::Archive,
        Self::Postable,
        Self::AccountType,
        Self::Role,
        Self::Child,
    ];
}

/// Un compte qui désigne un compte comme son miroir (Story 47-1, AC-5) —
/// `details.sources[]` de `ACCOUNT_IS_MIRROR`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MirrorSourceAccount {
    /// Identifiant du compte source.
    pub id: i64,
    /// Son numéro.
    pub number: String,
    /// Son nom.
    pub name: String,
    /// Actif ou archivé : une source archivée se réactive d'abord pour retirer
    /// le lien.
    pub active: bool,
}

/// La désignation qui fait d'un compte un compte de différence de change
/// (Story 37-1, AC-4, AC-4 bis) — `details.designation` de
/// `ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FxDesignation {
    /// Compte des gains de change (de la société ou propre à un compte en devise).
    Gain,
    /// Compte des pertes de change (de la société ou propre à un compte en devise).
    Loss,
    /// Compte de conversion entre devises (réglage de la société seul).
    Transit,
}

impl FxDesignation {
    /// Le code côté API (`details.designation`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gain => "gain",
            Self::Loss => "loss",
            Self::Transit => "transit",
        }
    }
}

/// Le site de configuration qui débite un compte en CHF et lui interdit une
/// devise (Story 37-1, AC-4) — `details` de `ACCOUNT_CURRENCY_IN_USE`.
///
/// Inventaire **clos** des sites de configuration : les quatorze rôles (dix
/// avant la Story tva1-4a, douze avant la 81-1c), les dix
/// colonnes désignées des réglages de facturation, le lien d'un compte
/// bancaire, le compte de produit par défaut d'un article, le compte du loyer
/// d'un bail (Story 80-1a) et la contrepartie d'une règle de réconciliation.
/// Un lien compte **quel que soit l'état** de l'objet qui désigne (archivé,
/// supprimé logiquement).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CurrencyUseSite {
    /// Le compte porte un rôle (`AccountRole::as_str`).
    Role(&'static str),
    /// Désigné dans les réglages de facturation (code de
    /// `DESIGNATED_ACCOUNT_COLUMNS`).
    InvoiceSettings(&'static str),
    /// Lié à un compte bancaire (`bank_accounts.journal_account_id`).
    BankAccount(i64),
    /// Compte de produit par défaut d'un article.
    Product(i64),
    /// Compte du loyer d'un bail, actif ou archivé (Story 80-1a).
    Lease(i64),
    /// Contrepartie d'une règle de réconciliation.
    ReconciliationRule(i64),
}

impl CurrencyUseSite {
    /// `details` de la réponse : `{ site, … }`.
    pub fn details(&self) -> serde_json::Value {
        match self {
            Self::Role(role) => serde_json::json!({ "site": "role", "role": role }),
            Self::InvoiceSettings(setting) => {
                serde_json::json!({ "site": "invoiceSettings", "setting": setting })
            }
            Self::BankAccount(id) => {
                serde_json::json!({ "site": "bankAccount", "bankAccountId": id })
            }
            Self::Product(id) => serde_json::json!({ "site": "product", "productId": id }),
            Self::Lease(id) => serde_json::json!({ "site": "lease", "leaseId": id }),
            Self::ReconciliationRule(id) => {
                serde_json::json!({ "site": "reconciliationRule", "ruleId": id })
            }
        }
    }
}

/// La désignation qui interdit à un compte de devenir **parent** (#1431) : un
/// compte que la facturation emploie doit rester imputable, et un sous-compte
/// actif le rendrait non imputable — la validation d'une facture ou d'un
/// règlement qui l'emploie serait alors refusée (`400 ACCOUNT_NOT_POSTABLE`),
/// sans que rien ne l'ait annoncé. Rendue par
/// [`DbError::AccountParentDesignated`] ; les codes de `details` reprennent
/// ceux de [`CurrencyUseSite`] (`invoiceSettings` avec `setting`, `product`
/// avec `productId`, `lease` avec `leaseId`). Inventaire clos : réglages de
/// facturation, article, bail (Story 80-1a), dans cet ordre de recherche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParentDesignation {
    /// Désigné dans les réglages de facturation (code de
    /// `DESIGNATED_ACCOUNT_COLUMNS` : `receivable`, `revenue`, `vatPayable`…).
    InvoiceSettings(&'static str),
    /// Compte de produit par défaut d'un article, actif ou archivé (le premier
    /// par identifiant).
    Product {
        /// Identifiant de l'article.
        product_id: i64,
        /// Nom de l'article, pour le message.
        product_name: String,
    },
    /// Compte du loyer d'un bail, actif ou archivé (le premier par
    /// identifiant ; Story 80-1a, F18). En boîte : deux chaînes de plus
    /// grossiraient toute `DbError` (et `AppError`, garde `result_large_err`).
    Lease(Box<LeaseDesignation>),
}

/// Le bail qui désigne un compte comme compte du loyer (Story 80-1a, F18) —
/// [`ParentDesignation::Lease`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaseDesignation {
    /// Identifiant de la fiche de bail.
    pub lease_id: i64,
    /// L'objet loué, « immeuble, objet », pour le message.
    pub object_label: String,
    /// Nom du locataire, pour distinguer deux baux du même objet.
    pub tenant_name: String,
    /// La fiche est active (`false` : archivée) — le message dit la marche
    /// selon l'état.
    pub active: bool,
}

impl DbError {
    /// Le refus d'un parent rendu par une **réactivation** (#1431) : les trois
    /// variantes qui nomment le sous-compte dans leur message
    /// ([`DbError::AccountParentBankLinked`], [`DbError::AccountParentDesignated`],
    /// [`DbError::AccountParentHasEntries`]) reçoivent `reactivated_number` ;
    /// toute autre erreur est rendue telle quelle. Les `details` ne changent pas.
    pub fn with_reactivated_number(self, number: &str) -> Self {
        match self {
            Self::AccountParentBankLinked {
                parent_account_id,
                parent_number,
                bank_account_id,
                bank_name,
                ..
            } => Self::AccountParentBankLinked {
                parent_account_id,
                parent_number,
                bank_account_id,
                bank_name,
                reactivated_number: Some(number.to_string()),
            },
            Self::AccountParentDesignated {
                parent_account_id,
                parent_number,
                designation,
                ..
            } => Self::AccountParentDesignated {
                parent_account_id,
                parent_number,
                designation,
                reactivated_number: Some(number.to_string()),
            },
            Self::AccountParentHasEntries {
                parent_account_id,
                parent_number,
                ..
            } => Self::AccountParentHasEntries {
                parent_account_id,
                parent_number,
                reactivated_number: Some(number.to_string()),
            },
            other => other,
        }
    }
}

impl ParentDesignation {
    /// La part propre à la désignation des `details` de la réponse :
    /// `{ designation: "invoiceSettings", setting }`, `{ designation:
    /// "product", productId, productName }` ou `{ designation: "lease",
    /// leaseId, objectLabel, tenantName, active }`.
    pub fn details(&self) -> serde_json::Value {
        match self {
            Self::InvoiceSettings(setting) => {
                serde_json::json!({ "designation": "invoiceSettings", "setting": setting })
            }
            Self::Product {
                product_id,
                product_name,
            } => serde_json::json!({
                "designation": "product",
                "productId": product_id,
                "productName": product_name,
            }),
            Self::Lease(l) => serde_json::json!({
                "designation": "lease",
                "leaseId": l.lease_id,
                "objectLabel": l.object_label,
                "tenantName": l.tenant_name,
                "active": l.active,
            }),
        }
    }
}

/// Raison du refus d'un compte de produit référencé par une ligne de facture
/// (Story 16-1a, #152 — décision D3).
///
/// Les quatre critères sont contrôlés à la **saisie** (création / modification
/// du brouillon) et **re-contrôlés au posting** (validation). Deux d'entre eux
/// ne sont couverts par aucune garde existante : `validate_lines_accounts_in_tx`
/// vérifie `active` inconditionnellement mais laisse passer `postable` (le flux
/// facture appelle `create_in_tx` avec `enforce_postable = false`) et ne
/// consulte **jamais** `account_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevenueAccountRejection {
    /// Compte inexistant, ou appartenant à une autre société (anti-IDOR — on
    /// ne distingue pas les deux cas, pour ne pas révéler l'existence d'un id).
    UnknownOrCrossCompany,
    /// Compte archivé (`active = FALSE`).
    Inactive,
    /// `account_type` différent de `Revenue` — un compte peut avoir été retypé
    /// par `accounts::update` après avoir été choisi sur une ligne.
    NotRevenue,
    /// Compte non imputable (`postable = FALSE`) **et** différent du compte de
    /// produit par défaut de la société, qui bénéficie de l'exemption D3-bis.
    NotPostable,
}

/// La raison de refuser un compte de la société comme compte de produit, sur
/// ses critères lus (Story 80-1a, extraite de la validation des lignes de
/// facture) — la plus bloquante d'abord : archivé, non `Revenue`, non imputable
/// sauf s'il est le compte de produit par défaut de la société (`is_default`,
/// exemption D3-bis). Le cas « introuvable ou d'une autre société » se juge
/// avant, chez l'appelant, qui n'a alors aucun critère à passer.
///
/// Appelée par la validation des lignes de facture et par la fiche de bail
/// (`is_default = false` : la fiche n'exempte aucun compte, F5).
pub fn revenue_account_rejection(
    active: bool,
    account_type: AccountType,
    postable: bool,
    is_default: bool,
) -> Option<RevenueAccountRejection> {
    if !active {
        Some(RevenueAccountRejection::Inactive)
    } else if account_type != AccountType::Revenue {
        Some(RevenueAccountRejection::NotRevenue)
    } else if !postable && !is_default {
        Some(RevenueAccountRejection::NotPostable)
    } else {
        None
    }
}

/// Pourquoi le compte du loyer d'une fiche de bail est refusé (Story 80-1a,
/// F5) — `details.reason` de `LEASE_ACCOUNT_INVALID`. Six raisons : les quatre
/// de [`RevenueAccountRejection`], la devise étrangère, et le compte de gains ou
/// de pertes de change désigné (CO 959b : un loyer n'est pas un gain de change).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaseAccountReason {
    /// Introuvable ou d'une autre société, archivé, non produit, non imputable.
    Rejection(RevenueAccountRejection),
    /// Le compte est tenu en devise étrangère.
    ForeignCurrency,
    /// Le compte est un compte de gains ou de pertes de change, de la société
    /// (`holder` vide) ou propre au compte en devise `holder` (`(id, numéro)`).
    FxDifference {
        /// Gains ou pertes.
        designation: FxDesignation,
        /// Le compte en devise qui le désigne, pour une désignation propre.
        holder: Option<(i64, String)>,
    },
}

impl LeaseAccountReason {
    /// La valeur de `details.reason`.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Rejection(RevenueAccountRejection::UnknownOrCrossCompany) => {
                "UNKNOWN_OR_CROSS_COMPANY"
            }
            Self::Rejection(RevenueAccountRejection::Inactive) => "INACTIVE",
            Self::Rejection(RevenueAccountRejection::NotRevenue) => "NOT_REVENUE",
            Self::Rejection(RevenueAccountRejection::NotPostable) => "NOT_POSTABLE",
            Self::ForeignCurrency => "FOREIGN_CURRENCY",
            Self::FxDifference { .. } => "FX_DIFFERENCE_ACCOUNT",
        }
    }
}

/// Les refus d'un immeuble ou d'un objet que décide le dépôt, dans sa
/// transaction (Story 80-4a) ; tous rendus en 409.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildingRefusal {
    /// Un autre immeuble de la société porte ce nom (`uq_buildings_company_name`).
    NameTaken,
    /// Un autre objet de l'immeuble porte ce libellé
    /// (`uq_building_units_building_label`).
    LabelTaken,
    /// L'immeuble est archivé : ni lui ne se modifie, ni aucun de ses objets ne
    /// s'ajoute, ne se modifie ou ne se réactive.
    BuildingArchived,
    /// L'immeuble est actif : il ne se réactive pas.
    BuildingNotArchived,
    /// L'objet est archivé : il ne se modifie pas.
    UnitArchived,
    /// L'objet est actif : il ne se réactive pas.
    UnitNotArchived,
    /// L'immeuble a des objets, archivés compris : il ne s'efface pas.
    InUse {
        /// Leur nombre.
        unit_count: i64,
    },
    /// Un bail, archivé compris, cite l'objet : il ne s'efface pas (Story 80-4b).
    UnitInUse {
        /// Le premier bail, par identifiant.
        lease_id: i64,
    },
}

impl BuildingRefusal {
    /// Le code d'erreur de l'API.
    pub fn code(self) -> &'static str {
        match self {
            Self::NameTaken => "BUILDING_NAME_TAKEN",
            Self::LabelTaken => "BUILDING_UNIT_LABEL_TAKEN",
            Self::BuildingArchived => "BUILDING_ARCHIVED",
            Self::BuildingNotArchived => "BUILDING_NOT_ARCHIVED",
            Self::UnitArchived => "BUILDING_UNIT_ARCHIVED",
            Self::UnitNotArchived => "BUILDING_UNIT_NOT_ARCHIVED",
            Self::InUse { .. } => "BUILDING_IN_USE",
            Self::UnitInUse { .. } => "BUILDING_UNIT_IN_USE",
        }
    }
}

/// Les refus d'une fiche de bail que décide le dépôt, dans sa transaction
/// (Story 80-1a) ; la route les rend sous les codes `LEASE_*`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaseRefusal {
    /// La fiche est archivée : elle ne se modifie ni ne s'archive (409
    /// `LEASE_ARCHIVED`).
    Archived,
    /// La fiche est active : elle ne se réactive pas (409 `LEASE_NOT_ARCHIVED`).
    NotArchived,
    /// Deux lignes de l'historique à la même date, vues par la contrainte
    /// `uq_lease_amounts_lease_date` (course que `kesh-core` n'a pas vue).
    RentDateDuplicate,
    /// Le compte du loyer est refusé.
    AccountInvalid(LeaseAccountReason),
    /// L'objet est introuvable, ou d'une autre société (400).
    UnitInvalid,
    /// L'objet, ou son immeuble, est archivé, à la création (400).
    UnitArchived,
    /// Le même refus à la réactivation d'une fiche (409 : l'état refuse, non un
    /// champ du corps).
    ReactivationUnitArchived {
        /// L'objet de la fiche.
        unit_id: i64,
    },
    /// Une autre fiche de l'objet partage un jour avec celle-ci : non archivée, ou
    /// archivée avec une facture de loyer non annulée (409). En boîte, comme
    /// [`ParentDesignation::Lease`].
    UnitOverlap(Box<LeaseOverlap>),
    /// Sur le brouillon d'une facture de bail, un champ que l'utilisateur ne change
    /// pas (Story 80-5a) : seuls le montant et la désignation des lignes se
    /// modifient (409).
    InvoiceFieldLocked {
        /// Nom JSON du champ (`lines` : une ligne ajoutée ou retirée).
        field: &'static str,
        /// Rang de la ligne, à partir de 1 ; `None` pour un champ d'en-tête.
        line: Option<usize>,
    },
    /// Une autre périodicité, ou un autre mois d'ancrage, alors que le lendemain de la
    /// dernière période facturée ne commence aucune période de la nouvelle grille
    /// (Story 80-5a-bis, 409).
    PeriodicityNotAtBoundary {
        /// Dernier jour facturé, quel que soit le statut de la facture.
        invoiced_through: chrono::NaiveDate,
    },
    /// Une personne du bail figure deux fois (Story 116-3), vue par la contrainte
    /// `uq_lease_parties_lease_contact` (course que la route n'a pas vue).
    PartyDuplicate {
        /// Rang de la personne dans la liste reçue, à partir de 0.
        index: usize,
    },
    /// Le contact d'une personne du bail n'existe plus (Story 116-3), vu par la clé
    /// étrangère `fk_lease_parties_contact`.
    PartyInvalid {
        /// Rang de la personne dans la liste reçue, à partir de 0.
        index: usize,
    },
}

/// Le bail qui occupe déjà l'objet ([`LeaseRefusal::UnitOverlap`]) : le premier
/// par date d'entrée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaseOverlap {
    /// Identifiant de la fiche.
    pub lease_id: i64,
    /// Nom du locataire.
    pub tenant_name: String,
    /// Date d'entrée.
    pub start_date: chrono::NaiveDate,
    /// Date de fin, `None` sans fin.
    pub end_date: Option<chrono::NaiveDate>,
    /// Pour un bail **archivé**, sa facture de loyer non annulée dont la période
    /// commence le plus tôt (Story 80-5a) ; `None` : le bail n'est pas archivé.
    pub archived_invoice_id: Option<i64>,
}

/// Une facture de loyer d'un bail (Story 80-5a).
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct FactureDeLoyer {
    /// Le bail.
    pub lease_id: i64,
    /// La facture.
    pub invoice_id: i64,
    /// Son statut (`draft`, `validated`, `cancelled`).
    pub status: String,
    /// Son numéro, `None` avant la première validation.
    pub invoice_number: Option<String>,
    /// Premier jour de sa période.
    pub period_start: chrono::NaiveDate,
    /// Dernier jour de sa période.
    pub period_end: chrono::NaiveDate,
}

/// Pourquoi une période d'un bail ne se facture pas (Story 80-5a) : un refus propre
/// à un bail du lot, que la route porte dans `failed[]`, jamais une erreur globale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusDePeriode {
    /// Une facture de loyer du bail commence déjà ce jour-là, quel que soit son
    /// statut ; `None` quand c'est `uq_invoices_lease_rent` qui l'a vue.
    DejaFacturee(Option<Box<FactureDeLoyer>>),
    /// Une facture de loyer du bail couvre une partie de la période.
    Chevauche(Box<FactureDeLoyer>),
}

impl LeaseRefusal {
    /// Le code d'erreur de l'API.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Archived => "LEASE_ARCHIVED",
            Self::NotArchived => "LEASE_NOT_ARCHIVED",
            Self::RentDateDuplicate => "LEASE_RENT_DATE_DUPLICATE",
            Self::AccountInvalid(_) => "LEASE_ACCOUNT_INVALID",
            Self::UnitInvalid => "LEASE_UNIT_INVALID",
            Self::UnitArchived | Self::ReactivationUnitArchived { .. } => "LEASE_UNIT_ARCHIVED",
            Self::UnitOverlap(_) => "LEASE_UNIT_OVERLAP",
            Self::InvoiceFieldLocked { .. } => "LEASE_INVOICE_FIELD_LOCKED",
            Self::PeriodicityNotAtBoundary { .. } => "LEASE_PERIODICITY_NOT_AT_BOUNDARY",
            Self::PartyDuplicate { .. } => "LEASE_PARTY_DUPLICATE",
            Self::PartyInvalid { .. } => "LEASE_PARTY_INVALID",
        }
    }
}

/// Un site en défaut lors du contrôle des comptes de produit (Story 16-1a).
///
/// Le contrôle est batché (une requête pour toute la facture, décision D6) et
/// remonte **tous** les sites en défaut à la fois : un compte partagé archivé
/// invalide plusieurs lignes d'un coup, et l'utilisateur doit toutes les voir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectedRevenueAccount {
    /// Numéro de ligne **1-based**, tel qu'affiché à l'utilisateur.
    ///
    /// `None` désigne le **compte de produit par défaut de la société** :
    /// aucune ligne ne le porte, il ne peut donc pas être nommé par un numéro
    /// (AC8-bis). L'API le nomme explicitement dans le message.
    pub line_number: Option<i32>,
    pub account_id: i64,
    /// Numéro du compte au plan comptable. `None` quand le compte est inconnu
    /// de la société — il n'y a alors rien à afficher.
    pub account_number: Option<String>,
    pub reason: RevenueAccountRejection,
}

/// Motif pour lequel une écriture ne peut **pas** être contre-passée
/// (Story 24-4a, #380).
///
/// ⚠️ **Les causes se CUMULENT** — une écriture peut être possédée par une
/// facture, déjà contre-passée *et* porter un compte archivé. Le champ exposé
/// étant scalaire, la précédence est figée par l'ordre des variantes ci-dessous,
/// sans quoi le test « une cause, un test » deviendrait non déterministe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReversalBlocker {
    /// L'écriture EST une contre-passation. En contre-passer une reviendrait à
    /// réécrire l'original en trois écritures au lieu d'une.
    IsAReversal,
    /// Une contre-passation existe déjà (garantie par `uq_journal_entries_reverses`).
    AlreadyReversed,
    /// Écriture de vente d'une facture client → le chemin est l'**avoir**.
    OwnedByInvoice,
    /// L'avoir EST déjà la contre-passation de la facture.
    OwnedByCreditNote,
    /// Écriture d'achat ou de règlement d'une facture fournisseur → le chemin
    /// est la fiche de la facture : `supplier_invoices::cancel` pour l'achat
    /// (par le socle depuis la Story 25-3-c), `cancel_settlement` pour le
    /// règlement (Story 25-3-a-2) — tous deux contre-passent au titre de la
    /// facture.
    OwnedBySupplierInvoice,
    /// ⛔ Le cas le plus grave : le résiduel se calcule depuis
    /// `invoice_settlements.amount`, que la contre-passation ne toucherait pas —
    /// grand livre et résiduel divergeraient **en silence**. Chemin :
    /// `invoice_settlements_write::cancel_settlement` (Story 25-3-a-1), qui
    /// contre-passe **au titre** du règlement et retire sa ligne dans la même
    /// transaction — la contre-passation directe, elle, reste refusée.
    OwnedBySettlement,
    /// Écriture rapprochée d'une transaction bancaire. Le chemin est le
    /// **dé-rapprochement** (Story 25-3-b, `reconciliation_cancel::cancel_in_tx`,
    /// `POST /reconciliation/transactions/{id}/cancel`), qui défait le lien puis
    /// contre-passe dans la même transaction — la contre-passation directe, elle,
    /// reste refusée : elle laisserait la transaction pointer une écriture annulée.
    MatchedBankTransaction,
    /// Écriture de décompte d'un décompte de TVA (Story tva4b-1) → le chemin est
    /// l'annulation de la comptabilisation depuis le décompte
    /// (`DELETE /vat-returns/{id}/settlement`) : la contre-passation directe
    /// laisserait `settlement_entry_id` sur une écriture annulée ; modifier,
    /// supprimer ou coder sa TVA la ferait compter par un décompte suivant.
    OwnedByVatReturn,
    /// Un compte de l'écriture a été **archivé** depuis.
    ///
    /// ⛔ **En DERNIER de la précédence, et c'est voulu** : c'est le seul motif
    /// que l'utilisateur peut lever lui-même (`PUT /accounts/{id}/reactivate`).
    /// Le dire en premier ferait croire qu'une écriture possédée par une facture
    /// deviendrait contre-passable une fois le compte réactivé — elle ne le
    /// serait pas.
    ///
    /// ⚠️ Le refus à l'ÉCRITURE reste un **400** [`DbError::ReversalAccountsArchived`],
    /// qui NOMME les comptes ; ce code-ci sert la LECTURE, pour que l'écran
    /// masque le bouton **avant** le clic (AC 11).
    AccountArchived,
}

impl ReversalBlocker {
    /// Code canonique, jamais une phrase : la traduction se fait à l'écran.
    pub fn code(self) -> &'static str {
        match self {
            Self::IsAReversal => "IS_A_REVERSAL",
            Self::AlreadyReversed => "ALREADY_REVERSED",
            Self::OwnedByInvoice => "OWNED_BY_INVOICE",
            Self::OwnedByCreditNote => "OWNED_BY_CREDIT_NOTE",
            Self::OwnedBySupplierInvoice => "OWNED_BY_SUPPLIER_INVOICE",
            Self::OwnedBySettlement => "OWNED_BY_SETTLEMENT",
            Self::MatchedBankTransaction => "MATCHED_BANK_TRANSACTION",
            Self::OwnedByVatReturn => "OWNED_BY_VAT_RETURN",
            Self::AccountArchived => "ACCOUNT_ARCHIVED",
        }
    }
}

/// Pourquoi une écriture ne se **modifie** pas (Story 15-8a, #532) — hors
/// exercices clos (le sien, un postérieur) et verrou de période, qui ont leurs
/// variantes propres ([`DbError::FiscalYearClosed`],
/// [`DbError::LaterFiscalYearClosed`], [`DbError::PeriodLocked`]).
///
/// C'est la **garde d'écriture** : rendue par
/// `journal_entries::modification_guard`, convertie en erreur par
/// `journal_entries::modification_refusal`. La Story 15-8b l'applique aussi à
/// la suppression (`journal_entries::delete_in_tx`, étape 3-ter). La variante
/// [`ModificationGuard::Lettered`] (Story 15-1a-ii) est rendue par une fonction
/// **distincte**, `journal_entries::lettering_guard`, inconditionnelle et
/// évaluée **après** le verrou de période (étapes 3-quinquies du `DELETE`,
/// 7-bis du `PUT`).
///
/// ⛔ **L'inventaire des propriétaires n'est pas réécrit ici** : `Owned` porte un
/// motif de `reversal_blockers` — jamais `AccountArchived`, qui n'est pas un gel
/// (on remplace le compte, et l'enregistrement le refuse tant qu'il reste).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModificationGuard {
    /// Un motif de `reversal_blockers`, jamais [`ReversalBlocker::AccountArchived`].
    Owned {
        blocker: ReversalBlocker,
        /// Identifiant de la pièce propriétaire (ou de la contre-passation).
        document_id: Option<i64>,
        /// Numéro lisible de la pièce, quand elle en a un.
        document_label: Option<String>,
    },
    /// Le paiement d'une facture fournisseur **annulée**, détaché par
    /// `supplier_invoices::cancel_in_tx` (Story 25-3-c) : plus aucune colonne ne
    /// le référence, seule la trace d'audit `supplier_invoice.cancelled` le
    /// relie encore à sa facture (C-15-8-20, dette #541). Il représente une
    /// sortie de banque réelle : il ne se modifie pas, il se contre-passe.
    DetachedSupplierSettlement {
        supplier_invoice_id: i64,
        /// Ce qui nomme la facture : la forme courte, le numéro interne d'abord (Story
        /// 33-1b, #926) ; `None` si elle n'a aucun numéro.
        supplier_invoice_label: Option<String>,
    },
    /// Une ligne de l'écriture porte une **marque de lettrage** (Story
    /// 15-1a-ii, AC8) : elle se délettre d'abord (`DELETE
    /// /api/v1/letterings/{key}`), puis se modifie. `code` est le code affiché
    /// du **premier** groupe de l'écriture (ordre `id` des lignes).
    Lettered { code: String },
    /// Story 87-3a (revue P4, M-1, D-18) — une **écriture de transition** convenu
    /// ↔ reçu (art. 106 OTVA), ou la contre-passation d'une telle écriture : elle
    /// ne se modifie ni ne se supprime, et ses attributs de TVA ne se recodent pas
    /// (revue P5, M-1) — une transition se défait par la contre-passation de ses
    /// écritures. Pour le `PUT`, le `DELETE` et le libellé, `IS_A_REVERSAL` gèle
    /// déjà la contre-passation avant elle ; pour le recodage de la TVA, seule
    /// cette garde la couvre. `year` est l'année de la transition.
    VatTransitionEntry { year: i64 },
}

impl ModificationGuard {
    /// Code canonique exposé : celui du motif de contre-passation,
    /// `DETACHED_SUPPLIER_SETTLEMENT`, ou `ENTRY_LETTERED`.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Owned { blocker, .. } => blocker.code(),
            Self::DetachedSupplierSettlement { .. } => "DETACHED_SUPPLIER_SETTLEMENT",
            Self::Lettered { .. } => "ENTRY_LETTERED",
            Self::VatTransitionEntry { .. } => "VAT_TRANSITION_ENTRY",
        }
    }

    /// Identifiant de la pièce (facture fournisseur annulée pour le paiement
    /// détaché), `None` pour la marque de lettrage.
    pub fn document_id(&self) -> Option<i64> {
        match self {
            Self::Owned { document_id, .. } => *document_id,
            Self::DetachedSupplierSettlement {
                supplier_invoice_id,
                ..
            } => Some(*supplier_invoice_id),
            Self::Lettered { .. } | Self::VatTransitionEntry { .. } => None,
        }
    }

    /// Étiquette lisible de la pièce (numéro de facture, d'avoir…) ou code de
    /// lettrage, s'il y en a une.
    pub fn label(&self) -> Option<String> {
        match self {
            Self::Owned { document_label, .. } => document_label.clone(),
            Self::DetachedSupplierSettlement {
                supplier_invoice_label,
                ..
            } => supplier_invoice_label.clone(),
            Self::Lettered { code } => Some(code.clone()),
            Self::VatTransitionEntry { .. } => None,
        }
    }
}

/// Motif d'**écran** : pourquoi la fiche n'offre pas « Modifier » (Story 15-8a,
/// D8). Rendu par `journal_entries::modification_state` (et son enveloppe
/// `modification_blocker`), sur l'état **présent** — la nouvelle date, le corps
/// et la version d'un `PUT` restent contrôlés à l'écriture seule.
///
/// ⚠️ Ordre de précédence = celui des refus du `PUT` qui ne dépendent pas du
/// corps : exercice clos, exercice postérieur clos, garde d'écriture, gel
/// complet d'un compte (Story 88-2), verrou de période (ancienne date), puis la
/// marque de lettrage — rendue en `Guard(ModificationGuard::Lettered)`, elle
/// parle **après** le verrou de période (Story 15-1a-ii, C126). L'écriture de
/// réévaluation (Story 37-3a, `FxRevaluation`) parle juste après la garde
/// d'écriture et **avant** le gel complet, le verrou de période et la marque de
/// lettrage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModificationBlocker {
    /// Une ligne porte un compte **gelé complètement** à la date de l'écriture
    /// (Story 88-2, AC-6) : le gel lui-même
    /// ([`kesh_core::accounting::freezes::Gel::AccountFrozenFull`]), dont le
    /// code (`ACCOUNT_FROZEN_FULL`) et l'étiquette (le numéro du compte) sont
    /// ceux de la cause de `editPermission` — écrits une fois, dans `kesh-core`.
    ///
    /// ⛔ Ne porte qu'un `Gel::AccountFrozenFull` : se construit par
    /// [`ModificationBlocker::account_frozen_full`], qui refuse tout autre gel
    /// (revue de code P1 de 88-2, L2) ; `code()` le vérifie en débogage.
    AccountFrozenFull(kesh_core::accounting::freezes::Gel),
    /// L'exercice de l'écriture est clôturé.
    FiscalYearClosed,
    /// Un exercice **postérieur** est clôturé : le bilan est cumulatif, il
    /// reprend cette écriture (C-15-8-22).
    LaterFiscalYearClosed { fiscal_year_name: String },
    /// Garde d'écriture (pièce, contre-passation, paiement détaché) ou marque
    /// de lettrage, qui parle en dernier.
    Guard(ModificationGuard),
    /// L'écriture porte une ligne de réévaluation (Story 37-3a, AC-7) : elle ne
    /// se modifie pas ; elle se supprime. **Hors** [`ModificationGuard`], que
    /// la suppression partage.
    FxRevaluation,
    /// La date de l'écriture est dans une période verrouillée.
    PeriodLocked { locked_through: chrono::NaiveDate },
}

impl ModificationBlocker {
    /// Le motif `ACCOUNT_FROZEN_FULL` d'un gel complet ; `None` pour tout autre
    /// gel (Story 88-2, revue de code P1, L2).
    pub fn account_frozen_full(gel: kesh_core::accounting::freezes::Gel) -> Option<Self> {
        matches!(
            gel,
            kesh_core::accounting::freezes::Gel::AccountFrozenFull { .. }
        )
        .then_some(Self::AccountFrozenFull(gel))
    }

    /// Code d'écran — l'une des quatorze valeurs de `modificationBlockedBy`
    /// (la quatorzième, `ACCOUNT_FROZEN_FULL`, Story 88-2).
    pub fn code(&self) -> &'static str {
        match self {
            Self::AccountFrozenFull(gel) => {
                debug_assert!(
                    matches!(
                        gel,
                        kesh_core::accounting::freezes::Gel::AccountFrozenFull { .. }
                    ),
                    "ModificationBlocker::AccountFrozenFull porte un autre gel : {gel:?}"
                );
                gel.code()
            }
            Self::FiscalYearClosed => "FISCAL_YEAR_CLOSED",
            Self::LaterFiscalYearClosed { .. } => "LATER_FISCAL_YEAR_CLOSED",
            Self::Guard(guard) => guard.code(),
            Self::FxRevaluation => "ENTRY_IS_FX_REVALUATION",
            Self::PeriodLocked { .. } => "PERIOD_LOCKED",
        }
    }

    /// Étiquette : nom de l'exercice postérieur clos, numéro de pièce, numéro
    /// du compte gelé, borne du verrou (`AAAA-MM-JJ`), ou code de lettrage.
    pub fn label(&self) -> Option<String> {
        match self {
            Self::AccountFrozenFull(gel) => gel.label(),
            Self::FiscalYearClosed => None,
            Self::LaterFiscalYearClosed { fiscal_year_name } => Some(fiscal_year_name.clone()),
            Self::Guard(guard) => guard.label(),
            Self::FxRevaluation => None,
            Self::PeriodLocked { locked_through } => Some(locked_through.to_string()),
        }
    }
}

/// Ce qui empêche de **dévalider** une facture (Story 25-2-b-1, #440).
///
/// ⛔ **Un code par motif, et jamais le générique.** Les trois gardes que la
/// suppression de #219 portait rendaient toutes `IllegalStateTransition`, dont
/// le message n'est que journalisé : à l'écran, « transition interdite » ne dit
/// **ni** ce qui bloque **ni** quoi faire. Le gabarit suivi est celui de
/// [`ReversalBlocker`], en service depuis la 24-4a.
///
/// ⚠️ **Les causes se CUMULENT** — une facture peut être réglée, créditée *et*
/// envoyée. Le champ exposé étant scalaire, la précédence est figée par l'ordre
/// des variantes ci-dessous, et c'est celle qu'un test vérifie ; sans quoi le
/// motif rendu dépendrait de l'ordre des requêtes.
///
/// ⚠️ **Les autres empêchements (exercice clos, exercice postérieur clos,
/// contre-passée, décompte de TVA déposé, gel complet de compte, période
/// verrouillée, gel des montants) ne sont PAS ici** : ils vivent dans
/// [`super::repositories::journal_entries::delete_in_tx`] et gardent leurs
/// variantes propres — `FiscalYearClosed`, `LaterFiscalYearClosed` (Story
/// 15-12b), `EntryIsReversed`, `VatReturnFrozen` puis `VatPeriodFiled` (Story
/// 84-2), `AccountFrozen` (niveau `full`, Story 88-1b), `PeriodLocked`,
/// `AccountFrozen` (niveau `amounts`). La marque de lettrage
/// (`ModificationGuard::Lettered`, Story 15-1a-ii) est tenue au même point de
/// passage, mais elle est inatteignable par la dévalidation d'une facture
/// **client** (une facture lettrée a un règlement ou un avoir, refusés avant) :
/// elle parle en dernier et n'est pas comptée parmi les refus de la
/// dévalidation client (C132). ⚠️ Elle est en revanche **atteignable** par le
/// repassage en brouillon d'une facture **fournisseur annulée** dont une ligne
/// est lettrée hors des paires `reversal` de son annulation (Story
/// v0172-annulees, AC-4 d, `ENTRY_LETTERED`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnvalidationBlocker {
    /// Un règlement, même **partiel**, pointe la facture.
    ///
    /// ⛔ La garde lit l'**existence d'une ligne** `invoice_settlements` **OU**
    /// `paid_at IS NOT NULL` — les deux, jamais l'une seule. `paid_at` seul rate
    /// le partiel (il n'est posé qu'au résiduel nul) ; la table seule rate les
    /// factures réglées **avant** sa création (`20260827000001`, DDL pur, sans
    /// rattrapage), qui portent `paid_at` sans aucune ligne.
    Settled,
    /// Un avoir référence la facture : il est déjà la contre-passation.
    Credited,
    /// La facture a un historique de rappels : le dévalider effacerait la
    /// preuve du recouvrement (#260).
    HasReminders,
    /// La facture a été **envoyée au client** (`emailed_at`).
    ///
    /// ⛔ **Refus sec, non levable par confirmation** — arbitrage de Guy du
    /// 2026-09-16 : le client détient un document que les livres ne porteraient
    /// plus. Le chemin de correction redevient l'**avoir**.
    Emailed,
    /// L'écriture est **rapprochée** d'une transaction bancaire.
    ///
    /// ⚠️ La FK `bank_transactions.matched_entry_id` est `ON DELETE SET NULL` :
    /// sans cette garde, le lien s'effacerait **en silence** au moment de la
    /// suppression de l'écriture.
    MatchedBankTransaction,
}

impl UnvalidationBlocker {
    /// Code canonique, jamais une phrase — même discipline que
    /// [`ReversalBlocker::code`].
    ///
    /// ⚠️ `MATCHED_BANK_TRANSACTION` **réemploie** le code de `ReversalBlocker` :
    /// c'est le **même état** du monde, et lui donner un second nom ferait deux
    /// vocabulaires pour un fait.
    pub fn code(self) -> &'static str {
        match self {
            Self::Settled => "INVOICE_HAS_SETTLEMENTS",
            Self::Credited => "INVOICE_CREDITED",
            Self::HasReminders => "INVOICE_HAS_REMINDERS",
            Self::Emailed => "INVOICE_EMAILED",
            Self::MatchedBankTransaction => "MATCHED_BANK_TRANSACTION",
        }
    }
}

/// Ce qui empêche de **repasser en brouillon une facture fournisseur**
/// (« dévalider », route `unvalidate` ; Story v017-4a, #849, AC-11 ; étendu
/// aux factures **annulées** par la Story v0172-annulees, #868) — les
/// empêchements **propres à la pièce**, contrôlés par
/// `supplier_invoices::unvalidate_in_tx` avant
/// `journal_entries::delete_in_tx`, dont les refus (exercice clos, exercice
/// postérieur clos, écriture contre-passée, période verrouillée, lettrage)
/// parlent ensuite avec leurs variantes propres. **Cinq** variantes.
///
/// Précédence (C-v0172a-19) — **composée par écriture**, non en un ordre
/// total : `NotFound` → statut (`SUPPLIER_INVOICE_PAID` ou
/// `SUPPLIER_INVOICE_PAID_RECONCILED` ; brouillon → `ILLEGAL_STATE_TRANSITION`)
/// → `OPTIMISTIC_LOCK_CONFLICT` → `SUPPLIER_INVOICE_IN_PAYMENT_BATCH` →
/// `SUPPLIER_INVOICE_DETACHED_PAYMENT` (annulée) → `MATCHED_BANK_TRANSACTION`
/// (achat, puis contre-passation) → pré-contrôle `FISCAL_YEAR_CLOSED` (achat ou
/// contre-passation, annulée) → les refus de `delete_in_tx` pour la
/// **contre-passation** (annulée), puis pour l'**achat** : `FISCAL_YEAR_CLOSED`,
/// `LATER_FISCAL_YEAR_CLOSED`, `ENTRY_IS_REVERSED` (inatteignable),
/// `VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED` (Story 84-2),
/// `ACCOUNT_FROZEN` (gel complet, Story 88-1b), `PERIOD_LOCKED`,
/// `ACCOUNT_FROZEN` (gel des montants), `ENTRY_LETTERED` — patron de sa fonction sœur
/// `invoices::unvalidate`, dont les empêchements propres à la pièce précèdent
/// ceux de `delete_in_tx` (C-v017-4-40).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupplierUnvalidationBlocker {
    /// La facture est **payée**, règlement non rapproché : son règlement
    /// s'annule d'abord (bouton « Annuler le règlement » de la fiche).
    Paid,
    /// La facture est **payée** et son écriture de règlement est **rapprochée**
    /// d'une transaction bancaire (Story v0172-annulees, C-v0172a-6) : la fiche
    /// refuserait l'annulation du règlement, le chemin est l'annulation du
    /// rapprochement. `document_id` = la transaction.
    PaidReconciled,
    /// La facture est engagée dans un lot de paiement `generated` : le fichier
    /// pain.001 est peut-être déjà à la banque. Le lot s'annule d'abord s'il
    /// n'a jamais été téléchargé ; sinon, un administrateur libère la facture
    /// du lot (Story 89-1).
    InPaymentBatch,
    /// Facture **annulée alors qu'elle était payée** (Story v0172-annulees,
    /// C-v0172a-5, AC-6) : la trace `supplier_invoice.cancelled` nomme un
    /// paiement qui existe et n'est pas contre-passé. Repasser la facture en
    /// brouillon lèverait le gel de ce paiement réel
    /// (`journal_entries::modification_guard`, qui lit la facture **par son
    /// statut** `cancelled`). `document_id` = l'écriture de paiement.
    DetachedPayment,
    /// L'écriture d'achat — ou, pour une annulée, sa contre-passation — est
    /// **rapprochée** d'une transaction bancaire. ⚠️ La clé étrangère
    /// `bank_transactions.matched_entry_id` est `ON DELETE SET NULL` : sans
    /// cette garde, le lien s'effacerait en silence.
    MatchedBankTransaction,
}

impl SupplierUnvalidationBlocker {
    /// Code canonique — `SUPPLIER_INVOICE_IN_PAYMENT_BATCH` et
    /// `MATCHED_BANK_TRANSACTION` **réemploient** les codes existants : un même
    /// état du monde ne reçoit pas un second nom.
    pub fn code(self) -> &'static str {
        match self {
            Self::Paid => "SUPPLIER_INVOICE_PAID",
            Self::PaidReconciled => "SUPPLIER_INVOICE_PAID_RECONCILED",
            Self::InPaymentBatch => "SUPPLIER_INVOICE_IN_PAYMENT_BATCH",
            Self::DetachedPayment => "SUPPLIER_INVOICE_DETACHED_PAYMENT",
            Self::MatchedBankTransaction => "MATCHED_BANK_TRANSACTION",
        }
    }
}

/// Ce que nomme le message d'un refus [`SupplierUnvalidationBlocker`] (Story
/// v0172-annulees, AC-8, C-v0172a-22) : exposé en **cinq** champs de
/// `details`, toujours présents (`null` quand ils ne s'appliquent pas).
///
/// ⚠️ Le numéro d'écriture repart à 1 à chaque exercice : `entry_number` ne
/// se lit jamais sans `entry_date`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SupplierUnvalidationHint {
    /// Le lot `generated` (`InPaymentBatch`).
    pub batch_id: Option<i64>,
    /// Date de comptabilisation de la transaction rapprochée
    /// (`PaidReconciled`, `MatchedBankTransaction`, `DetachedPayment` rapproché).
    pub transaction_date: Option<chrono::NaiveDate>,
    /// L'écriture de paiement détachée (`DetachedPayment`).
    pub entry_id: Option<i64>,
    /// Son numéro.
    pub entry_number: Option<i64>,
    /// Sa date.
    pub entry_date: Option<chrono::NaiveDate>,
}

/// La facture fournisseur **existante** qu'un refus de doublon nomme (Story
/// 48-12a, #975, D1) : la plus petite en identifiant parmi celles du même
/// refus ; à la dévalidation d'une annulée, la facture **active** qui s'oppose.
/// Exposée en `details : { supplierInvoiceId, internalNumber, status }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExistingSupplierInvoice {
    /// Son identifiant.
    pub id: i64,
    /// Son numéro interne — `None` pour un brouillon jamais validé.
    pub internal_number: Option<String>,
    /// Son statut (`draft`, `open`, `paid` ; jamais `cancelled`).
    pub status: String,
}

/// L'écriture **existante** qu'un refus de doublon de saisie nomme (Story
/// 53-1a, #1355, D1) : la plus petite en identifiant parmi celles du même
/// refus. Exposée en `details : { journalEntryId, entryNumber, entryDate }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExistingJournalEntry {
    /// Son identifiant.
    pub id: i64,
    /// Son numéro dans son exercice.
    pub entry_number: i64,
    /// Sa date.
    pub entry_date: chrono::NaiveDate,
}

/// Le geste qu'un refus de doublon arrête (Story 48-12a, D1, D6bis) : il
/// décide de `details.confirmable` (par
/// [`lifted_by_confirmation`](crate::repositories::supplier_invoices::DuplicateRule::lifted_by_confirmation),
/// la table unique) et du message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuplicateGesture {
    /// Création, modification d'un brouillon, complétion d'un document : la
    /// règle 1 (même numéro dans la même année civile) n'a **aucune** sortie
    /// (table : `DuplicateRule::lifted_by_confirmation`).
    Entry,
    /// Repassage en brouillon d'une facture **annulée** (D6bis, décision de Guy
    /// du 2026-11-19) : les deux règles se lèvent par `confirmNotDuplicate`
    /// (table : `DuplicateRule::lifted_by_confirmation`).
    Unvalidation,
}

/// Ce qui empêche d'**annuler un règlement** (Story 25-3-a-1, #414).
///
/// ⛔ **Une tête propre à chaque pièce, une queue commune.** Le rang 1 est
/// propre à la pièce — `InvoiceCredited` pour le client,
/// `SupplierInvoiceNotPaid` pour le fournisseur (Story 25-3-a-2) ; les rangs 2 à 5, dont le 2 bis
/// (Story 15-1a2-0), s'évaluent sur
/// l'**écriture de règlement**, sans rien savoir de la pièce qui la possède
/// (`settlement_cancellation::settlement_entry_cancel_blocker`), pour que le
/// règlement fournisseur (25-3-a-2) les réutilise tels quels — une seconde
/// précédence pour le même socle divergerait.
///
/// ⚠️ **L'ordre des variantes EST la précédence**, testée paire par paire : le
/// définitif d'abord, puis ce qui se lève. Les rangs 4 et 5 suivent l'ordre
/// **réel** de `reverse_in_tx`, qui contrôle les comptes archivés (étape 3)
/// avant l'exercice du jour (étape 4) : la lecture se règle sur l'écriture.
///
/// ⚠️ **Qui refuse, à l'écriture** : les gestes **unitaires** (règlement client
/// ou fournisseur, écriture rapprochée seule) ne refusent eux-mêmes que les
/// rangs 1, 1 bis, 2 et 2 bis ([`DbError::SettlementNotCancellable`],
/// [`DbError::ReconciliationNotCancellable`]) ; les rangs 3, 4, `PeriodLocked`
/// et 5 sont refusés par le socle, avec son erreur canonique — c'est ce qui
/// garde le 400 qui **nomme** les comptes archivés, et celui qui dit la borne.
/// ⚠️ Les **dé-rapprochements groupés** (`grouped_settlements::cancel_in_tx`,
/// Story 43-1a ; `supplier_cancel_in_tx`, 43-1b) refusent eux-mêmes **tous**
/// les rangs, en [`DbError::ReconciliationNotCancellable`] (409, sans
/// `details`) : rangs 4, `PeriodLocked` et 5 compris (Story 53-6a, D5).
///
/// ⚠️ **L'annulation d'une FACTURE fournisseur** (Story 25-3-c, #454) emprunte
/// cet enum sans en suivre l'ordre de déclaration : sa précédence est
/// **composée par sa fonction de tête**
/// (`supplier_invoices::supplier_invoice_cancel_blocker` — rang 1
/// `SupplierInvoiceCancelled`, la queue sur l'écriture d'ACHAT, puis
/// `SupplierInvoiceInPaymentBatch` en dernier), et c'est cette fonction qu'un
/// test fixe. Refusés par son geste ([`DbError::SupplierInvoiceNotCancellable`]) :
/// les deux têtes, l'exercice clos et le lettrage figé par la période (rang
/// 2 bis, Story 15-1a2-0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettlementCancelBlocker {
    /// Tête du **dé-rapprochement** (Story 25-3-b, #418), rang 0 : la
    /// transaction bancaire n'est pas `reconciled` — il n'y a pas de
    /// rapprochement à annuler. Coupe court : aucun rang suivant ne s'évalue.
    BankTransactionNotReconciled,
    /// La facture a été **créditée** par un avoir après ce règlement. Le
    /// règlement reste **ouvert** au compte débiteurs : il ne se lettre pas à la
    /// main (R5 de la 15-1a-i), et la 15-1a2 l'a tranché — une facture créditée
    /// **et** réglée ne se solde pas (`Σ ≠ 0`), aucun lettrage de pièce ne s'y
    /// pose (C-15-1a2-7). Et il ne s'annule pas. ⚠️ Le statut `cancelled` d'une facture ne naît en
    /// production que de l'avoir (`credit_notes.rs`).
    ///
    /// ⚠️ **État hérité depuis la Story 25-4-a (#456)** : un avoir est refusé
    /// sur une facture réglée, même en partie. L'état n'est plus produit par
    /// l'application, mais des **données antérieures à la 0.12.1** peuvent le
    /// porter — la 0.12.0 publiée acceptait cet avoir —, qu'elles soient
    /// **restaurées** d'une sauvegarde ou **mises à jour sur place**. D'où ce
    /// motif, gardé.
    InvoiceCredited,
    /// Un **solde** existe sur la facture (Story 25-4-d2a, #384), rang 1 bis :
    /// un règlement qui n'est pas lui-même un solde ne s'annule pas avant lui.
    /// Sans ce motif, annuler un règlement après un escompte rouvrirait la
    /// facture (`paid_at = NULL`) avec l'escompte toujours passé et compté en
    /// « déjà réglé ». Propriété de la **facture**, comme `InvoiceCredited`,
    /// d'où sa place avant la queue sur l'écriture : placé après, il ferait
    /// rouvrir un exercice clos pour rien.
    WriteOffExists,
    /// Tête **fournisseur** (Story 25-3-a-2) : la facture n'est pas `paid` — il
    /// n'y a pas de règlement à annuler. ⚠️ Coupe court par construction : une
    /// facture non `paid` n'a pas d'écriture de règlement, la queue ne s'évalue
    /// pas. Même rang que `InvoiceCredited` : chaque pièce n'a que sa propre tête.
    SupplierInvoiceNotPaid,
    /// Tête de l'**annulation d'une facture fournisseur** (Story v017-4a, #849,
    /// AC-13), rang 1, **avant** `SupplierInvoiceCancelled` : la facture est un
    /// **brouillon** — rien n'a été passé au journal, il n'y a rien à
    /// contre-passer. Coupe court (un brouillon n'a pas d'écriture d'achat, la
    /// queue ne s'évaluerait pas).
    SupplierInvoiceDraft,
    /// Tête de l'**annulation d'une facture fournisseur** (Story 25-3-c), rang
    /// 1 : la facture est déjà `cancelled`. Coupe court.
    SupplierInvoiceCancelled,
    /// L'écriture de règlement est dans un exercice **clos** : un
    /// Administrateur peut le rouvrir (`fiscal_years::reopen`), et c'est le
    /// chemin (arbitrage Q5).
    FiscalYearClosed,
    /// Rang **2 bis** (Story 15-1a2-0, #518 ; C-15-1a2-12) : une ligne de
    /// l'écriture examinée appartient à un groupe de lettrage d'origine
    /// `document` dont **aucune** ligne n'est en période ouverte
    /// (`letterings::document_group_frozen_by_periods`) — le lettrage de la
    /// pièce est **figé** avec la période, et l'annulation qui le dissoudrait
    /// est refusée.
    ///
    /// **Place** : après le rang 2 (un exercice clos se nomme par son propre
    /// motif, de même remède) ; avant le rang 3 (annoncer « annulez d'abord le
    /// rapprochement » serait vain, le dé-rapprochement étant refusé par ce
    /// même rang).
    ///
    /// **Code réemployé** : `LETTERING_ALL_LINES_IN_CLOSED_PERIODS`, celui de
    /// [`DbError::LetteringAllLinesInClosedPeriods`] — c'est le même état du
    /// monde. ⚠️ Le **texte** rendu sous ce code diffère selon la route : celui
    /// du lettrage manuel (`error-lettering-all-lines-in-closed-periods`), ou
    /// celui de la famille d'annulation (`*-cancel-blocked-lettering-closed`).
    ///
    /// **Remède**, lu sur la **ligne la plus récente du lettrage** (la première
    /// à se libérer, pas toujours le dernier règlement) : si elle est sous la
    /// borne, un administrateur fait reculer le verrou **avant** elle
    /// (`companies::unlock_books`) ; et si son exercice est clôturé ou suivi
    /// d'un exercice clôturé, il rouvre les exercices clôturés jusqu'au sien, du
    /// plus récent au plus ancien (`fiscal_years::reopen`). Les deux causes se
    /// cumulent. Variante **sans champ**, comme le rang 2 : aucune date dans
    /// `details`.
    ///
    /// ⚠️ **Dormant avant la 15-1a2-i** : aucun chemin de production ne pose
    /// encore de groupe `document`.
    DocumentLetteringInClosedPeriods,
    /// L'écriture de règlement est rapprochée d'une transaction bancaire : le
    /// dé-rapprochement (Story 25-3-b, `reconciliation_cancel`) défait ce lien
    /// d'abord. Pour le dé-rapprochement lui-même, ce rang ne tient que si une
    /// **autre** transaction pointe la même écriture (exemption étroite).
    MatchedBankTransaction,
    /// Un compte de l'écriture de règlement a été archivé depuis.
    AccountArchived,
    /// Story 53-6a (#1674, D5) — **sous la datation `OriginDate` seulement**
    /// (le dé-rapprochement, et depuis la Story 63-1 les annulations depuis la
    /// fiche : règlement, solde, paiement et facture fournisseur) : l'écriture
    /// examinée est datée **au plus tard**
    /// de la borne du verrou de période (`companies.books_locked_through`,
    /// seuil inclusif), et sa contre-passation, datée d'elle, serait refusée
    /// par le socle. La borne voyage en étiquette
    /// ([`SettlementCancelHit`](crate::repositories::settlement_cancellation::SettlementCancelHit)).
    ///
    /// **Place** : l'ordre réel du socle — après les comptes archivés (étape
    /// 3), à la place du rang 5, inatteignable sous `OriginDate`. **Code
    /// réemployé** : `PERIOD_LOCKED`, celui de [`DbError::PeriodLocked`] —
    /// même état du monde.
    PeriodLocked,
    /// Story 85-5, revue de code P3 (M1) — l'écriture examinée porte une ligne
    /// **codée** et la date de sa contre-passation (celle de l'écriture sous
    /// `OriginDate`) tombe dans une **période de TVA déposée** et non rouverte :
    /// la contre-passation, qui recopie les attributs de TVA, serait refusée par
    /// le socle (`create_in_tx`, étape 1-tva). Jugé par la fonction même de la
    /// décision des diminutions (`journal_entries::refuser_si_periode_tva_deposee`),
    /// en lecture `Conseil`. La période (`AAAA-MM-JJ/AAAA-MM-JJ`) voyage en
    /// étiquette.
    ///
    /// **Place** : avant le verrou de période, comme dans le socle
    /// (`VAT_PERIOD_FILED` précède `PERIOD_LOCKED` dans la précédence de
    /// `create_in_tx`) ; après les comptes archivés par héritage de la queue
    /// (dans le socle, l'étape 1-tva précède la validation des comptes). **Code réemployé** : `VAT_PERIOD_FILED`,
    /// celui de [`DbError::VatPeriodFiled`] — même état du monde. Refusé au clic
    /// par le socle (409), annoncé par la lecture.
    VatPeriodFiled,
    /// Aucun exercice **ouvert** ne couvre le jour, où la contre-passation
    /// serait datée — sous la datation `Today` seulement ; inatteignable sous
    /// `OriginDate`. ⚠️ **Inatteignable en production depuis la Story 63-1**
    /// (D7) : plus aucune annulation ne passe `Today` à la queue ; la variante
    /// reste pour l'exhaustivité des `match` et les tests de précédence (retrait :
    /// issue #1759).
    NoOpenFiscalYearToday,
    /// Annulation d'une facture fournisseur (Story 25-3-c), **dernier** rang :
    /// la facture est engagée dans un lot de paiement `generated`. Dernier
    /// parce que le lever est le geste le plus lourd — annuler le lot, ou, s'il
    /// a été téléchargé, faire libérer la facture par un administrateur (Story
    /// 89-1) — et qu'il serait vain avant un exercice clos.
    SupplierInvoiceInPaymentBatch,
    /// Story 87-2b (AC-9, C-2b-5, C-2b-6) — annulation d'une facture
    /// fournisseur **payée** dont le paiement a transféré l'impôt préalable
    /// différé (contre-prestations reçues) : critère lu **par facture**, sur le
    /// reste différé de la pièce (au moins un reste non nul, ou une lecture
    /// incohérente). Contre-passer l'achat rendrait le compte différé négatif et
    /// laisserait l'impôt préalable déduit pour une prestation annulée : le
    /// paiement s'annule d'abord (annulation, ou dé-rapprochement, du groupe
    /// entier pour un membre d'un paiement groupé), puis la facture.
    ///
    /// **Place** : après « brouillon » et « annulée », avant la queue de
    /// l'achat. **Code neuf** : `SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER`.
    SupplierInvoicePaidWithVatTransfer,
    /// Story 87-3a (AC-11, C-3a-10) — annulation d'une facture fournisseur dont
    /// une écriture de transition convenu ↔ reçu (art. 106 OTVA) contribue
    /// encore au différé : contre-passer d'abord la transition. **Place** : après
    /// `SupplierInvoicePaidWithVatTransfer`, avant la queue de l'achat. Code
    /// `VAT_TRANSITION_POSTED_FOR_PIECE` (celui du refus détaillé
    /// `DbError::VatTransitionPostedForPiece`, même fait).
    VatTransitionPostedForPiece,
}

impl SettlementCancelBlocker {
    /// Code canonique, jamais une phrase.
    ///
    /// ⚠️ **Tous** ces codes réemploient ceux d'états du monde déjà nommés
    /// (`INVOICE_CREDITED` de [`UnvalidationBlocker`], `FISCAL_YEAR_CLOSED`,
    /// `LETTERING_ALL_LINES_IN_CLOSED_PERIODS` de
    /// [`DbError::LetteringAllLinesInClosedPeriods`], `MATCHED_BANK_TRANSACTION`,
    /// `ACCOUNT_ARCHIVED`, `PERIOD_LOCKED` de [`DbError::PeriodLocked`],
    /// `FISCAL_YEAR_INVALID`) :
    /// un même fait ne reçoit pas un second nom. Seul fait neuf :
    /// `SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER` (Story 87-2b), qu'aucun autre
    /// code ne nommait.
    pub fn code(self) -> &'static str {
        match self {
            Self::BankTransactionNotReconciled => "BANK_TRANSACTION_NOT_RECONCILED",
            Self::InvoiceCredited => "INVOICE_CREDITED",
            Self::WriteOffExists => "INVOICE_WRITTEN_OFF",
            Self::SupplierInvoiceNotPaid => "SUPPLIER_INVOICE_NOT_PAID",
            Self::SupplierInvoiceDraft => "SUPPLIER_INVOICE_DRAFT",
            Self::SupplierInvoiceCancelled => "SUPPLIER_INVOICE_CANCELLED",
            Self::FiscalYearClosed => "FISCAL_YEAR_CLOSED",
            Self::DocumentLetteringInClosedPeriods => "LETTERING_ALL_LINES_IN_CLOSED_PERIODS",
            Self::MatchedBankTransaction => "MATCHED_BANK_TRANSACTION",
            Self::AccountArchived => "ACCOUNT_ARCHIVED",
            Self::PeriodLocked => "PERIOD_LOCKED",
            Self::VatPeriodFiled => "VAT_PERIOD_FILED",
            Self::NoOpenFiscalYearToday => "FISCAL_YEAR_INVALID",
            Self::SupplierInvoiceInPaymentBatch => "SUPPLIER_INVOICE_IN_PAYMENT_BATCH",
            Self::SupplierInvoicePaidWithVatTransfer => "SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER",
            Self::VatTransitionPostedForPiece => "VAT_TRANSITION_POSTED_FOR_PIECE",
        }
    }
}

/// Un compte de l'écriture d'origine, archivé depuis (Story 24-4a, #380).
///
/// Le refus **nomme** le compte à réactiver — un « interdit » sec ne serait pas
/// utilisable. Gabarit : [`RejectedRevenueAccount`] et son `details.rejected[]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivedAccount {
    pub account_id: i64,
    /// `None` quand le compte est inconnu de la société — rien à afficher.
    pub account_number: Option<String>,
}

/// Un compte refusé parce qu'il n'est **pas imputable** (Story 15-5a, #429).
///
/// Jumeau d'[`ArchivedAccount`], à une différence près : le numéro n'est pas
/// optionnel. La variante [`DbError::AccountsNotPostable`] n'est émise que pour
/// un compte **de la société et actif** — un compte inconnu ou d'une autre
/// société reste [`DbError::InactiveOrInvalidAccounts`] (anti-énumération
/// KF-002) —, si bien que son numéro est toujours connu (choix C16).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonPostableAccount {
    pub account_id: i64,
    /// Numéro du compte au plan comptable, tel que l'utilisateur le connaît.
    pub account_number: String,
}

/// Liste **triée, dédoublonnée et non vide** des comptes non imputables d'un
/// refus (Story 15-5a, choix C17 et C31).
///
/// Le champ est privé : la seule façon d'en construire une est
/// [`NonPostableAccounts::new`], qui trie par numéro dans l'**ordre
/// lexicographique de la chaîne** (`"1000" < "10000" < "1010" < "2000"` — le
/// numéro est une chaîne, un tri numérique échouerait sur un numéro non
/// numérique), puis par identifiant à numéro égal, et dédoublonne par
/// identifiant. Le message et le détail JSON sont donc déterministes quel que
/// soit l'ordre des lignes de la requête.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonPostableAccounts(Vec<NonPostableAccount>);

impl NonPostableAccounts {
    /// Construit la liste : dédoublonnage par identifiant, puis tri (numéro
    /// lexicographique, puis identifiant).
    ///
    /// **Précondition** : au moins un compte. Une liste vide produirait un
    /// message sans numéro ; elle est vérifiée par `debug_assert!` — un appelant
    /// ne construit ce refus que lorsqu'il a trouvé un compte en défaut.
    pub fn new(accounts: impl IntoIterator<Item = NonPostableAccount>) -> Self {
        let mut list: Vec<NonPostableAccount> = accounts.into_iter().collect();
        // Dédoublonnage par identifiant d'abord (un même compte porté par
        // plusieurs lignes), puis tri d'affichage.
        list.sort_by_key(|a| a.account_id);
        list.dedup_by_key(|a| a.account_id);
        list.sort_by(|a, b| {
            a.account_number
                .cmp(&b.account_number)
                .then(a.account_id.cmp(&b.account_id))
        });
        debug_assert!(
            !list.is_empty(),
            "NonPostableAccounts::new : la liste des comptes refusés est vide"
        );
        Self(list)
    }

    /// Les comptes, dans l'ordre d'affichage.
    pub fn iter(&self) -> impl Iterator<Item = &NonPostableAccount> {
        self.0.iter()
    }

    /// Les numéros, dans l'ordre d'affichage.
    pub fn numbers(&self) -> Vec<&str> {
        self.0.iter().map(|a| a.account_number.as_str()).collect()
    }

    /// Nombre de comptes refusés.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Toujours faux pour une liste construite par [`Self::new`] (précondition).
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// **Seul constructeur** du détail JSON du refus (choix C29) :
    /// `{ "rejected": [{ "accountId", "accountNumber" }] }`, dans l'ordre de la
    /// liste — la forme du jumeau `ACCOUNT_ARCHIVED`.
    ///
    /// Le bras HTTP 400 de `kesh-api` l'appelle, ainsi que les `failed[].details`
    /// de `POST /reconciliation/accept` (Story 15-5b) ; aucun autre site ne
    /// construit ce JSON, pour qu'un même refus n'ait qu'une forme.
    pub fn details(&self) -> serde_json::Value {
        let rejected: Vec<serde_json::Value> = self
            .0
            .iter()
            .map(|a| {
                serde_json::json!({
                    "accountId": a.account_id,
                    "accountNumber": a.account_number,
                })
            })
            .collect();
        serde_json::json!({ "rejected": rejected })
    }
}

/// Le **réglage** de facturation qui désigne un compte refusé par
/// [`DbError::DesignatedAccountsWrongType`] (Story 35-3, #537).
///
/// Pendant public de `company_invoice_settings::DesignatedRole`, qui reste
/// interne au dépôt : `kesh-api` en tire le libellé du réglage, et
/// [`DesignatedSetting::api_value`] la valeur de `details.rejected[].setting`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DesignatedSetting {
    /// `default_receivable_account_id` — le compte débiteurs.
    Receivable,
    /// `default_vat_payable_account_id` — la TVA due.
    VatPayable,
    /// `default_payable_account_id` — le compte créanciers.
    Payable,
    /// `default_vat_recoverable_account_id` — la TVA récupérable.
    VatRecoverable,
}

impl DesignatedSetting {
    /// La valeur de `details.rejected[].setting` : `receivable`, `vatPayable`,
    /// `payable`, `vatRecoverable`.
    pub fn api_value(self) -> &'static str {
        match self {
            Self::Receivable => "receivable",
            Self::VatPayable => "vatPayable",
            Self::Payable => "payable",
            Self::VatRecoverable => "vatRecoverable",
        }
    }
}

/// Un compte désigné aux réglages de facturation dont le **type** ne convient
/// plus au réglage qui le désigne (Story 35-3, #537) : un compte débiteurs
/// retypé en passif, des créanciers retypés en actif…
///
/// Comme [`NonPostableAccount`], il n'est construit que pour un compte **de la
/// société et actif** (un compte absent, étranger ou archivé reste
/// [`DbError::InactiveOrInvalidAccounts`] et prime — au solde du reste,
/// `ConfigurationRequired`, Story 36-9) : son numéro est toujours connu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrongTypeDesignatedAccount {
    pub account_id: i64,
    /// Numéro du compte au plan comptable.
    pub account_number: String,
    /// Le réglage qui le désigne.
    pub setting: DesignatedSetting,
    /// Le type que ce réglage exige (`VAT_SETTING_ACCOUNT_TYPES` et
    /// `CLAIM_SETTING_ACCOUNT_TYPES` de `company_invoice_settings`).
    pub expected_type: AccountType,
    /// Le type que le compte porte au moment d'écrire (validation d'une
    /// facture ou d'une facture fournisseur, solde du reste).
    pub actual_type: AccountType,
    /// Story 85-4a (Q-4a-3) — pour un compte du bon type mais **sans le rôle**
    /// que l'écriture codée exige (TVA due de la validation d'une facture
    /// codée) : le rôle exigé (`VatPayable`) et le rôle porté (`None` = aucun).
    /// `None` pour un refus de type seul (Story 35-3).
    pub role: Option<RoleRefuse>,
}

/// Story 85-4a (Q-4a-3) — le rôle exigé d'un compte désigné et celui qu'il porte,
/// valeurs de l'API (`AccountRole::as_str`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleRefuse {
    pub expected: &'static str,
    pub actual: Option<String>,
}

/// Liste **triée et non vide** des comptes désignés de mauvais type d'un refus
/// (Story 35-3, #537).
///
/// Champ privé : seul [`WrongTypeDesignatedAccounts::new`] la construit. Tri
/// par numéro dans l'ordre lexicographique de la chaîne — l'ordre de
/// [`NonPostableAccounts`] —, puis par identifiant et par réglage
/// (`Receivable < VatPayable < Payable < VatRecoverable`) : le message et
/// `details.rejected` suivent cet ordre, quel que soit celui des rôles écrits.
/// Un même compte désigné pour deux réglages et faux pour les deux y figure deux
/// fois, une par réglage : chaque phrase du message nomme un réglage à corriger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrongTypeDesignatedAccounts(Vec<WrongTypeDesignatedAccount>);

impl WrongTypeDesignatedAccounts {
    /// Construit la liste : tri (numéro lexicographique, identifiant, réglage),
    /// puis dédoublonnage par `(identifiant, réglage)`.
    ///
    /// **Précondition** : au moins un compte (`debug_assert!`), comme
    /// [`NonPostableAccounts::new`].
    pub fn new(accounts: impl IntoIterator<Item = WrongTypeDesignatedAccount>) -> Self {
        let mut list: Vec<WrongTypeDesignatedAccount> = accounts.into_iter().collect();
        list.sort_by(|a, b| {
            a.account_number
                .cmp(&b.account_number)
                .then(a.account_id.cmp(&b.account_id))
                .then(a.setting.cmp(&b.setting))
        });
        list.dedup_by(|a, b| a.account_id == b.account_id && a.setting == b.setting);
        debug_assert!(
            !list.is_empty(),
            "WrongTypeDesignatedAccounts::new : la liste des comptes refusés est vide"
        );
        Self(list)
    }

    /// Les comptes, dans l'ordre d'affichage.
    pub fn iter(&self) -> impl Iterator<Item = &WrongTypeDesignatedAccount> {
        self.0.iter()
    }

    /// Nombre d'entrées (une par compte et par réglage).
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Toujours faux pour une liste construite par [`Self::new`] (précondition).
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// **Seul constructeur** du détail JSON du refus
    /// `DESIGNATED_ACCOUNT_WRONG_TYPE` : `{ "rejected": [{ "accountId",
    /// "accountNumber", "setting", "expectedType", "actualType" }] }`, dans
    /// l'ordre de la liste ; les types en valeurs de l'API (`Asset`,
    /// `Liability`, `Revenue`, `Expense`).
    pub fn details(&self) -> serde_json::Value {
        let rejected: Vec<serde_json::Value> = self
            .0
            .iter()
            .map(|a| {
                let mut v = serde_json::json!({
                    "accountId": a.account_id,
                    "accountNumber": a.account_number,
                    "setting": a.setting.api_value(),
                    "expectedType": a.expected_type.as_str(),
                    "actualType": a.actual_type.as_str(),
                });
                // Story 85-4a (Q-4a-3) : le rôle, seulement pour un refus de rôle.
                if let (Some(r), Some(o)) = (&a.role, v.as_object_mut()) {
                    o.insert("expectedRole".into(), r.expected.into());
                    o.insert(
                        "actualRole".into(),
                        r.actual.clone().map_or(serde_json::Value::Null, Into::into),
                    );
                }
                v
            })
            .collect();
        serde_json::json!({ "rejected": rejected })
    }
}

/// La pièce dont le numéro ne peut pas être produit —
/// [`DbError::NumberFormatUnrenderable`] (Story 35-1, #948).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberedDocument {
    /// Une facture, à sa validation (`invoice_number_format`).
    Invoice,
    /// Un avoir, à sa création (`credit_note_number_format`).
    CreditNote,
}

impl NumberedDocument {
    /// La valeur de `details.document` : `invoice`, `credit_note`.
    pub fn api_value(self) -> &'static str {
        match self {
            Self::Invoice => "invoice",
            Self::CreditNote => "credit_note",
        }
    }
}

/// Pourquoi le numéro ne peut pas être produit —
/// [`DbError::NumberFormatUnrenderable`] (Story 35-1, #948, D4, D5). Quatre causes,
/// et quatre seulement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberFormatCause {
    /// Le rendu dépasse 64 caractères — en pratique un nom d'exercice long sous
    /// un format qui le reprend (`{FY}`), que la validation des réglages compte
    /// pour 16 caractères seulement (D6).
    TooLong,
    /// Le nom de l'exercice porte une accolade et le format le reprend.
    BraceInFiscalYearName,
    /// Le numéro rendu est déjà attribué dans la société (`uq_invoices_number`,
    /// `uq_credit_notes_number`) : format sans compteur, ou sans exercice sur deux
    /// exercices, ou `{YEAR}` sur deux exercices de même année de début (D5).
    Duplicate,
    /// Le format enregistré ne se lit pas (posé hors de la route : SQL direct,
    /// version antérieure).
    InvalidFormat,
}

impl NumberFormatCause {
    /// La valeur de `details.cause` : `too_long`, `brace_in_fiscal_year_name`,
    /// `duplicate`, `invalid_format`.
    pub fn api_value(self) -> &'static str {
        match self {
            Self::TooLong => "too_long",
            Self::BraceInFiscalYearName => "brace_in_fiscal_year_name",
            Self::Duplicate => "duplicate",
            Self::InvalidFormat => "invalid_format",
        }
    }

    /// La cause d'une erreur de [`kesh_core::invoice_format::render`] ; `None`
    /// pour [`kesh_core::invoice_format::FormatError::InvalidSeq`], que le
    /// `CHECK next_number >= 1` de la base interdit (un invariant, non un refus).
    pub fn from_render_error(err: &kesh_core::invoice_format::FormatError) -> Option<Self> {
        use kesh_core::invoice_format::FormatError as F;
        match err {
            F::InvalidSeq(_) => None,
            F::RenderedTooLong(_) => Some(Self::TooLong),
            F::FiscalYearNameBrace(_) => Some(Self::BraceInFiscalYearName),
            F::Empty
            | F::TemplateTooLong(_)
            | F::IllegalCharacter(_)
            | F::UnknownPlaceholder(_)
            | F::InvalidSeqPadding(_)
            | F::NoPlaceholder
            | F::NoSeq
            | F::UnmatchedBrace
            | F::NotNumberingShape => Some(Self::InvalidFormat),
        }
    }
}

/// Ce qu'un changement de compte analytique toucherait dans une période close —
/// porté par [`DbError::ProjectReassignmentClosedPeriod`] et
/// [`DbError::ProjectReassignmentClosedPeriodAdminOnly`] (Story 36-16a, #1167),
/// rendu en `details { entryCount, fiscalYears, lockedThrough }`.
///
/// Une écriture est **exposée** si elle changerait (une de ses lignes ne porte
/// pas encore le compte visé) et qu'elle est dans un exercice clos, dans un
/// exercice suivi d'un exercice clos, ou datée au plus tard de la borne du
/// verrou des livres (seuil inclusif).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosedPeriodExposure {
    /// Nombre d'écritures exposées **qui changeraient**.
    pub entry_count: usize,
    /// Les exercices **clos en cause**, sans doublon : celui d'une écriture
    /// exposée s'il est clos, sinon l'exercice postérieur clos qui l'expose ; dans
    /// l'ordre des exercices des écritures (date de début croissante).
    pub fiscal_years: Vec<String>,
    /// La borne du verrou des livres, quand au moins une écriture qui changerait
    /// est datée au plus tard de cette borne ; `None` sinon.
    pub locked_through: Option<chrono::NaiveDate>,
}

/// L'erreur de [`crate::repositories::accounts::apply_groups`] (Story 46-5a,
/// AC-3) : la [`DbError`] de l'étape qui a échoué, et **l'étape** — rang de la
/// proposition dans la demande et, quand l'étape porte sur un compte, son
/// identifiant. **Pas d'enveloppe dans `DbError`** : la route rejoue sur
/// `source` (interblocage) et ajoute l'étape à la réponse de `source`
/// (`details.groupStep`), sans toucher aux correspondances existantes.
///
/// `group_index` vaut `None` pour une erreur hors proposition (verrou de la
/// société, commit) et pour un refus [`DbError::AccountGroupInvalid`], qui
/// porte déjà son rang.
#[derive(Debug, Error)]
#[error("{source}")]
pub struct GroupStepError {
    /// Rang de la proposition dans `groups` (à partir de 0).
    pub group_index: Option<usize>,
    /// Le compte de l'étape (membre, ou compte d'un rattachement, d'une
    /// réutilisation), quand l'étape porte sur un compte.
    pub account_id: Option<i64>,
    /// L'erreur de l'étape, inchangée.
    pub source: DbError,
}

impl GroupStepError {
    /// Une erreur rattachée à aucune proposition.
    pub fn bare(source: DbError) -> Self {
        Self {
            group_index: None,
            account_id: None,
            source,
        }
    }

    /// Une erreur de l'étape `(group_index, account_id)`.
    pub fn at(group_index: usize, account_id: Option<i64>, source: DbError) -> Self {
        Self {
            group_index: Some(group_index),
            account_id,
            source,
        }
    }
}

/// Story 85-4a — une ligne chiffrée sans code d'une facture à valider
/// (`VAT_CODE_REQUIRED`, `details.lines[]`) : sa position (1-based) et la
/// proposition du moment, que l'écran montre sans l'appliquer (C-4a-7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneSansCode {
    pub position: usize,
    pub proposed_vat_code_id: Option<i64>,
    pub proposed_source: Option<&'static str>,
}

/// Story 85-4a — les refus d'un **document de vente codé**, portés par
/// [`DbError::VatDocumentRefused`]. `line` est la **position 1-based de la ligne
/// de facture** (jamais un rang d'écriture), absente pour un article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusDocumentTva {
    /// Code inconnu ou d'une autre société (`400 VAT_CODE_NOT_FOUND`, sans fuite).
    CodeNotFound {
        line: Option<usize>,
        vat_code_id: i64,
    },
    /// Code désactivé (`400 VAT_CODE_INACTIVE`) — l'article qui change de code.
    CodeInactive {
        line: Option<usize>,
        vat_code_id: i64,
    },
    /// Code d'achat, de correction, d'acquisition, de diminution ou étranger
    /// sur un article ou une ligne de vente (`400 VAT_SALE_CODE_EXPECTED`, C-4a-10).
    SaleCodeExpected {
        line: Option<usize>,
        vat_code_id: i64,
    },
    /// `productId` inconnu ou d'une autre société (`400
    /// INVOICE_LINE_PRODUCT_NOT_FOUND`, C-4a-22), première ligne refusée.
    ProductNotFound { line: usize, product_id: i64 },
    /// Type de prix `gross` (`400 PRICE_TYPE_NOT_SERVED`, C-0-7) ; `line`
    /// absente pour un article ou un réglage.
    PriceTypeNotServed { line: Option<usize> },
    /// Ligne chiffrée sans code à la validation d'une année servie
    /// (`400 VAT_CODE_REQUIRED`, AC-7, C-0-8).
    CodeRequired { lines: Vec<LigneSansCode> },
    /// Story 86-4c (AC-2, AC-4, C-4c-1) — à la validation d'une facture d'une
    /// année en TDFN ou au taux forfaitaire (convenu), une ligne chiffrée dont le
    /// code est une vente imposable **sans activité** : `400
    /// VAT_CODE_NOT_VALID_FOR_METHOD` (le code du rang 4), `details { line,
    /// vatCodeId, vatCode, reason: "activity_missing" }` ; `vat_code` = le code
    /// court.
    CodeWithoutActivity {
        line: usize,
        vat_code_id: i64,
        vat_code: String,
    },
    /// Story 86-4c (AC-16, art. 77 al. 3 et 97 al. 3 OTVA) — à la même
    /// validation, une ligne chiffrée au code de vente à option (chiffre 205) :
    /// `400 VAT_CODE_NOT_VALID_FOR_METHOD`, `details { line, vatCodeId, vatCode,
    /// reason: "option_not_allowed" }`.
    OptionNotAllowed {
        line: usize,
        vat_code_id: i64,
        vat_code: String,
    },
    /// Un champ de codage (`vatCodeId`, `productId`) sur une ligne non chiffrée
    /// (`400 VALIDATION_ERROR`, `details { line, field }`).
    UnpricedLineField { line: usize, field: &'static str },
    /// Numéro TVA d'un contact mal formé (`400 CONTACT_VAT_NUMBER_INVALID`).
    /// La cause fermée rendue par `kesh-core` (numéro suisse ou étranger) ; sa
    /// valeur d'API (`details.reason`) est `cause.as_str()`. Revues de code P1
    /// (M1), P3 (L-1) : une cause traduite, jamais le texte de `kesh-core`, et
    /// une seule écriture des valeurs de `reason`.
    ContactVatNumberInvalid {
        cause: kesh_core::accounting::vat_settings::NumeroTvaContactInvalide,
    },
    /// Story 85-7a (AC-2) — en TTC, la TVA d'une ligne de facture fournisseur
    /// n'est pas inférieure à son brut (`400 SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`).
    SupplierLineVatNotBelowGross { line: usize },
    /// Story 85-7a (AC-5) — `vatAmount` sur une ligne d'acquisition ou de TVA
    /// seule (`400 SUPPLIER_LINE_VAT_NOT_ALLOWED`).
    SupplierLineVatNotAllowed { line: usize },
    /// Story 85-7a (revue de code P3, HIGH-1, registre C-0-17) — une ligne codée
    /// « sans impôt préalable » porte une TVA : TVA saisie > 0 (`field`
    /// `vatAmount`) ou ligne de TVA seule (`field` `vatCodeId`). Même code d'API
    /// que [`Self::SupplierLineVatNotAllowed`], message propre.
    SupplierLineNoInputTaxCarriesVat { line: usize, field: &'static str },
    /// Story 85-7a (AC-1, AC-5, AC-9) — un champ de la ligne de facture
    /// fournisseur hors de sa forme (`400 VALIDATION_ERROR`, `details { line,
    /// field }`) : `vatAmount` négatif ou hors du centime, `declaredBaseAmount`
    /// nul ou hors du centime, `vatRate`, `quantity` d'une ligne de TVA seule.
    SupplierLineField { line: usize, field: &'static str },
    /// Story 85-7a (AC-6, C-7a-10) — un code d'un autre genre que `purchase` ou
    /// `acquisition`, ou d'une autre juridiction, sur une ligne fournisseur ; ou
    /// un code d'acquisition sur une ligne de TVA seule (`400
    /// SUPPLIER_LINE_VAT_CODE_KIND`, `details { line, kind, jurisdiction }`).
    SupplierLineVatCodeKind {
        line: usize,
        vat_code_id: i64,
        kind: &'static str,
        jurisdiction: String,
    },
    /// Story 85-7a (AC-8, C-7a-17) — acquisition dont le code n'a pas de taux à
    /// la date de la pièce (`400 VAT_ACQUISITION_RATE_MISSING`).
    AcquisitionRateMissing {
        line: usize,
        vat_code_id: i64,
        date: chrono::NaiveDate,
    },
    /// Story 85-7a (AC-17, C-7a-20) — le compte de TVA des réglages n'a pas le
    /// rôle attendu (`400 SUPPLIER_VAT_ACCOUNT_INVALID`). Revue de code P2
    /// (LOW-3) : le compte en cause est une **énumération** ; `details.role`
    /// (valeur d'`AccountRole`), `details.setting` (code de
    /// `DESIGNATED_ACCOUNT_COLUMNS`) et la clé du message s'en déduisent par
    /// [`RefusDocumentTva::role_et_reglage_du_compte_d_achat`].
    SupplierVatAccountInvalid {
        compte: kesh_core::accounting::purchase::CompteTvaAchat,
        /// Le numéro du compte désigné, que nomme le message (revue de code P1,
        /// M2) ; pas dans `details`, dont le contrat est fixé (C-7a-20).
        account_number: String,
    },
    /// Story 85-7a (AC-16, C-7a-13) — le Σ brut des lignes résolues diffère du
    /// montant du QR (`400 AMOUNT_MISMATCH`), jugé après le code et le taux.
    AmountMismatch {
        expected: rust_decimal::Decimal,
        actual: rust_decimal::Decimal,
    },
}

impl RefusDocumentTva {
    /// Le code d'erreur de l'API.
    pub fn code(&self) -> &'static str {
        match self {
            Self::CodeNotFound { .. } => "VAT_CODE_NOT_FOUND",
            Self::CodeInactive { .. } => "VAT_CODE_INACTIVE",
            Self::SaleCodeExpected { .. } => "VAT_SALE_CODE_EXPECTED",
            Self::ProductNotFound { .. } => "INVOICE_LINE_PRODUCT_NOT_FOUND",
            Self::PriceTypeNotServed { .. } => "PRICE_TYPE_NOT_SERVED",
            Self::CodeRequired { .. } => "VAT_CODE_REQUIRED",
            // Story 86-4c (C-4c-1) : le code du rang 4, jamais un second littéral.
            Self::CodeWithoutActivity { .. } | Self::OptionNotAllowed { .. } => {
                kesh_core::accounting::vat_lines::CodeRefusTva::NotValidForMethod.as_str()
            }
            Self::UnpricedLineField { .. } => "VALIDATION_ERROR",
            Self::ContactVatNumberInvalid { .. } => "CONTACT_VAT_NUMBER_INVALID",
            Self::SupplierLineVatNotBelowGross { .. } => "SUPPLIER_LINE_VAT_NOT_BELOW_GROSS",
            Self::SupplierLineVatNotAllowed { .. }
            | Self::SupplierLineNoInputTaxCarriesVat { .. } => "SUPPLIER_LINE_VAT_NOT_ALLOWED",
            Self::SupplierLineField { .. } => "VALIDATION_ERROR",
            Self::SupplierLineVatCodeKind { .. } => "SUPPLIER_LINE_VAT_CODE_KIND",
            Self::AcquisitionRateMissing { .. } => "VAT_ACQUISITION_RATE_MISSING",
            Self::SupplierVatAccountInvalid { .. } => "SUPPLIER_VAT_ACCOUNT_INVALID",
            Self::AmountMismatch { .. } => "AMOUNT_MISMATCH",
        }
    }

    /// Le rôle attendu (valeur d'`AccountRole`) et le réglage
    /// ([`DesignatedSetting`]) d'un compte de TVA d'achat, lus par l'API (détails,
    /// clé du message) ; `match` exhaustif (revue de code P2, LOW-3). La colonne
    /// du réglage et le numéro du compte, eux, se choisissent dans
    /// `refus_d_achat` (`supplier_invoices.rs`), sur le même `CompteTvaAchat`.
    pub fn role_et_reglage_du_compte_d_achat(
        compte: kesh_core::accounting::purchase::CompteTvaAchat,
    ) -> (&'static str, DesignatedSetting) {
        use kesh_core::accounting::purchase::CompteTvaAchat;
        match compte {
            CompteTvaAchat::ImpotPrealable => ("VatRecoverable", DesignatedSetting::VatRecoverable),
            CompteTvaAchat::TvaDue => ("VatPayable", DesignatedSetting::VatPayable),
        }
    }
}

/// Un refus propre au **recodage** des lignes sans code TVA (Story 82-3b,
/// AC-4), porté par [`DbError::VatRecodingRefused`] — patron de
/// [`DbError::VatLineRefused`]. Énumération **ouverte** à la Story 82-4a
/// (appariement), dont les variantes se rangent d'elles-mêmes parmi les refus
/// d'élément (`repositories::vat_recoding::refus_d_element` classe la variante
/// entière).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusRecodage {
    /// L'écriture est datée avant le 1er janvier de la première année
    /// assujettie réglée ; `year` = `None` si la société n'en a aucune.
    /// `400 VAT_RECODING_BEFORE_FIRST_YEAR`.
    BeforeFirstYear { year: Option<i32> },
    /// La ligne citée porte déjà un code. `409 VAT_RECODING_LINE_ALREADY_CODED`.
    LineAlreadyCoded { line_id: i64 },
    /// L'année est décomptée selon les contre-prestations reçues (C-82-3b-11).
    /// `409 VAT_RECODING_RECEIVED_MODE`.
    ReceivedMode,
    /// TDFN ou taux forfaitaire, et l'écriture porte une ligne sur un compte de
    /// TVA (C-82-3b-12). `409 VAT_RECODING_NET_RATE_VAT_LINE`.
    NetRateVatLine {
        method: kesh_core::accounting::vat_codes::VatMethod,
    },
    /// Story 82-4a (AC-4, pas 2) — une paire confirmée ne figure plus, à
    /// l'identique, parmi celles que Kesh propose sur l'état relu sous verrou
    /// (défaut de compte, code, taux ou réglage changés depuis l'aperçu, ou
    /// ligne citée étrangère à l'écriture) ; `tax_line_id` = la première, par
    /// `taxLineId` croissant. `409 VAT_PAIRING_NO_LONGER_MATCHES`.
    PairingNoLongerMatches { tax_line_id: i64 },
}

impl RefusRecodage {
    /// Le code d'erreur de l'API.
    pub fn code(&self) -> &'static str {
        match self {
            Self::BeforeFirstYear { .. } => "VAT_RECODING_BEFORE_FIRST_YEAR",
            Self::LineAlreadyCoded { .. } => "VAT_RECODING_LINE_ALREADY_CODED",
            Self::ReceivedMode => "VAT_RECODING_RECEIVED_MODE",
            Self::NetRateVatLine { .. } => "VAT_RECODING_NET_RATE_VAT_LINE",
            Self::PairingNoLongerMatches { .. } => "VAT_PAIRING_NO_LONGER_MATCHES",
        }
    }
}

/// Un fournisseur au nom trop long pour la banque (#2297,
/// [`DbError::PaymentBatchCreditorNameTooLong`]) : le nom de sa fiche, et sa longueur
/// dans le fichier de paiement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditorNameTooLong {
    pub contact_id: i64,
    pub contact_name: String,
    pub length: usize,
}

/// Erreurs des opérations de persistance MariaDB.
///
/// Les messages `Display` sont destinés au logging serveur uniquement.
/// `kesh-api` mappe chaque variante vers un code HTTP et un message traduit
/// via `kesh-i18n`. Ne jamais exposer le `Display` au frontend.
///
/// **Important** : cette enum ne dérive PAS `From<sqlx::Error>` pour forcer
/// tous les call sites à passer par `map_db_error`, garantissant ainsi que
/// les violations de contraintes sont correctement classifiées.
#[derive(Debug, Error)]
pub enum DbError {
    /// Entité introuvable (SELECT sans résultat sur une opération qui en attend un).
    #[error("Entité non trouvée")]
    NotFound,

    /// Un refus de la fiche de bail décidé dans la transaction du dépôt (Story
    /// 80-1a) — rendu par la route sous un code `LEASE_*`.
    #[error("Fiche de bail refusée : {0:?}")]
    Lease(LeaseRefusal),

    /// Un refus d'un immeuble ou d'un objet décidé dans la transaction du dépôt
    /// (Story 80-4a) — rendu par la route sous un code `BUILDING_*`.
    #[error("Immeuble ou objet refusé : {0:?}")]
    Building(BuildingRefusal),

    /// Verrouillage optimiste : version en base ≠ version fournie dans l'UPDATE.
    #[error("Conflit de version — l'entité a été modifiée par un autre utilisateur")]
    OptimisticLockConflict,

    /// Story 70-1a (#1832, F4) — retrait de la **dernière** entrée de
    /// l'historique des prix d'un article : un article garde toujours un prix.
    /// Mappé vers 409 `PRODUCT_PRICE_LAST_ENTRY` côté API.
    #[error("Dernière entrée de l'historique des prix — un article garde toujours un prix")]
    ProductPriceLastEntry,

    /// Story 70-1c (#1832, DP18, F3) — une date **passée** (avant le jour de
    /// Zurich) ne s'ajoute à l'historique des prix que par un administrateur
    /// connecté. Mappé vers **403** `PRODUCT_PRICE_PAST_FORBIDDEN` côté API : un
    /// geste permis à l'Administrateur et refusé au rôle (critère M6).
    #[error("Date passée — seul un administrateur ajoute un prix à une date passée")]
    ProductPricePastForbidden,

    /// Story 70-1c (#1832, DP18, F4) — **par le `PUT` de l'article**, le prix déjà
    /// fixé pour aujourd'hui ne se remplace que par un administrateur connecté
    /// (sauf le jour de la création de l'article, DP20) : la fiche renvoie un prix
    /// que personne n'a saisi, et l'écraserait en silence. Un comptable le
    /// remplace par `products::replace_price` (Story 70-1b-4, G1). Mappé vers
    /// **403** `PRODUCT_PRICE_TODAY_LOCKED` côté API.
    #[error("Prix du jour déjà fixé — la fiche de l'article ne le remplace pas")]
    ProductPriceTodayLocked,

    /// Story 70-1b-4 (#1832, G1, F3) — seule l'entrée datée d'**aujourd'hui**
    /// (jour de Zurich) se remplace ; une entrée passée ou future, jamais, quel
    /// que soit le rôle. Mappé vers **409** `PRODUCT_PRICE_NOT_TODAY` côté API :
    /// l'administrateur subit aussi ce refus (critère M6).
    #[error("Prix non daté d'aujourd'hui — seul le prix du jour se remplace")]
    ProductPriceNotToday,

    /// Contrainte d'unicité violée (code MariaDB 1062).
    #[error("Contrainte d'unicité violée : {0}")]
    UniqueConstraintViolation(String),

    /// Contrainte de clé étrangère violée (codes MariaDB 1451/1452).
    #[error("Contrainte de clé étrangère violée : {0}")]
    ForeignKeyViolation(String),

    /// Contrainte CHECK violée (code MariaDB 4025, MySQL 3819).
    #[error("Contrainte CHECK violée : {0}")]
    CheckConstraintViolation(String),

    /// Transition d'état métier interdite (ex: re-clôturer un exercice déjà
    /// clos — idempotence de `close`). Mappé vers HTTP 409 Conflict côté API.
    ///
    /// **Note (Story 14-2)** : la réouverture d'un exercice clos est désormais
    /// **autorisée** (via `fiscal_years::reopen`, Admin + motif + audit). Ses
    /// conflits métier (déjà ouvert, garde LIFO) sont émis en
    /// [`DbError::Invariant`] namespacés (message distinct localisé au mapper),
    /// **pas** via cette variante dont le `Display` est log-only.
    #[error("Transition d'état interdite : {0}")]
    IllegalStateTransition(String),

    /// L'exercice comptable est clôturé (FR24, CO art. 957-964) — aucune
    /// écriture ne peut y être ajoutée, modifiée ou supprimée. Variante
    /// dédiée (séparée d'`IllegalStateTransition`) pour permettre un
    /// mapping API stable, non dépendant du contenu du message texte.
    #[error("Exercice clôturé — modification interdite (CO art. 957-964)")]
    FiscalYearClosed,

    /// Un exercice **postérieur** est clôturé (Story 15-8a, #532, C-15-8-22 ;
    /// Stories 15-12a et 15-12b, #543).
    ///
    /// Le bilan est **cumulatif** (`kesh-report/src/balance_sheet.rs`) : toucher
    /// à ce qui précède un exercice clos change son bilan. Rendue par :
    /// - le `PUT` d'une écriture (`journal_entries::update`) dont un exercice
    ///   postérieur est clos ;
    /// - **toute création** d'écriture dans un tel exercice
    ///   (`journal_entries::create_in_tx_inner`, Story 15-12b — saisie,
    ///   contre-passation, et les dix-sept autres routes qui écrivent au
    ///   journal ; dans `failed[]` pour l'acceptation par lot du rapprochement) ;
    /// - **toute suppression** (`journal_entries::delete_in_tx` : la route
    ///   `DELETE` et, depuis la Story 15-12b, la dévalidation d'une facture) ;
    /// - la **création** d'un exercice (`fiscal_years::create`, Story 15-12a)
    ///   dont la date de début précède celle d'un exercice clos.
    ///
    /// Depuis la Story 15-12a, `fiscal_years::close` refuse de clôturer tant
    /// qu'un exercice antérieur est ouvert ([`DbError::EarlierFiscalYearOpen`]) :
    /// « N ouvert, N+1 clos » n'est plus atteignable **à partir d'un état sain**.
    /// Il subsiste dans les données héritées (version antérieure, sauvegarde
    /// restaurée) — d'où ces gardes, et le bandeau de l'écran des exercices qui
    /// le signale (Story 15-12b). Le refus nomme le **plus proche**
    /// postérieur clos. Mappé vers HTTP **400** `LATER_FISCAL_YEAR_CLOSED` —
    /// l'état d'un exercice, comme `FISCAL_YEAR_CLOSED`, pas un conflit sur
    /// l'objet.
    #[error("Exercice postérieur {fiscal_year_name} clôturé — écriture refusée")]
    LaterFiscalYearClosed {
        fiscal_year_id: i64,
        fiscal_year_name: String,
    },

    /// La création d'un exercice est refusée, dans une société multi-devises :
    /// un exercice **postérieur** est **mono-devise** (Story 37-1, D-CR7-2).
    ///
    /// Un exercice mono-devise d'une société multi-devises est un exercice clos
    /// à l'activation (puis peut-être rouvert) : les exercices mono-devise
    /// forment toujours un préfixe de l'ordre chronologique, et aucun exercice
    /// multi-devises ne se crée avant eux. Rendue par `fiscal_years::create`,
    /// **après** [`DbError::LaterFiscalYearClosed`] (un exercice clos parle
    /// d'abord). Mappé vers HTTP **400** `LATER_FISCAL_YEAR_MONO_CURRENCY`,
    /// mêmes `details` que `LATER_FISCAL_YEAR_CLOSED` ; code distinct, car
    /// l'exercice visé peut être ouvert (rouvrir n'y fait rien).
    #[error("Exercice postérieur {fiscal_year_name} mono-devise — création refusée")]
    LaterFiscalYearMonoCurrency {
        fiscal_year_id: i64,
        fiscal_year_name: String,
    },

    /// Un compte de différence de change est refusé (Story 37-1, AC-3,
    /// AC-4 bis) : réglage de la société (`companies::update_currency_settings`),
    /// comptes propres d'un compte en devise, ou revalidation à l'usage
    /// (`accounts::validate_fx_accounts_in_tx`). Mappé vers HTTP **400**
    /// `FX_ACCOUNT_INVALID`, `details: { field, reason[, holderAccountId] }`.
    #[error("Compte de différence de change refusé : {field:?} ({reason:?})")]
    FxAccountInvalid {
        /// Le champ visé.
        field: FxAccountField,
        /// La raison, de la liste close.
        reason: FxAccountReason,
        /// Le compte en devise qui porte ce compte propre, quand le refus
        /// porte sur ses comptes propres (`origin = Own`) ; `None` pour un
        /// compte de la société.
        holder_account_id: Option<i64>,
    },

    /// `multiCurrencyEnabled: false` sur une société multi-devises (Story 37-1,
    /// CR-7, A34) : le mode est irréversible. Mappé vers HTTP **409**
    /// `MULTI_CURRENCY_IRREVERSIBLE`, `details: {}`.
    #[error("Le mode multi-devises est irréversible")]
    MultiCurrencyIrreversible,

    /// Une devise étrangère est donnée alors que la société (ou l'exercice)
    /// est mono-devise (Story 37-1, AC-4 ; 37-3a pour l'exercice). Mappé vers
    /// HTTP **409** `MULTI_CURRENCY_DISABLED`, `details: {}` — ou
    /// `{ fiscalYearId }` quand le refus porte sur un exercice.
    #[error("Le mode multi-devises n'est pas activé")]
    MultiCurrencyDisabled {
        /// L'exercice mono-devise visé, quand le refus porte sur lui.
        fiscal_year_id: Option<i64>,
    },

    /// Une référence à un code TVA est refusée (Story tva1-4a, AC-4, AC-7) :
    /// le code par défaut d'un compte (`defaultVatCodeId`) inconnu, d'une autre
    /// société ou inactif, jugé par `accounts::create` / `update` ; ou la
    /// traduction d'une 1452 sur `fk_jel_vat_code` / `fk_accounts_default_vat_code`
    /// (raison `Unknown`). Mappé vers HTTP **400** `VALIDATION_ERROR`, message
    /// i18n nommant `field`.
    #[error("Code TVA refusé pour {field} ({reason:?})")]
    VatCodeReferenceRefused {
        /// Le champ côté API (`defaultVatCodeId`, `lines[].vat.codeId`).
        field: &'static str,
        /// La raison.
        reason: VatCodeReferenceReason,
    },

    /// Un code TVA par défaut sur un compte de TVA (rôles `VatPayable`,
    /// `VatRecoverable` et leurs variantes différées ; conception § 1.2), y
    /// compris quand c'est le rôle qui change sur un compte qui porte un défaut
    /// (Story tva1-4a, AC-4). Mappé vers HTTP **400**
    /// `VAT_DEFAULT_ON_VAT_ACCOUNT`, `details.accountId` à la modification
    /// seulement (à la création, le compte n'a pas encore d'identifiant).
    #[error("Un compte de TVA ne porte pas de code TVA par défaut")]
    VatDefaultOnVatAccount {
        /// Le compte modifié ; `None` à la création.
        account_id: Option<i64>,
    },

    /// Un refus de fond d'une écriture codée (Story tva1-4b, AC-4) : les dix
    /// codes `VAT_*` de `kesh_core::accounting::vat_lines::CodeRefusTva`, jugés
    /// par `vat_lines::controler_lignes` dans la transaction de l'écriture.
    /// Mappé vers HTTP **400** au code du refus, `details: { line }` (et
    /// `group` pour les refus de groupe, `reason` pour le rang 3).
    #[error("Ligne {} : codage TVA refusé ({})", .0.ligne, .0.code.as_str())]
    VatLineRefused(kesh_core::accounting::vat_lines::RefusTva),

    /// Story 85-4a — un refus d'un **document de vente codé** (article, ligne
    /// de facture, validation, contact) : [`RefusDocumentTva`], une table pour la
    /// réponse HTTP (`kesh-api`, `vat_document_refusal`).
    #[error("Document codé refusé ({})", .0.code())]
    VatDocumentRefused(RefusDocumentTva),

    /// Un refus du recodage des lignes sans code TVA (Story 82-3b, AC-4) :
    /// borne basse de la première année assujettie, ligne déjà codée, année en
    /// contre-prestations reçues, TDFN ou taux forfaitaire avec ligne de TVA.
    /// Élément refusé du lot (`failed[]`) ; le `400` de la lecture hors borne
    /// (`GET /vat-recoding/lines`) passe aussi par elle.
    #[error("Recodage refusé ({})", .0.code())]
    VatRecodingRefused(RefusRecodage),

    /// Un refus de règle d'un décompte de TVA (Story 84-1, C-1-17) : création
    /// d'un brouillon, suppression, dépôt, réouverture. Le refus typé porte son
    /// code stable (`RefusDecompte::as_str`) et ses données ; jamais
    /// [`DbError::IllegalStateTransition`], dont le `Display` est log-only.
    /// Mappé vers HTTP **409** par le bras générique `vat_return_db_refusal`
    /// de `kesh-api` ; les routes démêlent avant lui ceux dont leur fiche fixe
    /// le corps.
    #[error("Décompte de TVA refusé ({})", .0.as_str())]
    VatReturnRefused(kesh_core::accounting::vat_returns::RefusDecompte),

    /// Un code de devise hors de la liste ISO 4217 embarquée (Story 37-1,
    /// AC-4). Mappé vers HTTP **400** `CURRENCY_UNKNOWN`, `details: { value }`.
    #[error("Devise inconnue : {value:?}")]
    CurrencyUnknown {
        /// La valeur reçue, telle quelle.
        value: String,
    },

    /// La société n'a **aucun** cours retenu (`exchange_rates`) pour une devise
    /// et un mois (Story 37-2, AC-5 ; réutilisée par 37-3a et 37-5, sans être
    /// redéfinie). Mappé vers HTTP **404** `RATE_UNAVAILABLE`,
    /// `details: { currency, month: "AAAA-MM-01" }` — forme unique d'un cours
    /// mensuel. La forme journalière (`details.date` en plus) n'est rendue que
    /// par `GET /exchange-rates/lookup`, qui construit sa réponse directement.
    #[error("Aucun cours de change pour {currency} en {month}")]
    RateUnavailable {
        /// Code ISO 4217 de la devise.
        currency: String,
        /// Le 1er du mois.
        month: chrono::NaiveDate,
    },

    /// Changer la devise d'un compte qui porte au moins une ligne d'écriture
    /// (Story 37-1, AC-4) : la devise de chaque ligne passée est celle de son
    /// compte. Sans exception ni confirmation. Mappé vers HTTP **409**
    /// `ACCOUNT_CURRENCY_LOCKED`, `details: {}`.
    #[error("La devise du compte est verrouillée : il porte des écritures")]
    AccountCurrencyLocked,

    /// Un sous-compte demandé sous un compte de **bilan en devise** qui porte
    /// au moins une ligne d'écriture (Story 37-5, 37-5-CR-P3-1) : un compte de
    /// groupe n'est pas imputable (le parent le devient, ou l'est déjà), et son
    /// solde échappe alors à la réévaluation, et la clôture le refuserait sans
    /// recours (un compte qui a des sous-comptes actifs ne redevient pas
    /// imputable). Mappé vers
    /// HTTP **409** `ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES`,
    /// `details: { parentAccountId, parentNumber, currency }`.
    #[error("Le compte parent {parent_number} est en {currency} et porte des écritures")]
    AccountForeignParentHasEntries {
        /// Le compte parent refusé.
        parent_account_id: i64,
        /// Son numéro.
        parent_number: String,
        /// Sa devise.
        currency: String,
    },

    /// Une devise posée sur un compte que les chemins automatiques débitent en
    /// CHF (Story 37-1, AC-4) — le site en `details`. Mappé vers HTTP **409**
    /// `ACCOUNT_CURRENCY_IN_USE`.
    #[error("Le compte est employé en CHF : {site:?}")]
    AccountCurrencyInUse {
        /// Le premier site trouvé, dans l'ordre : rôle, réglages de
        /// facturation, compte bancaire, article, règle de réconciliation.
        site: CurrencyUseSite,
    },

    /// La devise d'un compte du plan lié au **solde d'un prestataire**
    /// (PayPal) ne change pas — Story 38-11b, revue P1 (M3) : la devise du
    /// solde **est** celle de son compte du plan ; la changer (devise retirée,
    /// posée ou remplacée) ferait d'un solde EUR, qui porte déjà ses
    /// transactions EUR, un solde CHF, et contournerait l'unicité par devise.
    /// Mappé vers HTTP **409** `ACCOUNT_CURRENCY_PROVIDER_LINKED`,
    /// `details: { bankAccountId }`.
    #[error("Le compte est lié au solde de prestataire {bank_account_id}")]
    AccountCurrencyProviderLinked {
        /// Le premier compte bancaire de prestataire lié, par `id`.
        bank_account_id: i64,
    },

    /// Un compte **en devise** choisi à un site de configuration qui débite en
    /// CHF (rôle, réglages de facturation, compte bancaire, article, règle de
    /// réconciliation) — Story 37-1, AC-4. Mappé vers HTTP **400**
    /// `ACCOUNT_IN_FOREIGN_CURRENCY`, `details: { accountId, currency }`.
    #[error("Le compte {account_id:?} est tenu en {currency}")]
    AccountInForeignCurrency {
        /// Le compte refusé ; `None` pour un compte en cours de création (rôle
        /// posé en même temps que la devise).
        account_id: Option<i64>,
        /// Sa devise.
        currency: String,
    },

    /// Le geste viderait de son sens un compte de différence de change désigné
    /// — par la société (gains, pertes, conversion) ou par un compte en devise
    /// (comptes propres) : devise posée, archivage, retypage hors de son type,
    /// `postable = false`, sous-compte, rôle `DefaultRevenue`, désignation
    /// « compte de produit par défaut » (Story 37-1, AC-4, AC-4 bis). Sans
    /// recours. Mappé vers HTTP **409** `ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT`,
    /// `details: { designation[, holderAccountId, holderNumber] }`.
    #[error("Le compte est un compte de différence de change ({designation:?})")]
    AccountIsFxDifferenceAccount {
        /// La désignation.
        designation: FxDesignation,
        /// Le compte en devise qui le désigne (désignation propre), le premier
        /// par identifiant ; `None` pour une désignation de la société.
        holder_account_id: Option<i64>,
        /// Le numéro de ce compte.
        holder_number: Option<String>,
    },

    /// Un compte miroir est refusé (Story 47-1, AC-4) — à la création ou à la
    /// modification d'un compte qui en désigne un. Mappé vers HTTP **400**
    /// `MIRROR_ACCOUNT_INVALID`, `details: { reason[, linkedAccountNumber] }`.
    #[error("Compte miroir refusé ({reason:?})")]
    MirrorAccountInvalid {
        /// La raison, de la liste close.
        reason: MirrorReason,
        /// Le compte en cause, pour la raison `chain` : la cible qui a déjà un
        /// miroir, ou le compte dont la source est déjà le miroir.
        linked_account_number: Option<String>,
    },

    /// Le geste viderait de son sens un compte désigné comme miroir par au
    /// moins un compte de la société, source archivée comprise (Story 47-1,
    /// AC-5). Mappé vers HTTP **409** `ACCOUNT_IS_MIRROR`,
    /// `details: { reason, sources }`.
    #[error("Le compte est le compte miroir d'un autre compte ({reason:?})")]
    AccountIsMirror {
        /// Le geste refusé.
        reason: AccountIsMirrorReason,
        /// Les comptes qui le désignent, triés par numéro (jamais vide).
        sources: Vec<MirrorSourceAccount>,
    },

    /// Une écriture porte des comptes de **deux devises étrangères
    /// différentes** (Story 37-3a, AC-4 rang 2 bis, R7). Mappé vers HTTP **400**
    /// `FX_MULTIPLE_CURRENCIES`, `details: { currencies }` (triées).
    #[error("Une écriture ne porte qu'une devise étrangère : {currencies:?}")]
    FxMultipleCurrencies {
        /// Les devises étrangères du corps, triées.
        currencies: Vec<String>,
    },

    /// La partie en devise d'une ligne est fausse (#1294) : bornes, signe, CHF
    /// arrondi à zéro ou différent de `round(montant × cours, 2)`. Refus de
    /// `kesh_core::accounting::fx::check_foreign_line`, rejugé par le dépôt ;
    /// les routes le rendent avant lui. Mappé vers HTTP **400**, code et
    /// `details` de l'erreur portée (`FX_VALUE_OUT_OF_RANGE`,
    /// `FX_LINE_ROUNDS_TO_ZERO`, `FX_AMOUNT_MISMATCH`).
    #[error("Ligne en devise refusée : {0}")]
    FxLine(kesh_core::errors::CoreError),

    /// Une ligne **sans** partie en devise vise un compte en devise (Story
    /// 37-3a, AC-4 rang 3, AC-5). Mappé vers HTTP **400**
    /// `ACCOUNT_REQUIRES_CURRENCY`, `details: { line }` (rang 1-based).
    #[error("Ligne {line} : le compte est tenu en devise, la ligne doit l'être aussi")]
    AccountRequiresCurrency {
        /// Rang 1-based de la ligne.
        line: usize,
    },

    /// Une ligne **avec** partie en devise vise un compte en devise principale
    /// (Story 37-3a, AC-4 rang 3). Mappé vers HTTP **400** `FX_ACCOUNT_IN_CHF`,
    /// `details: { line }`.
    #[error("Ligne {line} : le compte est en CHF, la ligne ne peut pas être en devise")]
    FxAccountInChf {
        /// Rang 1-based de la ligne.
        line: usize,
    },

    /// La devise **annoncée** d'une ligne diffère de celle de son compte
    /// (Story 37-3a, AC-4 rang 3). Mappé vers HTTP **400** `FX_CURRENCY_MISMATCH`,
    /// `details: { line, expected, provided }`.
    #[error("Ligne {line} : devise annoncée {provided}, compte en {expected}")]
    FxCurrencyMismatch {
        /// Rang 1-based de la ligne.
        line: usize,
        /// Devise du compte.
        expected: String,
        /// Devise annoncée.
        provided: String,
    },

    /// Une ligne `afc` ne porte pas le cours `afc` retenu par la société pour
    /// le mois de la date (Story 37-3a, AC-4 rang 4). Mappé vers HTTP **400**
    /// `FX_RATE_NOT_AFC`, `details: { line, expectedRate }` — `expectedRate`
    /// `null` quand la ligne de la société n'est pas `afc`.
    #[error("Ligne {line} : le cours n'est pas le cours AFC retenu")]
    FxRateNotAfc {
        /// Rang 1-based de la ligne.
        line: usize,
        /// Le cours `afc` retenu, `None` si la ligne de la société est d'une
        /// autre source.
        expected_rate: Option<rust_decimal::Decimal>,
    },

    /// L'écriture porte une ligne de réévaluation (Story 37-3a, AC-7) : elle ne
    /// se modifie pas (elle se supprime). Mappé vers HTTP **409**
    /// `ENTRY_IS_FX_REVALUATION`, `details: {}`.
    #[error("Une écriture de réévaluation ne se modifie pas")]
    EntryIsFxRevaluation,

    /// `accountIds` d'une réévaluation refusé (Story 37-5, AC-4) : liste vide,
    /// doublons, plus de 498 identifiants (avant la transaction), ou comptes
    /// hors de la liste admissible — autre société, inexistant, de groupe,
    /// archivé, de résultat, sans devise — sans fuite d'existence (dans la
    /// transaction). Mappé vers HTTP **400** `FX_REVALUATION_ACCOUNT_INVALID`,
    /// `details: { reason, accountIds }`, les identifiants **tels que reçus**.
    #[error("Comptes de la réévaluation refusés ({reason:?}) : {account_ids:?}")]
    FxRevaluationAccountInvalid {
        /// La raison.
        reason: crate::repositories::fx_revaluation::RevaluationAccountReason,
        /// Les identifiants fautifs, tels que reçus (vide pour `empty` et
        /// `tooMany`).
        account_ids: Vec<i64>,
    },

    /// Le calcul de la réévaluation d'un compte sort des bornes (Story 37-5,
    /// AC-4) : produit devise × cours hors de l'`i128`, CHF réévalué ou écart au
    /// delà de 10¹³. Même code et même statut que la ligne en devise de 37-3a,
    /// sans rang de ligne : HTTP **400** `FX_VALUE_OUT_OF_RANGE`,
    /// `details: { currency, accountId }`.
    #[error("Réévaluation hors bornes : compte {account_id} ({currency})")]
    FxRevaluationValueOutOfRange {
        /// La devise du compte.
        currency: String,
        /// Le compte fautif.
        account_id: i64,
    },

    /// La clôture est refusée : un compte de bilan en devise n'est pas réévalué
    /// au cours de clôture retenu par la société, ou sa devise n'a pas de cours
    /// (Story 37-5, AC-9, contrôle K9 bloquant). Rendue par
    /// `fiscal_years::close`, étape (d-bis). Mappé vers HTTP **409**
    /// `FOREIGN_ACCOUNTS_NOT_REVALUED`, `details` = ceux de K9
    /// (`{ accounts: [{ accountId, number, name, currency, delta, reason }] }`).
    #[error("Comptes en devise non réévalués : {}", .0.count)]
    ForeignAccountsNotRevalued(crate::repositories::fx_revaluation::NotRevaluedAccounts),

    /// La clôture d'un exercice est refusée : un exercice **antérieur** de la
    /// même société est encore ouvert (Story 15-12a, #543).
    ///
    /// Invariant I (`repositories::fiscal_years`, doc du module) : les exercices
    /// clôturés forment un **préfixe** de l'ordre chronologique. La variante
    /// nomme le **plus ancien** antérieur ouvert — celui qu'il faut clôturer
    /// d'abord (un plus proche serait refusé à son tour). Mappée vers HTTP
    /// **409** `EARLIER_FISCAL_YEAR_OPEN` : un refus de transition, comme la
    /// garde LIFO de la réouverture, mais avec un code dédié — l'écran traduit
    /// tout `ILLEGAL_STATE_TRANSITION` de la clôture en « déjà clôturé ».
    #[error("Exercice antérieur {fiscal_year_name} encore ouvert — clôture refusée")]
    EarlierFiscalYearOpen {
        fiscal_year_id: i64,
        fiscal_year_name: String,
    },

    /// La contre-passation au début de l'exercice suivant est refusée : aucun
    /// exercice de la société ne commence après la fin de celui de l'écriture
    /// (Story 29-1b, #232). Porte le nom de l'exercice **de l'origine**, que le
    /// message nomme. Mappée vers HTTP **409** `NEXT_FISCAL_YEAR_MISSING`.
    #[error("Aucun exercice ne suit l'exercice {fiscal_year_name} — contre-passation refusée")]
    NextFiscalYearMissing { fiscal_year_name: String },

    /// La contre-passation au début de l'exercice suivant est refusée :
    /// l'exercice qui suit celui de l'écriture est clôturé (Story 29-1b, #232).
    /// ⚠️ Aucun chemin ne le fait « disparaître » entre la lecture et la
    /// confirmation : les seules suppressions d'exercice (remise à zéro, import
    /// d'installation) vident d'abord les écritures — ordre enfants vers parents
    /// de `backup::TABLES_TO_TRUNCATE` —, et attendent donc le verrou de
    /// l'origine tenu depuis l'étape (1) (revue P1, B-5 ; passe ciblée P2, LOW-1). Le nom porté est celui de la lecture
    /// ordinaire ; un renommage concurrent le rendrait périmé, sans effet sur
    /// la décision (cosmétique, laissé tel quel). Le refus est rendu par la
    /// **confirmation verrouillante** (`fiscal_years::find_open_covering_date`),
    /// jamais par le statut de la lecture ordinaire qui a trouvé l'exercice.
    /// Mappée vers HTTP **409** `NEXT_FISCAL_YEAR_CLOSED`.
    #[error("Exercice suivant {fiscal_year_name} clôturé — contre-passation refusée")]
    NextFiscalYearClosed {
        fiscal_year_id: i64,
        fiscal_year_name: String,
    },

    /// Un ou plusieurs comptes référencés sont archivés ou n'appartiennent
    /// pas à la company courante. Variante dédiée pour exposer un message
    /// UX clair sans leak du détail interne.
    #[error("Un ou plusieurs comptes sont archivés ou invalides")]
    InactiveOrInvalidAccounts,

    /// La finalisation de l'assistant ne peut pas remplir le **compte débiteurs**
    /// ou le **compte de produit par défaut** des réglages de facturation (Story
    /// 36-19, #1200, refs #987) : chaque élément nomme le réglage en défaut et sa
    /// cause, le compte débiteurs d'abord.
    ///
    /// Levée par `company_invoice_settings::complete_default_accounts_in_tx`, que
    /// seule la finalisation appelle, et qui rend le motif en français (la route
    /// convertit elle-même ce refus) ; l'enveloppe `insert_with_defaults_in_tx`
    /// (démonstration, jeux de pièges) la ramène à
    /// [`DbError::InactiveOrInvalidAccounts`]. `error_code()` =
    /// `VALIDATION_ERROR`, le code du rendu, que la Story 36-17 reconnaît.
    #[error("Comptes par défaut de facturation inutilisables : {0:?}")]
    DefaultInvoiceAccountsUnavailable(Vec<UnavailableDefaultInvoiceAccount>),

    /// Un ou plusieurs comptes **de la société, actifs**, ne sont pas
    /// imputables : compte de regroupement (`postable = FALSE`), de résultat
    /// (rôle `CurrentYearResult`) ou de clôture (Story 15-5a, #429).
    ///
    /// Pourquoi une variante dédiée (choix C3) : ces refus étaient rendus en
    /// [`DbError::InactiveOrInvalidAccounts`], « archivés ou invalides », message
    /// faux pour ce motif — l'utilisateur cherchait un compte archivé qui ne
    /// l'était pas. Précédent : [`RevenueAccountRejection::NotPostable`], propre
    /// aux lignes de facture et donc non réutilisé.
    ///
    /// Ordre des causes : un compte inconnu, d'une autre société ou archivé
    /// reste `InactiveOrInvalidAccounts` et **prime** — cette variante ne nomme
    /// que des comptes dont l'appartenance a été contrôlée (KF-002).
    ///
    /// Construite par [`DbError::accounts_not_postable`] ; la liste est triée,
    /// dédoublonnée et non vide par construction ([`NonPostableAccounts`]).
    /// Mappé vers HTTP **400** `ACCOUNT_NOT_POSTABLE`, détail
    /// [`NonPostableAccounts::details`].
    #[error("Un ou plusieurs comptes ne sont pas imputables")]
    AccountsNotPostable(NonPostableAccounts),

    /// Un ou plusieurs comptes **désignés dans les réglages de facturation** —
    /// créance, TVA due, créanciers, TVA récupérable —, de la société et actifs,
    /// ne sont pas imputables au moment où un flux automatique veut y écrire
    /// (Story 15-5d, #429 ; choix C27, C28).
    ///
    /// Jumelle de [`DbError::AccountsNotPostable`] : **même code**
    /// (`ACCOUNT_NOT_POSTABLE`), **même détail** ([`NonPostableAccounts::details`]),
    /// un seul contrat pour l'intégrateur. Elle n'en diffère que par le
    /// **message**, qui dit où agir — *Administration → Facturation* — et qui peut le
    /// faire (un administrateur, choix C36) : le compte n'a pas été choisi dans
    /// la requête, il vient des réglages.
    ///
    /// Émise par le contrôle des comptes désignés
    /// (`company_invoice_settings::DesignatedAccountsSnapshot::check_written`),
    /// à la validation d'une facture et à la saisie (ou la complétion) d'une
    /// facture fournisseur. Un compte désigné absent, d'une autre société ou
    /// archivé reste [`DbError::InactiveOrInvalidAccounts`] et prime (C49).
    #[error(
        "Un ou plusieurs comptes désignés dans les réglages de facturation ne sont pas imputables"
    )]
    DesignatedAccountsNotPostable(NonPostableAccounts),

    /// Un ou plusieurs comptes **désignés dans les réglages de facturation** —
    /// créance, TVA due, créanciers, TVA récupérable —, de la société et actifs,
    /// n'ont plus le **type** que leur réglage exige au moment où la validation
    /// d'une facture ou d'une facture fournisseur veut y écrire (Story 35-3,
    /// #537) : un compte retypé après sa désignation (la page des réglages ne
    /// contrôle le type qu'à l'enregistrement). Depuis la Story 36-9 (#1044),
    /// le **solde du reste** le rendait aussi pour le compte de TVA due des
    /// réglages ; la Story 85-1 (#1198) lève ce refus : le solde corrige la TVA
    /// sur le compte que la vente a crédité, dont le type n'est plus contrôlé.
    ///
    /// Mappé vers HTTP **400 `DESIGNATED_ACCOUNT_WRONG_TYPE`**, détail
    /// [`WrongTypeDesignatedAccounts::details`]. Le message nomme chaque compte,
    /// son réglage, son type et le type attendu, puis dit qui agit et où — un
    /// administrateur, dans *Administration → Facturation*.
    ///
    /// Ordre des causes (`check_written`) : un compte désigné absent, étranger
    /// ou archivé reste [`DbError::InactiveOrInvalidAccounts`] et **prime** ;
    /// cette variante prime à son tour sur
    /// [`DbError::DesignatedAccountsNotPostable`] — un compte à la fois retypé
    /// et non imputable n'est nommé que par elle.
    #[error(
        "Un ou plusieurs comptes désignés dans les réglages de facturation n'ont pas le type que leur réglage exige"
    )]
    DesignatedAccountsWrongType(WrongTypeDesignatedAccounts),

    /// Le numéro d'une facture (à sa validation) ou d'un avoir (à sa création) ne
    /// peut pas être produit par le format enregistré dans *Administration →
    /// Facturation* (Story 35-1, #948, D4, D5) : rendu trop long, accolade dans le
    /// nom de l'exercice, numéro déjà attribué, format illisible.
    ///
    /// Même famille que [`DbError::DesignatedAccountsNotPostable`] : une
    /// configuration qui refuse à l'usage. Mappé vers HTTP **400
    /// `NUMBER_FORMAT_UNRENDERABLE`**, `details { document, cause }` ; le message
    /// nomme le format, l'exercice et la cause, et dit où corriger. Rien n'est
    /// écrit : la transaction est annulée, et le numéro tiré du compteur avec elle.
    /// Jusqu'à la v0.17.6, ces cas rendaient `500 INTERNAL_ERROR` (rendu) ou `409
    /// RESOURCE_CONFLICT` (numéro déjà attribué).
    #[error("Le numéro ne peut pas être produit par le format « {format} » ({cause:?})")]
    NumberFormatUnrenderable {
        document: NumberedDocument,
        cause: NumberFormatCause,
        /// Le format enregistré, tel quel.
        format: String,
        /// Le nom de l'exercice de la pièce.
        fiscal_year_name: String,
        /// Le numéro déjà attribué — cause `Duplicate` seulement (Story 115-3a).
        number: Option<String>,
    },

    /// Un paiement solde une facture au centime et produit un écart d'arrondi,
    /// mais aucun compte de différences d'arrondi utilisable n'est désigné dans
    /// les paramètres de facturation (Story 25-4-c3-b, #476) : réglage vide, ou
    /// compte devenu archivé, non imputable ou d'un autre type depuis (#486).
    ///
    /// ⛔ **Variante dédiée, et non `ConfigurationRequired`** : le mapping de
    /// celle-ci jette le champ et rend un code générique, alors que le refus doit
    /// dire QUOI configurer — *Administration → Facturation*.
    ///
    /// Story 25-4-c4-a (#494) : le **contexte** dit qui a besoin du compte — un
    /// paiement qui solde au centime, ou une pièce émise arrondie à 5 centimes —,
    /// pour que le message ne parle pas de paiement là où il n'y en a pas.
    #[error("Aucun compte de différences d'arrondi utilisable n'est désigné")]
    RoundingAccountNotConfigured { context: RoundingContext },

    /// Le compte de la **nature** d'un solde (Story 25-4-d2a, #384) n'est pas
    /// désigné dans les paramètres de facturation, ou ne l'est plus utilement
    /// (archivé, non imputable, retypé). `nature` est la graphie persistée
    /// (`discount`, `bank_fees`, `bad_debt`, `rounding`), pour que le message
    /// nomme le réglage à remplir.
    #[error("Aucun compte utilisable n'est désigné pour la nature de solde {nature}")]
    WriteOffAccountNotConfigured { nature: &'static str },

    /// Un paiement qui dépasse le reste dû porte des frais de rappel à écrire en
    /// produit (Story 67-1a, #401, D2), mais aucun compte de produit utilisable
    /// n'est désigné dans les réglages de rappel : réglage vide, ou compte
    /// devenu archivé, non imputable, retypé ou en devise. HTTP **400**
    /// `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED`. Seul le règlement **avec excédent**
    /// le rencontre ; un règlement ordinaire n'en a pas besoin.
    #[error("Aucun compte de produit des frais de rappel utilisable n'est désigné")]
    DunningFeeAccountNotConfigured,

    /// Le compte proposé comme compte de produit des frais de rappel (écriture
    /// des réglages de rappel) n'est pas utilisable : inconnu ou d'une autre
    /// société, archivé, non imputable, autre qu'un compte de produit, en
    /// devise, ou la créance désignée. HTTP **400** `DUNNING_FEE_ACCOUNT_INVALID`.
    #[error("Le compte {account_id} ne peut pas recevoir les frais de rappel")]
    DunningFeeAccountInvalid { account_id: i64 },

    /// Des frais de rappel ne s'enregistrent pas sans compte de produit des frais
    /// de rappel utilisable (Story 90-3, #1876) : création ou modification d'un
    /// niveau dont les frais dépassent 0.00 alors qu'aucun compte utilisable n'est
    /// désigné, ou effacement du compte désigné alors qu'un niveau porte des frais.
    /// HTTP **400** `DUNNING_FEE_ACCOUNT_REQUIRED`.
    #[error("Des frais de rappel exigent un compte de produit des frais de rappel utilisable")]
    DunningFeeAccountRequired,

    /// Les frais d'un rappel de la facture ont été encaissés (Story 67-1a, D12) :
    /// `Σ invoice_settlements.fee_amount > 0` sur les règlements non annulés. Le
    /// rappel ne s'annule pas ; pour revenir en arrière, on annule d'abord
    /// l'encaissement, puis le rappel. HTTP **409** `REMINDER_FEE_COLLECTED`.
    #[error("Les frais de rappel de la facture {invoice_id} sont encaissés")]
    ReminderFeeCollected { invoice_id: i64 },

    /// Le total TTC arrondi d'une facture est inférieur au montant minimum fixé
    /// dans les paramètres de facturation (Story 25-4-e, #495) : elle ne s'émet
    /// pas. Les deux montants voyagent avec l'erreur pour que le message les nomme.
    #[error("Total {total} inférieur au montant minimum {minimum}")]
    InvoiceBelowMinimum {
        total: rust_decimal::Decimal,
        minimum: rust_decimal::Decimal,
    },

    /// Story 115-3b (#1609) — les montants de l'original d'une facture émise
    /// ailleurs s'écartent trop de ses lignes : rien n'est écrit. Porte les quatre
    /// montants, et l'écart en cause (`refus`, toujours présent ici).
    #[error("montants de l'original hors des bornes : {0:?}")]
    InvoiceExternalMismatch(kesh_core::accounting::piece_externe::ComparaisonExterne),

    /// Story tva1-2a (#395) — un ou plusieurs taux de TVA ne sont pas valides à
    /// la date qui les juge : date du document (facture), de la facture créditée
    /// (avoir) ou jour de Zurich (article, taux non échu). Un taux échu,
    /// désactivé, futur (pour un document) ou inconnu de la société y tombe.
    ///
    /// `rates` : les taux refusés, dédupliqués, en ordre croissant. Mappé vers
    /// HTTP **400 `VAT_RATE_NOT_VALID_AT_DATE`**, `details { date, rates, basis }`
    /// (taux écrits par [`taux_affiche`]). Levé **avant toute écriture** : ni
    /// brouillon, ni numéro, ni écriture, ni version, ni audit.
    #[error("Taux de TVA non valables au {date} : {rates:?}")]
    VatRatesNotValidAtDate {
        date: chrono::NaiveDate,
        rates: Vec<rust_decimal::Decimal>,
        basis: VatRateBasis,
    },

    /// Une ligne de facture fournisseur dont `quantité × prix` n'est pas au
    /// centime (Story v017-3b, #687) : refusée à la saisie comme à la
    /// complétion d'une pièce importée, par la passe de forme
    /// [`crate::repositories::supplier_invoices::purchase_lines_form`].
    ///
    /// Défaut de saisie → HTTP **400** `SUPPLIER_INVOICE_LINE_NOT_IN_CENTIMES`.
    /// `line` est le rang **1-based** de la ligne ; `line_total` le produit
    /// **normalisé** (`4.9995`, jamais `4.999500`), que le message nomme.
    #[error("La ligne {line} donne un montant de {line_total}, qui n'est pas au centime")]
    SupplierLineNotInCentimes {
        line: usize,
        line_total: rust_decimal::Decimal,
    },

    /// Le produit `quantité × prix` d'une ligne de facture fournisseur dépasse ce
    /// que `Decimal` représente (Story 111-1, #825) : refusé par
    /// [`crate::repositories::supplier_invoices::purchase_lines_form`], jamais
    /// paniqué. **Défense en profondeur** : la route plafonne la ligne bien avant
    /// (`routes/limits.rs`), seul un appel direct y mène.
    ///
    /// Défaut de saisie → HTTP **400** `VALIDATION_ERROR`, « Ligne N : total de
    /// ligne trop élevé ». `line` est le rang **1-based**.
    #[error("La ligne {line} dépasse le total de ligne admis")]
    SupplierLineOutOfRange { line: usize },

    /// Le total (HT, TVA ou TTC) d'une facture fournisseur dépasse ce que
    /// `Decimal` représente (Story 111-1, #825) : refusé par addition contrôlée
    /// ([`kesh_core::accounting::purchase_invoice_totals`]), jamais paniqué.
    /// Propagé par le brouillon et par la génération de l'écriture d'achat.
    ///
    /// Défaut de saisie → HTTP **400** `VALIDATION_ERROR`, « Total de la facture
    /// trop élevé ».
    #[error("Le total de la facture dépasse la valeur admise")]
    SupplierInvoiceTotalOutOfRange,

    /// La date fournie ne tombe pas dans l'exercice courant de l'entité
    /// modifiée. Story 3.3 : empêche le déplacement d'une écriture vers
    /// un autre exercice via un simple changement de date.
    #[error("La date n'est pas dans l'exercice courant de cette écriture")]
    DateOutsideFiscalYear,

    /// Le compte porte des écritures et l'appelant veut changer son
    /// `account_type` **sans l'avoir confirmé** (Story 25-2-a, [#382], [#274]).
    ///
    /// ⚠️ **Ce n'est pas un refus définitif** — l'arbitrage retenu est
    /// l'*avertissement bloquant*, non le refus sec : un compte mal typé à la
    /// création le resterait sinon à vie, rien ne permettant de déplacer ses
    /// écritures ailleurs. L'appelant lève l'obstacle en confirmant.
    ///
    /// Les champs portent l'**ampleur** parce qu'un refus qui ne dit pas ce
    /// qu'il protège ne sert qu'à être contourné : le comptable doit lire
    /// combien d'écritures et quels exercices **clos** basculeraient d'un état à
    /// l'autre avant de décider. C'est là tout l'enjeu — retyper un compte
    /// mouvementé change le résultat d'un exercice clos sans qu'aucune écriture
    /// ne l'explique.
    #[error(
        "Le compte porte {entry_count} écriture(s) : changer son type reclasserait tout son historique"
    )]
    AccountHasEntries {
        /// Écritures **distinctes**, jamais des lignes.
        entry_count: i64,
        /// Noms des exercices **clos** touchés, triés ; vide si aucun.
        closed_fiscal_years: Vec<String>,
        from_type: &'static str,
        to_type: &'static str,
    },

    /// Le compte est désigné dans les paramètres de facturation : l'archiver sans
    /// confirmation est refusé, le refus nomme les réglages (Story 33-8, #486).
    #[error("Le compte est désigné dans les paramètres de facturation : {settings:?}")]
    AccountDesignatedInSettings {
        /// Les codes de `DESIGNATED_ACCOUNT_COLUMNS`.
        settings: Vec<&'static str>,
    },

    /// Retypage refusé d'un compte du plan **lié à un compte bancaire non
    /// archivé**, vers un type que ce lien n'admet plus — Story 34-11a2 (#972,
    /// C-e341-31) : hors passif pour une carte de crédit, hors actif ou passif
    /// pour un compte bancaire
    /// ([`BankAccountKind::admits_ledger_type`](crate::entities::BankAccountKind::admits_ledger_type)).
    ///
    /// Levé par `accounts::update` sous le `FOR UPDATE` de la ligne `accounts`,
    /// avant la garde des écritures : une confirmation de retypage n'y change
    /// rien. Nomme le premier compte bancaire lié qui refuse, par `id`. Mappé
    /// vers HTTP **409** `ACCOUNT_LINKED_TO_BANK_ACCOUNT` : la demande est
    /// valide, c'est l'état du compte qui s'y oppose.
    #[error("Le compte est lié au compte bancaire {bank_account_id} : ce type n'y est pas admis")]
    AccountLinkedToBankAccount {
        /// Le compte bancaire lié.
        bank_account_id: i64,
        /// Son nom d'affichage (`bank_account_display_name`).
        bank_account_name: String,
    },

    /// Règlement d'une facture **client** par virement sur un compte de type
    /// carte de crédit — Story 34-11a2 (#972, C-e341-41). Un client ne paie pas
    /// sur la carte du titulaire. Levé par
    /// `invoice_settlements_write::settle_invoice`, sur la ligne du compte lue
    /// sous verrou, avant toute écriture. Mappé vers HTTP **400**
    /// `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`.
    #[error(
        "Le compte {bank_account_id} est une carte de crédit : un règlement client n'y entre pas"
    )]
    SettlementAccountIsCreditCard {
        /// Le compte bancaire choisi.
        bank_account_id: i64,
    },

    /// Le compte bancaire choisi est le solde d'un **prestataire** (PayPal) —
    /// Story 38-11b (AC-3). Il ne reçoit ni règlement de facture client ni
    /// paiement de facture fournisseur (limite de la phase 1 : passer par un
    /// compte interne ou une écriture, puis rattacher la transaction). Levé par
    /// `invoice_settlements_write::settle_invoice` et
    /// `supplier_invoices::pay_in_tx_as` sur la ligne du compte lue sous verrou,
    /// par la création d'un lot pain.001 (`payment_batches::create_batch`,
    /// revue P1, M2) et par les routes des imports bancaires génériques (CAMT,
    /// CSV, saisie manuelle). Story 74-1 (#1468) : aussi par les routes de la
    /// réconciliation générique (`GET …/proposals`, `POST …/manual`, `POST
    /// …/split`, `POST …/transactions/{id}/link`, `GET …/group-candidates`), à
    /// leur pré-vol, et par
    /// `bank_accounts::recheck_not_provider_locked_in_tx`, leur rejugement sous
    /// verrou. Mappé vers HTTP **409** `BANK_ACCOUNT_IS_PROVIDER` (en
    /// `FailedProposal` du même code pour chaque proposition de `POST
    /// /reconciliation/accept`).
    #[error("Le compte bancaire {bank_account_id} est le solde d'un prestataire de paiement")]
    BankAccountIsProvider {
        /// Le compte bancaire en cause.
        bank_account_id: i64,
    },

    /// Story 74-2 (#1596) — la transaction bancaire est la réception d'un
    /// versement de prestataire (Stripe, PayPal, Wise) dont l'écriture est déjà
    /// passée et rapprochée du côté prestataire : la réconciliation générique
    /// refuse d'en passer une seconde (`409
    /// RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` ; le remède est le
    /// rattachement à cette écriture).
    #[error(
        "La transaction bancaire {bank_transaction_id} est déjà comptabilisée par l'écriture {journal_entry_id} d'un versement de prestataire"
    )]
    BankTransactionPostedByProvider {
        /// La transaction refusée.
        bank_transaction_id: i64,
        /// L'écriture du versement, la plus proche par date.
        journal_entry_id: i64,
    },

    /// #2370 — une écriture qui ressemble à la transaction bancaire existe, et
    /// la demande ne dit pas qu'elle a été vue : rien n'est écrit (`409
    /// RECONCILIATION_POSSIBLY_ALREADY_BOOKED`). Se confirme en renvoyant la
    /// demande avec cette liste.
    #[error("La transaction bancaire {bank_transaction_id} semble déjà comptabilisée")]
    BankTransactionPossiblyBooked {
        /// La transaction refusée.
        bank_transaction_id: i64,
        /// Toutes les écritures semblables du moment, celles déjà vues
        /// comprises, par identifiant décroissant (50 au plus).
        journal_entry_ids: Vec<i64>,
    },

    /// Un rôle de compte **singleton** est déjà porté par un autre compte actif
    /// de la même société (Story 14-3a).
    ///
    /// Variante dédiée — et non le générique [`DbError::UniqueConstraintViolation`]
    /// — pour que l'API puisse **nommer le compte en conflit** : le mapping
    /// générique du code MariaDB 1062 produit un message fixe et jette le détail.
    /// Les champs viennent d'un `SELECT` fait dans la même transaction, avant
    /// l'écriture ; la contrainte `uq_accounts_company_singleton_role` reste la
    /// source de vérité (elle rattrape les courses perdues en 1062).
    #[error("Le rôle {role} est déjà attribué au compte {account_number}")]
    AccountRoleAlreadyAssigned {
        /// Rôle en conflit, en PascalCase (ex. `"Receivable"`).
        role: String,
        /// ID du compte qui porte déjà le rôle.
        account_id: i64,
        /// Numéro du compte qui porte déjà le rôle.
        account_number: String,
        /// Libellé du compte qui porte déjà le rôle.
        account_name: String,
    },

    /// Réactivation refusée : le compte parent est archivé (Story 14-3a, #269).
    ///
    /// Variante dédiée — et non le générique [`DbError::IllegalStateTransition`]
    /// — parce que ce dernier est mappé sur un message fixe (« Transition d'état
    /// interdite ») qui ne dit **pas** à l'utilisateur ce qu'il doit faire. Le
    /// code review Pass 1 a montré que le message explicatif écrit côté
    /// repository n'atteignait jamais le client. Le numéro du parent permet à
    /// l'API de produire un message actionnable et traduit.
    #[error("Le compte parent {parent_number} est archivé")]
    AccountParentArchived {
        /// Numéro du compte parent archivé.
        parent_number: String,
    },

    /// Changement de parent refusé : le parent demandé est le compte lui-même
    /// ou l'un de ses sous-comptes, à quelque niveau que ce soit — le ranger
    /// dessous fermerait un cycle dans la hiérarchie (correctif
    /// `fix-api-parent-compte`). HTTP 409 `ACCOUNT_PARENT_CYCLE`.
    #[error("Le compte {parent_number} est ce compte ou l'un de ses sous-comptes")]
    AccountParentCycle {
        /// Numéro du parent demandé.
        parent_number: String,
    },

    /// Changement de parent refusé : le parent demandé porte au moins une ligne
    /// d'écriture — un compte de groupe n'est pas imputable (le parent le
    /// devient, ou l'est déjà), et ce solde ne se corrigerait plus par une
    /// saisie (correctif `fix-api-parent-compte`,
    /// revue P1-2 ; motif de [`DbError::AccountForeignParentHasEntries`],
    /// étendu à toute devise au `PUT`). HTTP 409 `ACCOUNT_PARENT_HAS_ENTRIES`.
    ///
    /// Depuis #1431, refusé aussi à la création d'un sous-compte (`POST
    /// /accounts` avec `parentId`) et à la réactivation d'un sous-compte
    /// archivé (`PUT /accounts/{id}/reactivate`), qui rendent le parent non
    /// imputable de la même façon.
    #[error("Le compte parent {parent_number} porte des écritures")]
    AccountParentHasEntries {
        /// Identifiant du parent demandé.
        parent_account_id: i64,
        /// Numéro du parent demandé.
        parent_number: String,
        /// Numéro du sous-compte archivé dont la réactivation est refusée
        /// (#1431) ; `None` pour une création ou un changement de parent. Ne
        /// sert qu'au message : les `details` ne changent pas.
        reactivated_number: Option<String>,
    },

    /// Le parent demandé est désigné dans les réglages de facturation ou comme
    /// compte de produit par défaut d'un article (#1431) : devenu parent, il
    /// passerait non imputable, et la validation d'une facture ou d'un
    /// règlement qui l'emploie serait refusée. Refusé à la création d'un
    /// sous-compte, au changement de parent (`PUT /accounts/{id}`, `POST
    /// /accounts/groups`) et à la réactivation d'un sous-compte archivé. HTTP
    /// 409 `ACCOUNT_PARENT_DESIGNATED`.
    #[error("Le compte {parent_number} est désigné par la facturation ({designation:?})")]
    AccountParentDesignated {
        /// Identifiant du parent demandé.
        parent_account_id: i64,
        /// Numéro du parent demandé.
        parent_number: String,
        /// La première désignation trouvée (réglages de facturation d'abord,
        /// dans l'ordre de `DESIGNATED_ACCOUNT_COLUMNS`, puis articles).
        designation: ParentDesignation,
        /// Numéro du sous-compte archivé dont la réactivation est refusée ;
        /// `None` pour une création ou un changement de parent. Ne sert qu'au
        /// message.
        reactivated_number: Option<String>,
    },

    /// Changement de parent refusé : le parent demandé est désigné par un
    /// compte bancaire — son compte du plan ou son compte de frais de
    /// prestataire. Il reçoit des écritures automatiques : devenu parent, il
    /// passerait non imputable (Epic 46, décision du mainteneur du
    /// 2026-11-26). HTTP 409 `ACCOUNT_PARENT_BANK_LINKED`.
    #[error("Le compte {parent_number} est désigné par le compte bancaire {bank_name}")]
    AccountParentBankLinked {
        /// Identifiant du parent demandé.
        parent_account_id: i64,
        /// Numéro du parent demandé.
        parent_number: String,
        /// Le premier compte bancaire (par identifiant) qui le désigne.
        bank_account_id: i64,
        /// Nom affiché de ce compte bancaire (nom, et description s'il en a une).
        bank_name: String,
        /// Numéro du sous-compte archivé dont la réactivation est refusée
        /// (`PUT /accounts/{id}/reactivate`, revue d'intégration de la PR de
        /// l'Epic 46, H1) ; `None` pour un changement de parent. Ne sert qu'au
        /// message : les `details` sont ceux du changement de parent.
        reactivated_number: Option<String>,
    },

    /// Une proposition de la route groupée du plan est refusée pour un motif
    /// que ni la création ni la modification d'un compte ne contrôlent (Story
    /// 46-5a, AC-3). HTTP 400 `ACCOUNT_GROUP_INVALID`, `details: { groupIndex,
    /// reason, accountId? }`.
    #[error("Proposition de groupe {group_index} refusée : {}", .reason.as_str())]
    AccountGroupInvalid {
        /// Rang de la proposition dans `groups` (à partir de 0).
        group_index: usize,
        /// Le motif.
        reason: AccountGroupReason,
        /// Le compte en cause, quand le motif en vise un.
        account_id: Option<i64>,
    },

    /// Changement de parent refusé : le parent demandé n'existe pas dans la
    /// société du compte (correctif `fix-api-parent-compte`). Relu sous verrou
    /// dans la transaction du `PUT` ; la route l'a déjà refusé avant, par le
    /// même contrôle que la création. HTTP 400 `VALIDATION_ERROR`, le message
    /// de la création (« parent account not found »).
    #[error("Compte parent introuvable")]
    AccountParentNotFound,

    /// Le rôle demandé est incompatible avec le type du compte (Story 14-3a).
    ///
    /// Contrainte volontairement **minimale** : seule la frontière bilan /
    /// résultat est vérifiée (cf. `AccountRole::accepts_account_type`). Mappée
    /// vers HTTP 400 côté API.
    #[error("Le rôle {role} est incompatible avec un compte de type {account_type}")]
    AccountRoleInvalidForType {
        /// Rôle demandé, en PascalCase (ex. `"Payable"`).
        role: String,
        /// Type du compte, en PascalCase (ex. `"Expense"`).
        account_type: String,
    },

    /// Un ou plusieurs comptes de produit de ligne de facture sont refusés
    /// (Story 16-1a, #152 — D3, D3-bis, D6, AC8-bis).
    ///
    /// Variante dédiée — et non le générique [`DbError::InactiveOrInvalidAccounts`]
    /// — parce que ce dernier est mappé sur « Un ou plusieurs comptes sont
    /// archivés ou invalides », qui **ne nomme aucune ligne**. Sur une facture
    /// pouvant porter 200 lignes, ce message n'est pas actionnable. Les sites
    /// en défaut sont donc transportés en structuré jusqu'à `kesh-api`, qui
    /// compose un message traduit les nommant tous.
    ///
    /// Mappé vers HTTP 400 `INVOICE_LINE_REVENUE_ACCOUNT_INVALID`.
    #[error("Comptes de produit de ligne invalides ({} site(s) en défaut)", .0.len())]
    InvalidRevenueAccounts(Vec<RejectedRevenueAccount>),

    /// Émission d'avoir bloquée : au moins un compte de produit du snapshot de
    /// la facture est archivé (Story 16-1a, décision D5-bis).
    ///
    /// La contre-passation doit viser **les mêmes comptes** que l'écriture
    /// d'origine — se replier sur le défaut société recréerait exactement le
    /// résidu que D5 combat. Poster sur un compte archivé est impossible (la
    /// garde `active` de `create_in_tx` est inconditionnelle). L'avoir échoue
    /// donc, en nommant la ligne et le compte à réactiver : un avoir bloqué
    /// est préférable à un avoir sur le mauvais compte.
    ///
    /// Seul `active` est concerné — ni `postable` ni `account_type` ne sont
    /// re-vérifiés côté avoir (D5-bis).
    ///
    /// Mappé vers HTTP 400 `CREDIT_NOTE_REVENUE_ACCOUNT_ARCHIVED`.
    #[error("Comptes de produit archivés sur l'avoir ({} ligne(s))", .0.len())]
    CreditNoteRevenueAccountsArchived(Vec<RejectedRevenueAccount>),

    /// La facture ne peut pas être **dévalidée** (Story 25-2-b-1, #440).
    ///
    /// Conflit d'état → HTTP **409**, avec le code canonique de
    /// l'[`UnvalidationBlocker`] et, quand le motif désigne une pièce, son
    /// identifiant et son étiquette lisible.
    #[error("Facture non dévalidable ({})", .blocker.code())]
    InvoiceNotUnvalidatable {
        blocker: UnvalidationBlocker,
        /// Identifiant de la pièce qui bloque, quand le motif en désigne une
        /// (l'avoir, le règlement…).
        document_id: Option<i64>,
        /// **Étiquette lisible** de ce qui bloque — le numéro de l'avoir, la
        /// date du règlement. ⚠️ Un identifiant de base ne se comprend pas.
        document_label: Option<String>,
    },

    /// La **TVA de la facture ne se retrouve pas** sur son écriture de vente
    /// (Story 85-1, #525, #1198) : ni la forme codée (lignes de rôle lu dont la
    /// somme égale la TVA attendue) ni la forme positionnelle recoupée (nombre
    /// de lignes, montants, sens) ne correspondent — écriture retouchée à la
    /// main (import, données anciennes), ligne de TVA sur le compte débiteurs, ou
    /// vente codée sur plusieurs comptes au solde. L'avoir et le solde en
    /// contre-passent la TVA : sans ses lignes, ils ne peuvent pas l'écrire.
    ///
    /// Conflit avec l'état des livres → HTTP **409 `SALE_VAT_NOT_FOUND`**, détail
    /// `{ saleEntryId, expected: [{rate, amount}] }`. Rien n'est écrit ; le remède
    /// est une écriture manuelle.
    #[error("TVA de la vente introuvable sur l'écriture {sale_entry_id}")]
    SaleVatNotFound {
        /// L'écriture de vente lue.
        sale_entry_id: i64,
        /// La TVA attendue : `(taux en pourcent, montant)`, par taux croissant.
        expected: Vec<(rust_decimal::Decimal, rust_decimal::Decimal)>,
    },

    /// Story 87-1a (AC-4, AC-12, registre C-0-3) — une pièce d'une année en
    /// **contre-prestations reçues** écrit sa TVA sur le compte différé du rôle
    /// `role` (`VatPayableDeferred`, `VatRecoverableDeferred`), et **aucun** compte
    /// actif, imputable, en CHF de la société ne le porte. Rien n'est écrit (la
    /// transaction est annulée, aucun numéro consommé). HTTP **400
    /// `VAT_DEFERRED_ACCOUNT_MISSING`**, `details: { accountRole }`.
    #[error("Aucun compte ne porte le rôle {role:?}")]
    VatDeferredAccountMissing {
        /// Le rôle de compte différé demandé.
        role: kesh_core::chart_of_accounts::AccountRole,
    },

    /// Story 87-1a (AC-4, AC-12, registre C-0-3) — **plusieurs** comptes actifs,
    /// imputables, en CHF de la société portent le rôle différé `role` : Kesh ne
    /// choisit pas entre eux. Rien n'est écrit. HTTP **400
    /// `VAT_DEFERRED_ACCOUNT_AMBIGUOUS`**, `details: { accountRole, accountIds }`.
    #[error("Plusieurs comptes portent le rôle {role:?}")]
    VatDeferredAccountAmbiguous {
        /// Le rôle de compte différé demandé.
        role: kesh_core::chart_of_accounts::AccountRole,
        /// Les comptes qui le portent, triés croissants.
        account_ids: Vec<i64>,
    },

    /// Un geste refusé parce qu'une écriture de transition convenu ↔ reçu (art. 106
    /// OTVA) de la pièce est vivante, ou qu'une transition retouchée y contribue
    /// encore au reste différé : il laisserait la TVA corrigée deux fois, ou jamais.
    /// Rien n'est écrit. À toute date : la dévalidation, l'annulation d'une facture
    /// fournisseur ouverte, son repassage en brouillon (Story 87-3a, AC-11), et
    /// l'avoir que Kesh écrirait sans code TVA (Story 87-7b2, AC-5). Daté d'avant la
    /// dernière transition vivante : un règlement ou un solde (Story 87-7c), un avoir
    /// (87-7b2, AC-4).
    ///
    /// HTTP **409 `VAT_TRANSITION_POSTED_FOR_PIECE`**, `details { pieceKind,
    /// pieceId, journalEntryIds }` ; un message par geste. Un refus de date y ajoute
    /// `pieceLabel` et `notBefore` (`GesteSurPiece::avant`).
    #[error("Geste refusé : une écriture de transition TVA porte sur la pièce")]
    VatTransitionPostedForPiece {
        /// Le geste refusé (choisit le message).
        geste: crate::repositories::vat_mode_transitions::GesteSurPiece,
        /// La pièce.
        piece: crate::repositories::vat_transfert::PieceRef,
        /// Les écritures de transition vivantes de la pièce.
        journal_entry_ids: Vec<i64>,
    },

    /// Story 87-7a (AC-6) — la contre-passation d'une écriture de transition dont
    /// la facture a, **depuis**, un geste encore en vigueur (règlement, solde,
    /// paiement, avoir, autre transition) : contre-passée seule, elle ferait
    /// compter la TVA deux fois, ou jamais. Levé par
    /// `acknowledgeSettledTransition: true`. Rien n'est écrit.
    ///
    /// HTTP **409 `VAT_TRANSITION_ENTRY_SETTLED`**, `details` :
    /// `GestesDepuisTransition::details`.
    #[error("Contre-passation à confirmer : la pièce de la transition a bougé depuis")]
    VatTransitionEntrySettled(
        Box<crate::repositories::vat_mode_transitions::GestesDepuisTransition>,
    ),

    /// Story 87-8 — la facture porte de la TVA hors de toute inscription, ou l'année
    /// de sa date n'est pas réglée : l'appelant a demandé (`acknowledgeVatStatus:
    /// false`) à confirmer avant de valider. Rien n'est écrit.
    ///
    /// HTTP **409 `VAT_STATUS_TO_CONFIRM`**, `details { reason, year, vatAmount }`.
    #[error("Statut TVA à confirmer avant de valider la facture ({})", .0.reason.as_str())]
    VatStatusToConfirm(crate::repositories::sale_documents_vat::AvisStatutTva),

    /// Story 87-7a (AC-2) — une écriture de transition se contre-passe à sa
    /// propre date, jamais au début de l'exercice suivant.
    ///
    /// HTTP **409 `VAT_TRANSITION_ENTRY`**.
    #[error("Une écriture de transition TVA se contre-passe à sa propre date")]
    VatTransitionEntryOwnDate,

    /// Story 87-7b1 (AC-9) — la confirmation d'une transition retirerait une part
    /// d'un compte qui n'a plus le rôle de TVA. Rien n'est écrit.
    ///
    /// HTTP **400 `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`**, `details { line,
    /// accountNumber, pieceLabel }`.
    #[error("Transition refusée : le compte {account_number} n'a plus le rôle de TVA")]
    VatTransitionAccountWithoutRole {
        /// La ligne refusée de l'écriture (1 = la première).
        line: usize,
        /// Le compte sans rôle.
        account_number: String,
        /// La pièce.
        piece_label: String,
    },

    /// Story 87-7a (AC-1) — [`Self::VatPeriodFiled`] au contre-passer d'une
    /// écriture de transition : même code et mêmes `details`, texte propre (dater
    /// la correction ailleurs n'est pas possible ici).
    #[error("VAT_PERIOD_FILED ({vat_return_id}, {period_start}, {period_end}, {attempted})")]
    VatTransitionPeriodFiled {
        vat_return_id: i64,
        period_start: chrono::NaiveDate,
        period_end: chrono::NaiveDate,
        attempted: chrono::NaiveDate,
    },

    /// Story 87-2a (AC-4, AC-6, AC-12, C-2a-9) — le **différé de TVA** d'une pièce
    /// écrite en contre-prestations reçues ne permet pas d'écrire un transfert
    /// juste au règlement : reste de sens contraire, impôt sans base ou base sans
    /// impôt au dernier règlement, deux comptes différés d'un même côté pour un
    /// code, ou reste du côté contraire à la pièce (`reason`, valeurs de
    /// `kesh_core::accounting::vat_transfert::MotifIncoherence::as_str`). Ces
    /// états naissent d'un recodage manuel des lignes différées ou de données
    /// anciennes ; Kesh refuse au lieu d'écrire faux. Rien n'est écrit.
    ///
    /// HTTP **409 `VAT_DEFERRED_BALANCE_INCONSISTENT`**, `details { invoiceId |
    /// supplierInvoiceId, vatCodeId, vatCode, taxRemaining, baseRemaining, reason }`.
    #[error("Différé de TVA incohérent (code {vat_code_id}, {reason})")]
    VatDeferredBalanceInconsistent {
        /// La pièce réglée.
        piece: crate::repositories::vat_transfert::PieceRef,
        /// Le code TVA en cause.
        vat_code_id: i64,
        /// Le code lisible (`vat_codes.code`), lu par le dépôt avec les lignes.
        vat_code: String,
        /// L'impôt restant, positif dans le sens du côté.
        tax_remaining: rust_decimal::Decimal,
        /// La base restante, positive dans le sens du côté.
        base_remaining: rust_decimal::Decimal,
        /// Le motif (`details.reason`).
        reason: &'static str,
    },

    /// Un avoir ne peut pas viser cette facture : elle porte un **règlement**,
    /// même partiel (Story 25-4-a, #456).
    ///
    /// ⛔ **Les deux conditions, jamais l'une seule** : une ligne
    /// `invoice_settlements` **ou** `paid_at` posé — comme
    /// [`UnvalidationBlocker::Settled`]. Depuis la 24-2, `paid_at` n'est posé
    /// qu'au solde : la garde qui ne lisait que lui laissait passer une facture
    /// réglée en partie, et l'avoir, qui contre-passe tout le TTC, rendait la
    /// créance **créditrice** du montant encaissé.
    ///
    /// Conflit d'état → HTTP **409** `CREDIT_NOTE_INVOICE_SETTLED`. Remplace le
    /// générique `IllegalStateTransition` de l'ancienne garde AC2bis, qui ne
    /// disait ni ce qui bloquait ni quoi faire.
    #[error("Avoir refusé : la facture porte un règlement")]
    CreditNoteBlockedBySettlement {
        invoice_id: i64,
        /// Le premier règlement trouvé ; `None` quand seul `paid_at` est posé
        /// (facture soldée avant la 24-2, sans ligne de règlement).
        settlement_id: Option<i64>,
        /// Le **numéro** de la facture, que l'utilisateur connaît.
        invoice_number: Option<String>,
    },

    /// Le règlement ne peut pas être annulé (Story 25-3-a-1, #414).
    ///
    /// Conflit d'état → HTTP **409**, avec le code canonique du
    /// [`SettlementCancelBlocker`]. ⚠️ Seuls les rangs que le **geste** refuse
    /// lui-même passent par ici (facture créditée, solde existant, facture non
    /// payée, exercice clos, lettrage figé par la période) ; les autres
    /// sont refusés par la contre-passation, avec son erreur propre.
    #[error("Règlement non annulable ({})", .blocker.code())]
    SettlementNotCancellable { blocker: SettlementCancelBlocker },

    /// Le rapprochement bancaire ne peut pas être annulé (Story 25-3-b, #418).
    ///
    /// Conflit d'état → HTTP **409**, avec le code canonique du
    /// [`SettlementCancelBlocker`]. ⛔ **Distincte de `SettlementNotCancellable`**,
    /// dont le texte dit « ce règlement » : une écriture d'éclatement, de règle
    /// ou de rapprochement manuel n'est pas un règlement. Seuls les rangs que
    /// le dé-rapprochement refuse **lui-même** passent par ici (rang 0 :
    /// transaction non rapprochée ; rang 2 : exercice clos ; rang 2 bis :
    /// lettrage figé par la période) ; le rang 1 est
    /// refusé par le geste d'annulation du règlement client, les rangs 3 à 5
    /// par la contre-passation.
    #[error("Rapprochement non annulable ({})", .blocker.code())]
    ReconciliationNotCancellable { blocker: SettlementCancelBlocker },

    /// Story 34-11b (#972, revue P1 E1-1, E1-2) — l'annulation a été confirmée
    /// sur une décision (retrait du seul lien, ou contre-passation) qui ne vaut
    /// plus au geste : l'autre côté du virement a été rattaché ou annulé
    /// entre-temps. Conflit d'état → HTTP **409**, rien n'est écrit ; l'écran
    /// relit la vue et remontre la confirmation juste. `unlink_only` : la
    /// décision **au geste**.
    #[error("Le rapprochement a changé depuis sa lecture (retrait seul : {unlink_only})")]
    ReconciliationCancelChanged { unlink_only: bool },

    /// La facture fournisseur ne peut pas être annulée (Story 25-3-c, #454).
    ///
    /// Conflit d'état → HTTP **409**, avec le code canonique du
    /// [`SettlementCancelBlocker`]. ⛔ **Distincte de `SettlementNotCancellable`**
    /// pour la même raison que `ReconciliationNotCancellable` : ses textes
    /// disent « cette facture », non « ce règlement ». Seuls les rangs que le
    /// geste refuse lui-même passent par ici (facture déjà annulée, exercice de
    /// l'achat clos, lettrage figé par la période, lot en cours) ; les autres
    /// sont refusés par la
    /// contre-passation, avec son erreur propre.
    #[error("Facture fournisseur non annulable ({})", .blocker.code())]
    SupplierInvoiceNotCancellable { blocker: SettlementCancelBlocker },

    /// Un brouillon **numéroté** changerait d'exercice (Story 25-2-b-1, #440).
    ///
    /// Le numéro vient du compteur de l'exercice qui couvre la date : le
    /// déplacer lui ferait porter le numéro d'une autre séquence. Conflit
    /// d'état → **409**.
    #[error("Un brouillon numéroté ne peut pas changer d'exercice")]
    InvoiceNumberFiscalYearMismatch,

    /// `delete` a reçu une facture **validée** (Story 25-2-b-2, #440).
    ///
    /// ⛔ **Un code propre, et non le générique `ILLEGAL_STATE_TRANSITION`** : le
    /// message doit **orienter vers la dévalidation**, sans quoi l'utilisateur
    /// lit « transition interdite » sur le seul chemin qui lui reste.
    #[error("Facture validée : dévalider d'abord")]
    InvoiceMustBeUnvalidatedFirst,

    /// `delete_draft` a reçu une facture fournisseur **validée** (Story
    /// v017-4a, #849, AC-9) — jumeau de [`DbError::InvoiceMustBeUnvalidatedFirst`] :
    /// le message oriente vers la dévalidation. → **409**.
    #[error("Facture fournisseur validée : dévalider d'abord")]
    SupplierInvoiceMustBeUnvalidatedFirst,

    /// Un brouillon de facture fournisseur garde l'**historique d'un lot de
    /// paiement** (Story v017-4a, AC-9, limite L8) : validé, placé dans un lot
    /// (annulé, ou confirmé puis règlement annulé), puis dévalidé. L'historique
    /// du lot se garde (`payment_batch_items` en `RESTRICT`) : le
    /// brouillon ne se supprime pas. → **409**, `details.paymentBatchId`.
    #[error("Brouillon présent dans le lot de paiement {payment_batch_id}")]
    SupplierInvoiceHasPaymentBatchHistory { payment_batch_id: i64 },

    /// Le repassage en brouillon (« dévalidation », route `unvalidate`) d'une
    /// facture fournisseur est refusé (Story v017-4a, AC-11 ; Story
    /// v0172-annulees, #868, AC-8) par un empêchement propre à la pièce. →
    /// **409**, avec le code du [`SupplierUnvalidationBlocker`] ; `document_id`
    /// désigne le lot, la transaction bancaire ou l'écriture de paiement,
    /// `document_label` le numéro de la facture, `hint` ce que le message nomme
    /// (lot, date de la transaction, écriture de paiement).
    #[error("Facture fournisseur non repassable en brouillon ({})", .blocker.code())]
    SupplierInvoiceNotUnvalidatable {
        blocker: SupplierUnvalidationBlocker,
        document_id: Option<i64>,
        document_label: Option<String>,
        hint: SupplierUnvalidationHint,
    },

    /// **Règle 1 du refus de doublon** (Story 48-12a, #975, D1) : une facture
    /// non annulée du même fournisseur porte le même numéro de facture du
    /// fournisseur (blancs retirés, casse ignorée) dans la même **année
    /// civile** de la date de facture. → **409** `SUPPLIER_INVOICE_DUPLICATE`,
    /// `details : { supplierInvoiceId, internalNumber, status, confirmable }` ;
    /// `confirmable` vaut `false` pour [`DuplicateGesture::Entry`] (aucune
    /// sortie), `true` pour [`DuplicateGesture::Unvalidation`] (D6bis) — la
    /// table est celle de
    /// [`lifted_by_confirmation`](crate::repositories::supplier_invoices::DuplicateRule::lifted_by_confirmation).
    #[error("Facture fournisseur en double : même numéro dans la même année ({})", .existing.id)]
    SupplierInvoiceDuplicate {
        existing: ExistingSupplierInvoice,
        gesture: DuplicateGesture,
    },

    /// **Règle 2 du refus de doublon** (Story 48-12a, #975, D1) : une facture
    /// non annulée du même fournisseur porte la même date et le même total TTC,
    /// et l'une au moins des deux n'a pas de numéro du fournisseur (règle 3).
    /// → **409** `SUPPLIER_INVOICE_PROBABLE_DUPLICATE`, toujours
    /// `confirmable: true` (table :
    /// [`lifted_by_confirmation`](crate::repositories::supplier_invoices::DuplicateRule::lifted_by_confirmation))
    /// — `confirmNotDuplicate: true` le lève, inscrit au journal d'audit
    /// (`supplier_invoice.duplicate_confirmed`).
    #[error("Facture fournisseur probablement en double : même date et même montant ({})", .existing.id)]
    SupplierInvoiceProbableDuplicate {
        existing: ExistingSupplierInvoice,
        gesture: DuplicateGesture,
    },

    /// **Refus de doublon à la saisie** (Story 53-1a, #1355, D1) : une écriture
    /// de la même société porte la même date, le même journal, le même libellé
    /// et le même ensemble de lignes. → **409**
    /// `JOURNAL_ENTRY_PROBABLE_DUPLICATE`, `details : { journalEntryId,
    /// entryNumber, entryDate, confirmable: true }` — toujours levable :
    /// `confirmNotDuplicate: true` (inscrit au journal d'audit,
    /// `journal_entry.duplicate_confirmed`).
    #[error("Écriture probablement en double : identique à l'écriture {}", .existing.id)]
    JournalEntryProbableDuplicate { existing: ExistingJournalEntry },

    /// L'écriture ne peut pas être contre-passée (Story 24-4a, #380).
    ///
    /// C'est un **conflit d'état**, pas une donnée invalide → HTTP **409**, avec
    /// le code canonique du [`ReversalBlocker`] et l'identifiant de la pièce
    /// propriétaire quand il y en a une. Le message doit nommer la pièce ET le
    /// chemin de correction : un utilisateur qui lit « corrigez la facture
    /// F-2026-014 par un avoir » sait quoi faire, un « interdit » sec non.
    #[error("Écriture non contre-passable ({})", .blocker.code())]
    EntryNotReversable {
        blocker: ReversalBlocker,
        /// Identifiant de la pièce propriétaire, quand le motif en désigne une.
        document_id: Option<i64>,
        /// **Étiquette lisible** de ce qui bloque : le numéro de la pièce
        /// (`F-2026-014`, `AV-2026-3`…), ou le **numéro du compte** archivé.
        ///
        /// ⚠️ Un identifiant de base de données ne se comprend pas ; c'est ce que
        /// l'utilisateur voit sur son document, ou dans son plan comptable.
        document_label: Option<String>,
    },

    /// Un ou plusieurs comptes de l'écriture d'origine ont été **archivés**
    /// depuis (Story 24-4a, #380).
    ///
    /// ⛔ `enforce_postable = false` NE SUFFIT PAS : la garde `active` de la
    /// validation des comptes (décidée en Rust depuis la Story 15-5a) est
    /// **inconditionnelle**, seule `postable` est gouvernée par le drapeau.
    ///
    /// Mappé vers HTTP **400** `ACCOUNT_ARCHIVED` — même statut que le gabarit
    /// [`DbError::CreditNoteRevenueAccountsArchived`] dont il reprend la forme.
    #[error("Comptes archivés sur l'écriture à contre-passer ({})", .0.len())]
    ReversalAccountsArchived(Vec<ArchivedAccount>),

    /// Un compte que l'**avoir** écrit hors des comptes de produit — la
    /// **créance** et le compte d'**arrondi** que la vente a mouvementés, ou le
    /// compte de **TVA de la vente**, lu sur son écriture et non dans les
    /// réglages (Story 85-1) — a été **archivé** (Story 15-6a, #473,
    /// #523 ; choix C-15-6-25, C-15-6-29).
    ///
    /// Lu **sous verrou partagé**, avant l'exercice (`create_credit_note`) : un
    /// archivage concurrent attend la fin de l'avoir, et l'état actif est frais.
    /// Jumelle de [`DbError::ReversalAccountsArchived`] — l'avoir **est** une
    /// contre-passation — dont elle reprend la forme et le code
    /// (`ACCOUNT_ARCHIVED`, HTTP **400**, `details.rejected[]`, ordre des
    /// identifiants) ; seul le message diffère (« Impossible d'émettre
    /// l'avoir »), pour parler le vocabulaire du geste. Un compte de **produit**
    /// archivé reste nommé par ligne par
    /// [`DbError::CreditNoteRevenueAccountsArchived`].
    #[error("Comptes archivés sur l'avoir à émettre ({})", .0.len())]
    CreditNoteAccountsArchived(Vec<ArchivedAccount>),

    /// Un règlement viserait **le compte même qu'il doit solder** (Story 15-6b,
    /// #474) : la contrepartie — ou un compte d'écart du même geste — est le
    /// compte débiteurs de la facture client, ou le compte créanciers de la
    /// facture fournisseur.
    ///
    /// ⛔ **Le motif** : l'écriture serait `D X / C X`. Elle s'équilibre (rien
    /// n'interdit un même compte au débit et au crédit), le règlement
    /// s'enregistre, le reste dû baisse, la facture peut passer « payée » — et le
    /// grand livre **ne bouge pas**. Le refus vient avant toute écriture.
    ///
    /// `role` dit **d'où vient** le compte en cause, donc le remède
    /// ([`SettlementAccountRole`]). ⚠️ **Le rôle suit la colonne de réglage lue,
    /// pas la route** : le compte d'arrondi du règlement, celui du rapprochement,
    /// le reste d'arrondi d'un solde et le compte de la nature `rounding` lisent
    /// tous `default_rounding_account_id` — ils sortent tous sous
    /// `role: Rounding`. `claim: Payable` ne se combine qu'avec `Counterparty` :
    /// le règlement fournisseur n'écrit aucun compte d'écart, et le constructeur
    /// unique (`invoice_settlements::claim_account_refusal`) rend la combinaison
    /// irreprésentable.
    ///
    /// `batch` ne vaut `Some` qu'à la **confirmation d'un lot** de paiement
    /// (`payment_batches::confirm_batch`), qui intercepte le refus de
    /// `pay_in_tx` pour dire lequel de ses règlements est en cause.
    ///
    /// Mappé vers HTTP **400** `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` — un
    /// seul code pour les quatre rôles, le défaut étant le même ; `details.role`
    /// et le message distinguent le remède.
    #[error("La contrepartie du règlement est le compte qu'il solde (compte {account_id})")]
    SettlementCounterpartyIsClaimAccount {
        /// Le compte en cause — qui **est** le compte soldé.
        account_id: i64,
        /// Son numéro, lu à l'échec ; `None` s'il n'a pas pu être résolu.
        account_number: Option<String>,
        /// Le côté soldé : créance client ou dette fournisseur.
        claim: ClaimSide,
        /// D'où vient le compte en cause, donc quel est le remède.
        role: SettlementAccountRole,
        /// Le lot et la facture, à la seule confirmation d'un lot.
        batch: Option<SettlementBatchContext>,
    },

    /// Un compte bancaire serait lié au **compte débiteurs** ou au **compte
    /// créanciers** désigné dans les réglages de facturation (Story 15-6c,
    /// #474 ; choix C-15-6-5, C-15-6-13).
    ///
    /// ⛔ **Le motif** : chaque encaissement par ce compte bancaire écrirait
    /// `D 1100 / C 1100` — une écriture nulle, que la garde à l'usage de la
    /// 15-6b ([`DbError::SettlementCounterpartyIsClaimAccount`]) refuse à chaque
    /// règlement. Ce refus l'arrête **à la configuration**, une fois.
    ///
    /// Levé par la création, le remplacement et le lien d'un compte bancaire,
    /// **seulement si le compte lié change** (exemption « inchangé », patron
    /// C10 de la 15-5b). Mappé vers HTTP **400**
    /// `BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT` — routes ouvertes aux clés d'API.
    #[error(
        "Le compte {account_id} est le compte de créance désigné : un compte bancaire ne peut pas y être lié"
    )]
    BankAccountLedgerIsClaimAccount {
        /// Le compte du grand livre visé par le lien.
        account_id: i64,
        /// Son numéro, lu au refus ; `None` s'il n'a pas pu être résolu.
        account_number: Option<String>,
        /// Le réglage qu'il occupe : compte débiteurs ou compte créanciers.
        claim: ClaimSide,
    },

    /// Le compte qu'on désigne comme **compte débiteurs** ou **compte
    /// créanciers** est lié à un compte bancaire **non archivé** (Story 15-6c,
    /// #474) — le symétrique de [`DbError::BankAccountLedgerIsClaimAccount`].
    ///
    /// Levé par `company_invoice_settings::update`, sous verrou, **seulement si
    /// la valeur change**. Nomme le **premier** compte bancaire lié par `id`.
    /// Mappé vers HTTP **400** `CLAIM_ACCOUNT_LINKED_TO_BANK_ACCOUNT` — émis par
    /// une route d'administration fermée aux clés d'API : il ne sert que l'écran.
    #[error(
        "Le compte {account_id} est lié au compte bancaire {bank_account_id} : il ne peut pas être désigné comme compte de créance"
    )]
    ClaimAccountLinkedToBankAccount {
        /// Le compte qu'on voudrait désigner.
        account_id: i64,
        /// Son numéro, lu au refus ; `None` s'il n'a pas pu être résolu.
        account_number: Option<String>,
        /// Le réglage visé : compte débiteurs ou compte créanciers.
        claim: ClaimSide,
        /// Le premier compte bancaire non archivé lié à ce compte, par `id`.
        bank_account_id: i64,
        /// Son **nom d'affichage** (`bank_account_display_name` : « UBS — Personnel »,
        /// ou la banque seule sans description), tel que le rend
        /// `bank_accounts::first_active_bank_account_linked_to` — Story 26-2b (#622).
        bank_label: String,
    },

    /// L'écriture a été contre-passée : on ne la modifie ni ne la supprime
    /// plus (Story 24-4a ; la modification, Story 15-8a).
    ///
    /// Supprimer une écriture qu'on a corrigée **effacerait la correction** —
    /// exactement ce que l'art. 958f CO interdit. Le refus est donc voulu ; il
    /// est rendu explicite plutôt que laissé remonter comme une violation de
    /// clé étrangère au message opaque. Mappé vers HTTP **409**
    /// `ENTRY_IS_REVERSED`.
    #[error("Écriture contre-passée : modification et suppression refusées")]
    EntryIsReversed,

    /// L'écriture ne se **modifie** ni ne se **supprime** : une pièce la
    /// possède, c'est une contre-passation, ou c'est le paiement détaché d'une
    /// facture fournisseur annulée (Story 15-8a, #532, D2 ; la suppression,
    /// Story 15-8b, passe par la même garde).
    ///
    /// ⛔ Jamais construite avec `Owned { blocker: AlreadyReversed }` : une
    /// écriture contre-passée rend [`DbError::EntryIsReversed`], le code de la
    /// 24-4a. Mappé vers HTTP **409**, sous le code de la garde
    /// ([`ModificationGuard::code`]) ; `error_code()` n'en rend que le repli.
    #[error("Écriture non modifiable ({})", .0.code())]
    EntryNotModifiable(ModificationGuard),

    /// La date de l'écriture tombe dans une période verrouillée
    /// (Story 24-4c, #380).
    ///
    /// ⛔ Le seuil est **inclusif** : une borne au 31.03 refuse le 31.03.
    ///
    /// ⚠️ C'est un **400**, pas un 409 : ce qui est invalide, c'est la **date
    /// proposée** — ou la date de l'écriture qu'on voudrait supprimer —, pas
    /// l'état d'une ressource. Les refus d'état (pièce, contre-passation :
    /// [`DbError::EntryNotModifiable`], [`DbError::EntryIsReversed`]) sont des
    /// 409, et parlent AVANT ce verrou au `PUT` comme au `DELETE`.
    ///
    /// Les deux dates voyagent avec l'erreur pour que le message les NOMME :
    /// un refus qui ne dit pas jusqu'où les livres sont fermés n'est pas
    /// utilisable.
    #[error(
        "Les écritures sont verrouillées jusqu'au {locked_through} ; celle-ci est datée du {attempted}"
    )]
    PeriodLocked {
        locked_through: chrono::NaiveDate,
        attempted: chrono::NaiveDate,
    },

    /// Une écriture touche un compte **gelé** à sa date (Story 88-1b, AC-2) :
    /// une de ses lignes porte un compte dont la borne de gel (`level`, borne
    /// `frozen_through` incluse) couvre la date de l'état gelé, `attempted` —
    /// la date de l'écriture à la création et à la suppression ; au `PUT`,
    /// l'ancienne date si c'est l'état « avant » qui refuse, la nouvelle sinon.
    ///
    /// ⚠️ C'est un **409** (l'état du compte refuse le geste), non le `400` de
    /// [`DbError::PeriodLocked`]. Code `ACCOUNT_FROZEN` ; le texte vient de
    /// `kesh-api` (aucun texte ici, code et détails seulement).
    ///
    /// ⛔ **Un seul constructeur** : `accounts::freeze_refusal`, qu'appellent
    /// les cinq écrivains gardés (création, modification, suppression,
    /// lettrage, réaffectation).
    #[error("ACCOUNT_FROZEN ({account_number}, {level:?}, {frozen_through}, {attempted})")]
    AccountFrozen {
        account_id: i64,
        account_number: String,
        level: kesh_core::accounting::freezes::FreezeLevel,
        frozen_through: chrono::NaiveDate,
        attempted: chrono::NaiveDate,
    },

    // --- Les décomptes de TVA déposés (Story 84-2, AC-7, AC-9) ---
    /// L'écriture est **comptée** par un décompte de TVA déposé : ni ses
    /// montants ni ses codes TVA ne changent, elle ne se supprime pas
    /// (`Gel::VatReturnFrozen`). → `409 VAT_RETURN_FROZEN`, `details {
    /// vatReturnId, periodStart, periodEnd }`. Pour tout acteur : seule la
    /// réouverture du décompte la lève.
    ///
    /// ⛔ **Un seul constructeur** : `journal_entries::refusal_of`.
    #[error("VAT_RETURN_FROZEN ({vat_return_id}, {period_start}, {period_end})")]
    VatReturnFrozen {
        vat_return_id: i64,
        period_start: chrono::NaiveDate,
        period_end: chrono::NaiveDate,
    },

    /// Une ligne **codée** datée de la période d'un décompte de TVA déposé et
    /// non rouvert serait créée, modifiée, supprimée ou recodée
    /// (`Gel::VatPeriodFiled`) ; `attempted` = la date de l'état qui refuse.
    /// → `409 VAT_PERIOD_FILED`, `details { vatReturnId, periodStart,
    /// periodEnd, attempted }`.
    ///
    /// ⛔ **Un seul constructeur** : `journal_entries::refusal_of`.
    #[error("VAT_PERIOD_FILED ({vat_return_id}, {period_start}, {period_end}, {attempted})")]
    VatPeriodFiled {
        vat_return_id: i64,
        period_start: chrono::NaiveDate,
        period_end: chrono::NaiveDate,
        attempted: chrono::NaiveDate,
    },

    /// Le changement d'un taux TVA modifierait le taux résolu à la date d'une
    /// ligne comptée par un décompte déposé (Story 84-2, AC-9) : la première
    /// ligne comptée en cause (plus petite date, puis plus petit décompte).
    /// `vat_rate_id` vaut `None` à la création. → `409 VAT_RATE_FROZEN`,
    /// `details { vatRateId, vatReturnId, periodStart, periodEnd, entryDate }`.
    #[error("VAT_RATE_FROZEN ({vat_rate_id:?}, {vat_return_id}, {entry_date})")]
    VatRateFrozen {
        vat_rate_id: Option<i64>,
        vat_return_id: i64,
        period_start: chrono::NaiveDate,
        period_end: chrono::NaiveDate,
        entry_date: chrono::NaiveDate,
    },

    // --- Changer le compte analytique après coup (Story 36-16a, #1167) ---
    //
    // Le geste change des écritures d'un exercice clos ou d'une période
    // verrouillée : il défait la même garantie que la réouverture d'un exercice
    // et la levée du verrou (Administrateur seulement). D'où deux refus, rendus
    // avant toute écriture, et qui nomment ce qui serait touché.
    /// Des écritures exposées changeraient, et l'Administrateur en session n'a
    /// pas accusé l'avertissement (`acknowledgeClosedPeriods`). → `409
    /// PROJECT_REASSIGNMENT_CLOSED_PERIOD` ; l'écran avertit et renvoie avec
    /// l'accusé.
    #[error(
        "Changer le compte analytique toucherait {} écriture(s) d'une période close",
        .0.entry_count
    )]
    ProjectReassignmentClosedPeriod(ClosedPeriodExposure),

    /// Des écritures exposées changeraient, et l'auteur n'est pas un
    /// Administrateur en session (Comptable, ou clé d'API quel que soit le rôle
    /// de son créateur) : l'accusé n'y change rien. → `403
    /// PROJECT_REASSIGNMENT_CLOSED_PERIOD_ADMIN_ONLY`.
    #[error(
        "Seul un Administrateur en session peut changer le compte analytique de {} écriture(s) d'une période close",
        .0.entry_count
    )]
    ProjectReassignmentClosedPeriodAdminOnly(ClosedPeriodExposure),

    // --- Story 82-2a : le geste « attributs de ligne » -----------------------
    //
    // Même régime d'accusé que la réaffectation analytique (36-16a) : un geste
    // en `NeedsAcknowledgement` (`freezes::edit_permission`) se refuse avant
    // toute écriture, en nommant ce qui serait touché.
    /// Des écritures exposées (exercice clos ou postérieur clos sur le libellé
    /// ou un compte analytique, verrou de période) changeraient, et
    /// l'Administrateur en session n'a pas accusé (`acknowledgeClosedPeriods`).
    /// → `409 LINE_ATTRIBUTES_CLOSED_PERIOD`.
    #[error(
        "Modifier ces attributs toucherait {} écriture(s) d'une période close",
        .0.entry_count
    )]
    LineAttributesClosedPeriod(ClosedPeriodExposure),

    /// Même exposition, et l'auteur n'est pas un Administrateur en session
    /// (Comptable, ou clé d'API quel que soit le rôle de son créateur) :
    /// l'accusé n'y change rien. → `403
    /// LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY`.
    #[error(
        "Seul un Administrateur en session peut modifier les attributs de {} écriture(s) d'une période close",
        .0.entry_count
    )]
    LineAttributesClosedPeriodAdminOnly(ClosedPeriodExposure),

    /// Un `lineId` demandé n'est pas une ligne de l'écriture (autre écriture,
    /// autre société, inexistant), jugé sous le verrou des lignes. `position` est
    /// le rang 1-based de l'élément dans `lines` de la requête. → `400
    /// VALIDATION_ERROR` à la route unitaire (`details.line` = `position`) ; code
    /// interne `LINE_ATTRIBUTES_UNKNOWN_LINE`, que le lot du recodage rend tel
    /// quel.
    #[error("La ligne au rang {position} de la requête n'est pas une ligne de l'écriture")]
    LineAttributesUnknownLine { position: usize },

    /// La facture est réglée dans un **groupe** (Story 43-6, #823, #1167) : un
    /// de ses règlements porte un identifiant de ligne
    /// (`invoice_settlements.journal_entry_line_id`), et son écriture porte
    /// aussi la banque, l'écart éventuel et les créances des autres factures.
    /// Le geste, qui réimpute ses écritures **entières**, les réécrirait : il
    /// refuse, sans rien écrire. → `409 PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT`,
    /// `details { invoiceId, journalEntryId }` (la plus petite écriture groupée).
    #[error(
        "La facture {invoice_id} est réglée dans un groupe (écriture {journal_entry_id}) : son compte analytique ne se change pas"
    )]
    ProjectReassignmentGroupedSettlement {
        invoice_id: i64,
        journal_entry_id: i64,
    },

    /// Story 72-6a (#2083) : le contact est client et a des factures émises
    /// (validées, ou annulées par un avoir) ; décocher « Client » est refusé,
    /// sans rien écrire. → `409 CONTACT_CLIENT_HAS_INVOICES`,
    /// `details { invoiceCount }`.
    #[error("Le contact est client et a {count} facture(s) émise(s) : il reste client")]
    ContactClientHasInvoices { count: i64 },

    /// Réactivation d'un contact archivé (#2304) : un contact **actif** de la même
    /// société porte son numéro de client ; rien n'est écrit. Les trois champs
    /// désignent ce porteur. → `409 CLIENT_NUMBER_ALREADY_EXISTS`,
    /// `details { contactId, contactName, clientNumber }`.
    #[error("Le contact actif {contact_id} ({contact_name}) porte déjà ce numéro de client")]
    ContactClientNumberTaken {
        contact_id: i64,
        contact_name: String,
        client_number: String,
    },

    // --- Lettrage (Story 15-1a-i, #518) — refus de la primitive unique ---
    //
    // ⚠️ L'ordre des variantes ci-dessous suit les RANGS des refus de
    // `letterings::create_group_in_tx` (AC3) ; une requête qui cumule deux
    // causes rend la première. Le 404 (rang 2) est [`DbError::NotFound`],
    // indiscernable d'une ligne inexistante (AC11). Tous sont des refus
    // MÉTIER, jamais un `Invariant` : mappés vers 400 (forme) ou 409 (état).
    /// Rang 1 : moins de deux identifiants de lignes, ou un doublon. → 400.
    #[error("Un lettrage réunit au moins deux lignes distinctes")]
    LetteringTooFewLines,

    /// Plus de lignes que le plafond d'un groupe manuel
    /// ([`kesh_core::lettering::MAX_LINES_PER_GROUP`], AC6) → 400. Le plafond
    /// voyage dans `max` (revue P1, E-4).
    #[error("Un lettrage réunit au plus {max} lignes")]
    LetteringTooManyLines { max: usize },

    /// Rang 3 : les lignes ne portent pas toutes sur le même compte. → 409.
    #[error("Les lignes d'un lettrage doivent toutes porter sur le même compte")]
    LetteringAccountsDiffer,

    /// Rang 4 : le compte n'est pas lettrable (R4 — ni actif ni passif, ou
    /// désigné par un compte bancaire, archivé compris). Exigé à la CRÉATION
    /// d'un groupe seulement (C104). → 409.
    #[error("Compte non lettrable")]
    LetteringAccountNotLetterable,

    /// Rang 4 bis (mode manuel) : aucune ligne du groupe n'est « en période
    /// ouverte » — exercice clos, exercice postérieur clos, ou date ≤ verrou de
    /// période (R7). Vaut pour le lettrage comme pour le délettrage. → 409.
    ///
    /// ⚠️ Son code, `LETTERING_ALL_LINES_IN_CLOSED_PERIODS`, est **réemployé**
    /// par le rang 2 bis des annulations
    /// ([`SettlementCancelBlocker::DocumentLetteringInClosedPeriods`], Story
    /// 15-1a2-0) : le texte rendu sous ce code diffère selon la route.
    #[error("Toutes les lignes du lettrage sont dans une période close")]
    LetteringAllLinesInClosedPeriods,

    /// Rang 5 (mode manuel) : une ligne appartient à une pièce (motifs
    /// `OwnedBy*` de `reversal_blockers`, R5) — son lettrage est celui de sa
    /// pièce. Rendu aussi au délettrage d'un groupe `reversal` dont une ligne
    /// appartient à une pièce (AC5, refus 2). → 409, avec `documentId` /
    /// `documentNumber`.
    #[error("Une ligne du lettrage appartient à une pièce ({})", .blocker.code())]
    LetteringLineOwnedByDocument {
        blocker: ReversalBlocker,
        document_id: Option<i64>,
        document_label: Option<String>,
    },

    /// Rang 6 : une ligne est déjà lettrée — `code` est celui de son groupe.
    /// → 409.
    #[error("Une ligne est déjà lettrée (code {code})")]
    LetteringLineAlreadyLettered { code: String },

    /// Rang 7 : la somme `Σ(débit − crédit)` des lignes n'est pas nulle. → 409.
    #[error("Les lignes ne se soldent pas : écart de {difference}")]
    LetteringUnbalanced { difference: rust_decimal::Decimal },

    /// Délettrage manuel d'un groupe d'origine `document` : son lettrage suit
    /// la pièce et ses règlements, il ne se défait pas à la main (AC5, refus 1).
    /// → 409.
    #[error("Ce lettrage est celui d'une pièce")]
    LetteringIsDocument,

    /// L'`UPDATE` final d'une primitive n'a pas trouvé le nombre de lignes
    /// attendu (R7 point 4). Les lignes sont tenues depuis la lecture
    /// verrouillante : seul un défaut y mène — mais c'est un refus MÉTIER
    /// (« réessayez »), jamais un succès partiel ni un 500. → 409.
    #[error("Le lettrage a changé entre-temps")]
    LetteringConcurrentChange,

    /// Propositions de lettrage refusées (Story 15-1b, AC5) : le compte porte
    /// plus de lignes **candidates** — ouvertes et lettrables à la main — que le
    /// plafond du moteur ([`kesh_core::lettering::proposals::MAX_PROPOSAL_CANDIDATES`]).
    /// Jamais une troncature muette. Le plafond voyage dans `max` (patron de
    /// [`DbError::LetteringTooManyLines`]). → 422.
    #[error(
        "Trop de lignes ouvertes sur ce compte pour proposer des rapprochements (plus de {max})"
    )]
    LetteringProposalsTooManyLines { max: usize },

    /// Complément des soldes de départ refusé (Story 25-7, #445).
    ///
    /// Le statut HTTP et le code se dérivent de la raison côté API ;
    /// `account_id` / `account_number` désignent le compte fautif pour les
    /// refus par compte.
    /// ⛔ Jamais un `Invariant` : ce sont des refus métier, pas des défauts.
    #[error("Complément des soldes de départ refusé ({})", .reason.code())]
    OpeningComplementRefused {
        reason: crate::repositories::opening_complement::OpeningComplementRefusal,
        account_id: Option<i64>,
        /// Numéro du compte fautif, quand il appartient à la société.
        account_number: Option<String>,
    },

    /// Aucun exercice ouvert ne couvre la date fournie (Story 5.2).
    /// Distinct de `FiscalYearClosed` — l'exercice est peut-être
    /// inexistant (date hors de tous les exercices connus) OU clôturé.
    /// Mappé vers HTTP 400 `FISCAL_YEAR_INVALID` côté API.
    #[error("Aucun exercice ouvert ne couvre cette date")]
    FiscalYearInvalid,

    /// Un champ de configuration requis pour l'opération est absent
    /// (Story 5.2 : `default_receivable_account_id` ou
    /// `default_revenue_account_id` manquant dans `company_invoice_settings`).
    /// Depuis la Story 15-6a, l'avoir ne lit plus la créance dans les
    /// réglages (il la lit sur l'écriture de vente) : un débiteurs vide ne
    /// l'atteint plus ; la validation de facture, si. L'avoir peut encore le
    /// rendre pour le produit de repli ; plus pour la TVA due, que l'avoir
    /// lit sur l'écriture de vente (Story 85-1).
    /// Mappé vers HTTP 400 `CONFIGURATION_REQUIRED` côté API.
    #[error("Configuration manquante : {0}")]
    ConfigurationRequired(String),

    /// Le compte bancaire visé est **clos** (`bank_accounts.closed_on` non nul)
    /// — Story 28-4a (#642). Un compte clos est en lecture seule : tout chemin
    /// d'écriture qui le viserait refuse, côté serveur. Mappé vers HTTP `409`
    /// `BANK_ACCOUNT_CLOSED`, `details.bankAccountId`.
    ///
    /// Produite par les gardes du dépôt (`bank_accounts::ensure_open_in_tx`,
    /// `ensure_open_unarchived_in_tx`, et les instructions verrouillées qui
    /// lisent `closed_on` au sol) et par la revérification verrouillante de
    /// l'import et de la création de lot
    /// (`bank_accounts::recheck_open_unarchived_locked_in_tx`, Story 29-4a,
    /// #651) ; la route la remonte en
    /// `AppError::Database(DbError::BankAccountClosed { … })`.
    #[error("Compte bancaire clos — lecture seule : id={bank_account_id}")]
    BankAccountClosed { bank_account_id: i64 },

    /// Le compte source d'un lot de paiement n'a **pas d'IBAN** (carte de
    /// crédit) — Story 34-11a1 (#972, C-e341-18). Un fichier `pain.001` exige
    /// l'IBAN du débiteur : le lot est refusé à sa création
    /// (`payment_batches::create_batch`, rien n'est écrit), et la génération
    /// d'un lot forgé en base refuse au lieu d'échouer au décodage (500).
    /// Fondé sur `iban IS NULL`, jamais sur le type du compte. Mappé vers HTTP
    /// `409` `PAYMENT_BATCH_ACCOUNT_HAS_NO_IBAN`, `details.bankAccountId`.
    #[error("Le compte bancaire source n'a pas d'IBAN : id={bank_account_id}")]
    PaymentBatchAccountHasNoIban { bank_account_id: i64 },

    /// Le compte source d'un lot de paiement n'a **pas d'IBAN suisse ou
    /// liechtensteinois** — Story 101-1 (#1843). Le fichier `pain.001` désigne la
    /// banque du compte débité par l'IID lu dans l'IBAN (`DbtrAgt/ClrSysMmbId`). Refus
    /// **à la création du lot seulement** (`create_batch`, rien n'est écrit), jamais au
    /// téléchargement. Mappé vers HTTP `409` `PAYMENT_BATCH_ACCOUNT_NOT_SWISS`,
    /// `details.bankAccountId`.
    #[error(
        "Le compte bancaire source n'a pas d'IBAN suisse ou liechtensteinois : id={bank_account_id}"
    )]
    PaymentBatchAccountNotSwiss { bank_account_id: i64 },

    /// Le compte source d'un lot de paiement a un **QR-IBAN** — Story 101-1 (#1843,
    /// D2-bis). Le guide SIX interdit un QR-IBAN en `DbtrAcct` ; son IID nomme un
    /// identifiant de QR-facture, non une banque. Même emplacement et même statut que
    /// [`DbError::PaymentBatchAccountNotSwiss`] ; mappé vers HTTP `409`
    /// `PAYMENT_BATCH_ACCOUNT_IS_QR_IBAN`, `details.bankAccountId`.
    #[error("Le compte bancaire source a un QR-IBAN : id={bank_account_id}")]
    PaymentBatchAccountIsQrIban { bank_account_id: i64 },

    /// Story 89-1 (#1873, M-5) — l'annulation **ordinaire** d'un lot dont le
    /// fichier a été téléchargé, ou dont l'état est inconnu (lot d'avant la
    /// migration, lot restauré). Rien n'est écrit, quel que soit le rôle : un
    /// administrateur libère les factures ou annule le lot par
    /// `cancel-declared`. Mappé vers HTTP `409` `PAYMENT_BATCH_FILE_DOWNLOADED`,
    /// `details { paymentBatchId, downloadedAt, fileState }`.
    #[error("Le fichier du lot {payment_batch_id} a été téléchargé ({file_state})")]
    PaymentBatchFileDownloaded {
        payment_batch_id: i64,
        downloaded_at: Option<chrono::NaiveDateTime>,
        file_state: &'static str,
    },

    /// Story 89-1 (M-5, B3-P1 MEDIUM-1) — l'annulation **par un
    /// administrateur** d'un lot dont le fichier n'a jamais été téléchargé :
    /// l'annulation ordinaire suffit. Rien n'est écrit. Mappé vers HTTP `409`
    /// `PAYMENT_BATCH_FILE_NOT_DOWNLOADED`, `details { paymentBatchId }`.
    #[error("Le fichier du lot {payment_batch_id} n'a jamais été téléchargé")]
    PaymentBatchFileNotDownloaded { payment_batch_id: i64 },

    /// Story 89-1 (M-7) — le téléchargement du fichier d'un lot annulé. Rien
    /// n'est écrit ni audité. Mappé vers HTTP `409` `PAYMENT_BATCH_CANCELLED`,
    /// `details { paymentBatchId }`.
    #[error("Le lot {payment_batch_id} est annulé : son fichier ne se télécharge plus")]
    PaymentBatchCancelled { payment_batch_id: i64 },

    /// Story 89-1 (M-7, B3-P1 HIGH-1) — le téléchargement du fichier d'un lot
    /// dont au moins une ligne est libérée : le fichier gardé porte encore la
    /// facture libérée, qui a pu entrer dans un autre lot. Rien n'est écrit ni
    /// audité. Mappé vers HTTP `409` `PAYMENT_BATCH_FILE_PARTLY_RELEASED`,
    /// `details { paymentBatchId, releasedCount }`.
    #[error("Le lot {payment_batch_id} porte {released_count} ligne(s) libérée(s)")]
    PaymentBatchFilePartlyReleased {
        payment_batch_id: i64,
        released_count: i64,
    },

    /// #2297 — le premier téléchargement d'un lot dont la société porte un nom
    /// trop long pour la banque. Rien n'est écrit ni audité. Mappé vers HTTP `409`
    /// `PAYMENT_BATCH_COMPANY_NAME_TOO_LONG`, `details { paymentBatchId, length,
    /// maxLength }`.
    #[error(
        "Lot {payment_batch_id} : le nom de la société dépasse {max_length} caractères ({length})"
    )]
    PaymentBatchCompanyNameTooLong {
        payment_batch_id: i64,
        length: usize,
        max_length: usize,
    },

    /// #2297 — le premier téléchargement d'un lot dont au moins un fournisseur
    /// porte un nom trop long pour la banque ; chacun une fois, dans l'ordre du
    /// lot. Rien n'est écrit ni audité. Mappé vers HTTP `409`
    /// `PAYMENT_BATCH_CREDITOR_NAME_TOO_LONG`, `details { paymentBatchId,
    /// maxLength, creditors: [{ contactId, contactName, length }] }`.
    #[error("Lot {payment_batch_id} : {} nom(s) de fournisseur trop long(s)", creditors.len())]
    PaymentBatchCreditorNameTooLong {
        payment_batch_id: i64,
        max_length: usize,
        creditors: Vec<CreditorNameTooLong>,
    },

    /// Story 89-1 (M-4) — la libération d'une ligne refusée. `reason`, évalué
    /// dans cet ordre : `already_released`, `not_holding`,
    /// `file_not_downloaded`, `debit_on_statement`, `invoice_not_open`. Rien
    /// n'est écrit. Mappé vers HTTP `409` `PAYMENT_BATCH_ITEM_NOT_RELEASABLE`,
    /// `details { paymentBatchId, supplierInvoiceId, reason }`.
    #[error(
        "La ligne de la facture {supplier_invoice_id} du lot {payment_batch_id} ne se libère pas : {reason}"
    )]
    PaymentBatchItemNotReleasable {
        payment_batch_id: i64,
        supplier_invoice_id: i64,
        reason: &'static str,
    },

    /// Pool épuisé ou timeout d'acquisition (retry-able côté API → 503).
    #[error("Pool de connexions épuisé ou timeout : {0}")]
    ConnectionUnavailable(String),

    /// Entrée invalide détectée côté repository (validation métier qui
    /// nécessite un round-trip DB, ex. `paid_at` antérieur à `invoice.date`).
    /// Le payload est un code stable (non i18n) — le handler le mappe vers
    /// une clé i18n FTL. Mappé vers HTTP 400 côté API.
    #[error("Entrée invalide : {0}")]
    InvalidInput(String),

    /// Invariant du crate violé (ex: AUTO_INCREMENT retourne une valeur impossible).
    /// Indique un bug ou un état de DB corrompu, jamais une erreur utilisateur.
    #[error("Invariant kesh-db violé : {0}")]
    Invariant(String),

    /// Donnée trop longue pour sa colonne (MariaDB **1406** `ER_DATA_TOO_LONG`)
    /// ou hors de la plage du type (**1264** `ER_WARN_DATA_OUT_OF_RANGE`).
    /// Story 12-5c (dette D2) : un champ d'un QR tiers **non conforme SIX 2.2**
    /// (nom créancier > 70 chars, message > 140, etc.) dépasse la largeur de sa
    /// colonne à l'INSERT staging. Variante typée (séparée du repli `Sqlx`) pour
    /// que la couche d'ingestion 12-5c mappe cet échec **par-fichier** (`failed[]`
    /// avec `error_code = "FIELD_TOO_LONG"`, HTTP 200) au lieu d'un 500 global.
    #[error("Donnée trop longue ou hors plage : {0}")]
    DataLengthOrRange(String),

    /// Erreur SQLx non classifiée (syntaxe, type mismatch, etc.).
    ///
    /// `#[source]` préserve la chaîne d'erreur pour anyhow/tracing —
    /// `DbError::source()` renvoie bien la `sqlx::Error` sous-jacente.
    #[error("Erreur SQLx : {0}")]
    Sqlx(#[source] sqlx::Error),
}

/// Qui réclame le compte de différences d'arrondi (Story 25-4-c4-a, #494).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundingContext {
    /// Un paiement égal au reste arrondi au centime solde la facture
    /// (règlement manuel, rapprochement — Story 25-4-c3-b).
    Payment,
    /// Une facture validée porte un arrondi à 5 centimes. L'**avoir** n'y passe
    /// plus : il contre-passe l'arrondi sur le compte que la vente a mouvementé
    /// (Story 15-6a, #523 — `invoice_settlements::sale_rounding_account`).
    Issuance,
}

/// Un réglage **obligatoire** de facturation que la finalisation de l'assistant
/// doit remplir (Story 36-19, #1200) — ordre du refus : débiteurs, puis produit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DefaultInvoiceSetting {
    /// `default_receivable_account_id` — le compte débiteurs (rôle `Receivable`).
    Receivable,
    /// `default_revenue_account_id` — le compte de produit par défaut (rôle
    /// `DefaultRevenue`).
    Revenue,
}

/// Pourquoi un réglage obligatoire ne peut pas être rempli (Story 36-19, D5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefaultInvoiceAccountCause {
    /// Le réglage est vide et aucun compte actif ne porte le rôle.
    NoRoleAccount,
    /// Le réglage désigne un compte de la société **archivé**.
    DesignatedArchived { account_number: String },
    /// Le réglage désigne un compte qui n'est pas de la société (revue P1,
    /// B6/E3) : la clé étrangère ne porte que sur `accounts.id`. Inatteignable
    /// par l'API d'une installation mono-société (le `PUT` contrôle la société),
    /// nommé pour ne pas dire « archivé » d'un compte qui ne l'est pas.
    DesignatedOutsideCompany,
    /// Le réglage est vide et le compte qui porte le rôle n'est pas imputable
    /// (un sous-compte a été créé sous lui).
    RoleAccountNotPostable { account_number: String },
    /// Le réglage est vide et le compte qui porte le rôle est le compte du grand
    /// livre d'un compte bancaire non archivé (Story 15-6c ; refs #987) — compte
    /// débiteurs seulement.
    RoleAccountLinkedToBankAccount {
        account_number: String,
        /// Nom d'affichage du premier compte bancaire lié, par `id`.
        bank_label: String,
    },
    /// Le réglage est vide et le compte qui porte le rôle est tenu **en devise**
    /// (Story 37-1, AC-4 ; intégration de la v0.18.0 dans l'Epic 37) : un
    /// réglage de facturation débite ou crédite en CHF, et le `PUT` des réglages
    /// refuse un tel compte (`ACCOUNT_IN_FOREIGN_CURRENCY`).
    RoleAccountInForeignCurrency {
        account_number: String,
        /// Code ISO 4217 de la devise du compte.
        currency: String,
    },
    /// Le réglage **compte de produit par défaut** est vide et le compte qui porte
    /// le rôle est un compte de gains ou de pertes de change — de la société ou
    /// propre à un compte en devise (Story 37-1, AC-4, FR-37-1-12 ; intégration de
    /// la v0.18.0) : la finalisation ne le désigne pas d'office, comme le `PUT`
    /// des réglages le refuse (`accounts::designation_refusal_in_tx`). Le compte
    /// de conversion n'est pas visé (revue P1 de l'intégration, M1) : `designation`
    /// ne vaut jamais `Transit` ici.
    RoleAccountIsFxAccount {
        account_number: String,
        designation: FxDesignation,
        /// Numéro du compte en devise qui le désigne (désignation propre) ; `None`
        /// pour une désignation de la société (revue P1 de l'intégration, L1).
        holder_number: Option<String>,
    },
}

/// Un élément de [`DbError::DefaultInvoiceAccountsUnavailable`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnavailableDefaultInvoiceAccount {
    pub setting: DefaultInvoiceSetting,
    pub cause: DefaultInvoiceAccountCause,
}

/// Le côté que solde un règlement (Story 15-6b, #474) : la **créance** d'une
/// facture client, ou la **dette** d'une facture fournisseur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimSide {
    /// Le compte débiteurs, lu sur l'écriture de vente.
    Receivable,
    /// Le compte créanciers, lu sur l'écriture d'achat.
    Payable,
}

impl ClaimSide {
    /// Discriminant machine exposé dans `details.claim`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Receivable => "receivable",
            Self::Payable => "payable",
        }
    }
}

/// D'où vient le compte qui coïncide avec le compte soldé — donc quel est le
/// remède (Story 15-6b, #474 ; choix C-15-6-26, C-15-6-30).
///
/// ⚠️ **Le rôle suit la colonne de réglage lue, pas la route** : un même compte
/// désigné sort sous le même rôle partout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettlementAccountRole {
    /// La contrepartie que l'utilisateur **choisit** (compte interne, compte
    /// bancaire du virement) ou que porte le **compte bancaire** du geste (lot,
    /// rapprochement). Remède : un autre compte, ou relier le compte bancaire à
    /// son propre compte de banque.
    Counterparty,
    /// Le compte de différences d'arrondi des réglages
    /// (`default_rounding_account_id`), **quel que soit le geste** : règlement,
    /// rapprochement, reste d'arrondi d'un solde, nature `rounding`.
    Rounding,
    /// Le compte d'une nature de solde des réglages — `discount`, `bank_fees`,
    /// `bad_debt` seulement (la nature `rounding` est [`Self::Rounding`]).
    WriteOffNature,
    /// Le compte de produit des frais de rappel des réglages de rappel (Story
    /// 67-1a). Remède : en désigner un autre dans les réglages de rappel.
    DunningFeeIncome,
    /// Story 87-2a (AC-10) — le compte de TVA due des réglages
    /// (`default_vat_payable_account_id`), qui reçoit le **transfert** d'un
    /// règlement en contre-prestations reçues. Retiré par la Story 85-1 (plus de
    /// constructeur), recréé ici ; remède : en désigner un autre dans
    /// Administration → Facturation. Depuis la Story 87-2b, aussi la TVA due
    /// d'une **acquisition** transférée au paiement d'une facture fournisseur
    /// (`claim: payable`).
    VatPayable,
    /// Story 87-2b (AC-7) — le compte d'impôt préalable des réglages
    /// (`default_vat_recoverable_account_id`), qui reçoit le **transfert** du
    /// paiement d'une facture fournisseur en contre-prestations reçues ; remède :
    /// en désigner un autre dans Administration → Facturation.
    VatRecoverable,
}

impl SettlementAccountRole {
    /// Discriminant machine exposé dans `details.role`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Counterparty => "counterparty",
            Self::Rounding => "rounding",
            Self::WriteOffNature => "write_off_nature",
            Self::VatPayable => "vat_payable",
            Self::VatRecoverable => "vat_recoverable",
            Self::DunningFeeIncome => "dunning_fee_income",
        }
    }
}

/// Le lot de paiement et la facture en cause, quand le refus naît à la
/// **confirmation d'un lot** (Story 15-6b, AC6) : le remède n'y est pas celui
/// du règlement unitaire — l'utilisateur n'y choisit aucun compte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettlementBatchContext {
    pub payment_batch_id: i64,
    pub supplier_invoice_id: i64,
    /// Ce qui nomme la facture fournisseur, relu par `confirm_batch` : la forme courte,
    /// le numéro interne d'abord (Story 33-1b, #926).
    pub supplier_invoice_label: Option<String>,
}

impl DbError {
    /// Raccourci de construction de [`DbError::AccountsNotPostable`] : trie,
    /// dédoublonne et vérifie la non-vacuité par [`NonPostableAccounts::new`].
    pub fn accounts_not_postable(accounts: impl IntoIterator<Item = NonPostableAccount>) -> Self {
        Self::AccountsNotPostable(NonPostableAccounts::new(accounts))
    }

    /// Une erreur de rendu du numéro d'une pièce (Story 35-1, #948, D4) :
    /// [`DbError::NumberFormatUnrenderable`] avec sa cause, ou
    /// [`DbError::Invariant`] pour un compteur < 1 (interdit par la base).
    pub fn number_render_failed(
        document: NumberedDocument,
        err: &kesh_core::invoice_format::FormatError,
        format: &str,
        fiscal_year_name: &str,
    ) -> Self {
        match NumberFormatCause::from_render_error(err) {
            Some(cause) => Self::NumberFormatUnrenderable {
                document,
                cause,
                format: format.to_string(),
                fiscal_year_name: fiscal_year_name.to_string(),
                number: None,
            },
            None => Self::Invariant(format!(
                "rendu du numéro ({}) échoué : {err}",
                document.api_value()
            )),
        }
    }

    /// Story 35-1 (#948, D5) — une violation d'unicité qui **nomme**
    /// `constraint` (`uq_invoices_number`, `uq_credit_notes_number`) devient
    /// [`DbError::NumberFormatUnrenderable`], cause `Duplicate` : le numéro que
    /// le format vient de rendre, `number`, est déjà attribué dans la société.
    /// Toute autre erreur est rendue telle quelle ([`Self::names_unique_key`]).
    pub fn into_number_duplicate(
        self,
        constraint: &str,
        document: NumberedDocument,
        format: &str,
        fiscal_year_name: &str,
        number: &str,
    ) -> Self {
        if !self.names_unique_key(constraint) {
            return self;
        }
        Self::NumberFormatUnrenderable {
            document,
            cause: NumberFormatCause::Duplicate,
            format: format.to_string(),
            fiscal_year_name: fiscal_year_name.to_string(),
            number: Some(number.to_string()),
        }
    }

    /// Cette erreur est-elle une violation de l'unicité `constraint` ?
    ///
    /// La contrainte se lit à la **fin** du message 1062 de MariaDB
    /// (`Duplicate entry '<valeur>' for key '<clé>'`, ou `'<table>.<clé>'` sous
    /// MySQL 8) : la valeur dupliquée peut contenir le nom d'une autre contrainte
    /// sans qu'elle soit en cause (Story 35-1, revue P1, B2).
    pub fn names_unique_key(&self, constraint: &str) -> bool {
        matches!(self, Self::UniqueConstraintViolation(message)
            if message.ends_with(&format!("for key '{constraint}'"))
                || message.ends_with(&format!(".{constraint}'")))
    }

    /// Code d'erreur structuré pour le mapping API (utilisé par `kesh-api`
    /// pour construire les réponses d'erreur JSON).
    pub fn error_code(&self) -> &'static str {
        match self {
            Self::NotFound => "NOT_FOUND",
            Self::Lease(refusal) => refusal.code(),
            Self::Building(refusal) => refusal.code(),
            Self::OptimisticLockConflict => "OPTIMISTIC_LOCK_CONFLICT",
            Self::ProductPriceLastEntry => "PRODUCT_PRICE_LAST_ENTRY",
            Self::ProductPricePastForbidden => "PRODUCT_PRICE_PAST_FORBIDDEN",
            Self::ProductPriceTodayLocked => "PRODUCT_PRICE_TODAY_LOCKED",
            Self::ProductPriceNotToday => "PRODUCT_PRICE_NOT_TODAY",
            Self::UniqueConstraintViolation(_) => "UNIQUE_CONSTRAINT_VIOLATION",
            Self::ForeignKeyViolation(_) => "FOREIGN_KEY_VIOLATION",
            Self::CheckConstraintViolation(_) => "CHECK_CONSTRAINT_VIOLATION",
            Self::IllegalStateTransition(_) => "ILLEGAL_STATE_TRANSITION",
            Self::FiscalYearClosed => "FISCAL_YEAR_CLOSED",
            Self::LaterFiscalYearClosed { .. } => "LATER_FISCAL_YEAR_CLOSED",
            Self::LaterFiscalYearMonoCurrency { .. } => "LATER_FISCAL_YEAR_MONO_CURRENCY",
            Self::FxAccountInvalid { .. } => "FX_ACCOUNT_INVALID",
            Self::MultiCurrencyIrreversible => "MULTI_CURRENCY_IRREVERSIBLE",
            Self::MultiCurrencyDisabled { .. } => "MULTI_CURRENCY_DISABLED",
            Self::VatCodeReferenceRefused { .. } => "VALIDATION_ERROR",
            Self::VatDefaultOnVatAccount { .. } => "VAT_DEFAULT_ON_VAT_ACCOUNT",
            Self::VatLineRefused(refus) => refus.code.as_str(),
            Self::VatDocumentRefused(refus) => refus.code(),
            Self::VatRecodingRefused(refus) => refus.code(),
            Self::VatReturnRefused(refus) => refus.as_str(),
            Self::CurrencyUnknown { .. } => "CURRENCY_UNKNOWN",
            Self::RateUnavailable { .. } => "RATE_UNAVAILABLE",
            Self::AccountCurrencyLocked => "ACCOUNT_CURRENCY_LOCKED",
            Self::AccountForeignParentHasEntries { .. } => "ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES",
            Self::AccountCurrencyInUse { .. } => "ACCOUNT_CURRENCY_IN_USE",
            Self::AccountCurrencyProviderLinked { .. } => "ACCOUNT_CURRENCY_PROVIDER_LINKED",
            Self::AccountInForeignCurrency { .. } => "ACCOUNT_IN_FOREIGN_CURRENCY",
            Self::AccountIsFxDifferenceAccount { .. } => "ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT",
            Self::MirrorAccountInvalid { .. } => "MIRROR_ACCOUNT_INVALID",
            Self::AccountIsMirror { .. } => "ACCOUNT_IS_MIRROR",
            Self::FxMultipleCurrencies { .. } => "FX_MULTIPLE_CURRENCIES",
            Self::FxLine(core) => core.error_code(),
            Self::AccountRequiresCurrency { .. } => "ACCOUNT_REQUIRES_CURRENCY",
            Self::FxAccountInChf { .. } => "FX_ACCOUNT_IN_CHF",
            Self::FxCurrencyMismatch { .. } => "FX_CURRENCY_MISMATCH",
            Self::FxRateNotAfc { .. } => "FX_RATE_NOT_AFC",
            Self::EntryIsFxRevaluation => "ENTRY_IS_FX_REVALUATION",
            Self::FxRevaluationAccountInvalid { .. } => "FX_REVALUATION_ACCOUNT_INVALID",
            Self::FxRevaluationValueOutOfRange { .. } => "FX_VALUE_OUT_OF_RANGE",
            Self::ForeignAccountsNotRevalued(_) => "FOREIGN_ACCOUNTS_NOT_REVALUED",
            Self::EarlierFiscalYearOpen { .. } => "EARLIER_FISCAL_YEAR_OPEN",
            Self::NextFiscalYearMissing { .. } => "NEXT_FISCAL_YEAR_MISSING",
            Self::NextFiscalYearClosed { .. } => "NEXT_FISCAL_YEAR_CLOSED",
            Self::InactiveOrInvalidAccounts => "INACTIVE_OR_INVALID_ACCOUNTS",
            // Story 36-19 : le code du rendu, que la Story 36-17 reconnaît.
            Self::DefaultInvoiceAccountsUnavailable(_) => "VALIDATION_ERROR",
            Self::AccountsNotPostable(_) => "ACCOUNT_NOT_POSTABLE",
            Self::DesignatedAccountsNotPostable(_) => "ACCOUNT_NOT_POSTABLE",
            Self::DesignatedAccountsWrongType(_) => "DESIGNATED_ACCOUNT_WRONG_TYPE",
            Self::NumberFormatUnrenderable { .. } => "NUMBER_FORMAT_UNRENDERABLE",
            Self::RoundingAccountNotConfigured { .. } => "ROUNDING_ACCOUNT_NOT_CONFIGURED",
            Self::WriteOffAccountNotConfigured { .. } => "WRITE_OFF_ACCOUNT_NOT_CONFIGURED",
            Self::DunningFeeAccountNotConfigured => "DUNNING_FEE_ACCOUNT_NOT_CONFIGURED",
            Self::DunningFeeAccountInvalid { .. } => "DUNNING_FEE_ACCOUNT_INVALID",
            Self::DunningFeeAccountRequired => "DUNNING_FEE_ACCOUNT_REQUIRED",
            Self::ReminderFeeCollected { .. } => "REMINDER_FEE_COLLECTED",
            Self::InvoiceBelowMinimum { .. } => "INVOICE_BELOW_MINIMUM",
            Self::InvoiceExternalMismatch(c) => {
                if c.refus == Some(kesh_core::accounting::piece_externe::RefusExterne::Tva) {
                    "INVOICE_EXTERNAL_VAT_MISMATCH"
                } else {
                    "INVOICE_EXTERNAL_TOTAL_MISMATCH"
                }
            }
            Self::VatRatesNotValidAtDate { .. } => "VAT_RATE_NOT_VALID_AT_DATE",
            Self::SupplierLineNotInCentimes { .. } => "SUPPLIER_INVOICE_LINE_NOT_IN_CENTIMES",
            Self::SupplierLineOutOfRange { .. } => "VALIDATION_ERROR",
            Self::SupplierInvoiceTotalOutOfRange => "VALIDATION_ERROR",
            Self::DateOutsideFiscalYear => "DATE_OUTSIDE_FISCAL_YEAR",
            Self::AccountHasEntries { .. } => "ACCOUNT_HAS_ENTRIES",
            Self::AccountDesignatedInSettings { .. } => "ACCOUNT_DESIGNATED_IN_SETTINGS",
            Self::AccountLinkedToBankAccount { .. } => "ACCOUNT_LINKED_TO_BANK_ACCOUNT",
            Self::SettlementAccountIsCreditCard { .. } => "SETTLEMENT_ACCOUNT_IS_CREDIT_CARD",
            Self::BankAccountIsProvider { .. } => "BANK_ACCOUNT_IS_PROVIDER",
            Self::BankTransactionPostedByProvider { .. } => {
                "RECONCILIATION_ALREADY_POSTED_BY_PROVIDER"
            }
            Self::BankTransactionPossiblyBooked { .. } => "RECONCILIATION_POSSIBLY_ALREADY_BOOKED",
            Self::AccountRoleAlreadyAssigned { .. } => "ACCOUNT_ROLE_ALREADY_ASSIGNED",
            Self::AccountParentArchived { .. } => "ACCOUNT_PARENT_ARCHIVED",
            Self::AccountParentCycle { .. } => "ACCOUNT_PARENT_CYCLE",
            Self::AccountParentHasEntries { .. } => "ACCOUNT_PARENT_HAS_ENTRIES",
            Self::AccountParentBankLinked { .. } => "ACCOUNT_PARENT_BANK_LINKED",
            Self::AccountParentDesignated { .. } => "ACCOUNT_PARENT_DESIGNATED",
            Self::AccountGroupInvalid { .. } => "ACCOUNT_GROUP_INVALID",
            Self::AccountParentNotFound => "VALIDATION_ERROR",
            Self::AccountRoleInvalidForType { .. } => "ACCOUNT_ROLE_INVALID_FOR_TYPE",
            Self::InvalidRevenueAccounts(_) => "INVOICE_LINE_REVENUE_ACCOUNT_INVALID",
            Self::CreditNoteRevenueAccountsArchived(_) => "CREDIT_NOTE_REVENUE_ACCOUNT_ARCHIVED",
            Self::CreditNoteBlockedBySettlement { .. } => "CREDIT_NOTE_INVOICE_SETTLED",
            Self::SaleVatNotFound { .. } => "SALE_VAT_NOT_FOUND",
            Self::VatDeferredAccountMissing { .. } => "VAT_DEFERRED_ACCOUNT_MISSING",
            Self::VatDeferredAccountAmbiguous { .. } => "VAT_DEFERRED_ACCOUNT_AMBIGUOUS",
            Self::VatDeferredBalanceInconsistent { .. } => "VAT_DEFERRED_BALANCE_INCONSISTENT",
            Self::VatTransitionPostedForPiece { .. } => "VAT_TRANSITION_POSTED_FOR_PIECE",
            Self::VatTransitionEntrySettled(_) => "VAT_TRANSITION_ENTRY_SETTLED",
            Self::VatStatusToConfirm(_) => "VAT_STATUS_TO_CONFIRM",
            Self::VatTransitionEntryOwnDate => "VAT_TRANSITION_ENTRY",
            Self::VatTransitionAccountWithoutRole { .. } => "VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT",
            Self::VatTransitionPeriodFiled { .. } => "VAT_PERIOD_FILED",
            // ⚠️ Le code EXPOSÉ est celui du `ReversalBlocker` (huit valeurs) ;
            // celui-ci n'est que le repli générique du mapping structuré.
            Self::EntryNotReversable { .. } => "ENTRY_NOT_REVERSABLE",
            Self::ReversalAccountsArchived(_) => "ACCOUNT_ARCHIVED",
            Self::CreditNoteAccountsArchived(_) => "ACCOUNT_ARCHIVED",
            Self::SettlementCounterpartyIsClaimAccount { .. } => {
                "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT"
            }
            Self::BankAccountLedgerIsClaimAccount { .. } => "BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT",
            Self::ClaimAccountLinkedToBankAccount { .. } => "CLAIM_ACCOUNT_LINKED_TO_BANK_ACCOUNT",
            Self::InvoiceNotUnvalidatable { blocker, .. } => blocker.code(),
            Self::SettlementNotCancellable { blocker } => blocker.code(),
            Self::ReconciliationNotCancellable { blocker } => blocker.code(),
            Self::ReconciliationCancelChanged { .. } => "RECONCILIATION_CANCEL_CHANGED",
            Self::SupplierInvoiceNotCancellable { blocker } => blocker.code(),
            Self::InvoiceNumberFiscalYearMismatch => "INVOICE_NUMBER_FISCAL_YEAR_MISMATCH",
            Self::InvoiceMustBeUnvalidatedFirst => "INVOICE_MUST_BE_UNVALIDATED_FIRST",
            Self::SupplierInvoiceMustBeUnvalidatedFirst => {
                "SUPPLIER_INVOICE_MUST_BE_UNVALIDATED_FIRST"
            }
            Self::SupplierInvoiceHasPaymentBatchHistory { .. } => {
                "SUPPLIER_INVOICE_HAS_PAYMENT_BATCH_HISTORY"
            }
            Self::SupplierInvoiceNotUnvalidatable { blocker, .. } => blocker.code(),
            Self::SupplierInvoiceDuplicate { .. } => {
                crate::repositories::supplier_invoices::DuplicateRule::SameNumberSameYear
                    .error_code()
            }
            Self::SupplierInvoiceProbableDuplicate { .. } => {
                crate::repositories::supplier_invoices::DuplicateRule::SameDateSameTotal
                    .error_code()
            }
            Self::JournalEntryProbableDuplicate { .. } => "JOURNAL_ENTRY_PROBABLE_DUPLICATE",
            Self::EntryIsReversed => "ENTRY_IS_REVERSED",
            // ⚠️ Repli générique, comme `EntryNotReversable` : le code EXPOSÉ
            // vient du mappage `kesh-api`, qui rend `guard.code()`.
            Self::EntryNotModifiable(_) => "ENTRY_NOT_MODIFIABLE",
            Self::PeriodLocked { .. } => "PERIOD_LOCKED",
            Self::AccountFrozen { .. } => "ACCOUNT_FROZEN",
            Self::VatReturnFrozen { .. } => "VAT_RETURN_FROZEN",
            Self::VatPeriodFiled { .. } => "VAT_PERIOD_FILED",
            Self::VatRateFrozen { .. } => "VAT_RATE_FROZEN",
            Self::ProjectReassignmentClosedPeriod(_) => "PROJECT_REASSIGNMENT_CLOSED_PERIOD",
            Self::ProjectReassignmentClosedPeriodAdminOnly(_) => {
                "PROJECT_REASSIGNMENT_CLOSED_PERIOD_ADMIN_ONLY"
            }
            Self::LineAttributesClosedPeriod(_) => "LINE_ATTRIBUTES_CLOSED_PERIOD",
            Self::LineAttributesClosedPeriodAdminOnly(_) => {
                "LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY"
            }
            // Code interne (C-82-2a-p6-2) : la route unitaire rend
            // `400 VALIDATION_ERROR` ; le lot du recodage le rend tel quel.
            Self::LineAttributesUnknownLine { .. } => "LINE_ATTRIBUTES_UNKNOWN_LINE",
            Self::ProjectReassignmentGroupedSettlement { .. } => {
                "PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT"
            }
            Self::ContactClientHasInvoices { .. } => "CONTACT_CLIENT_HAS_INVOICES",
            Self::ContactClientNumberTaken { .. } => "CLIENT_NUMBER_ALREADY_EXISTS",
            Self::LetteringTooFewLines => "LETTERING_TOO_FEW_LINES",
            Self::LetteringTooManyLines { .. } => "LETTERING_TOO_MANY_LINES",
            Self::LetteringAccountsDiffer => "LETTERING_ACCOUNTS_DIFFER",
            Self::LetteringAccountNotLetterable => "LETTERING_ACCOUNT_NOT_LETTERABLE",
            Self::LetteringAllLinesInClosedPeriods => "LETTERING_ALL_LINES_IN_CLOSED_PERIODS",
            Self::LetteringLineOwnedByDocument { .. } => "LETTERING_LINE_OWNED_BY_DOCUMENT",
            Self::LetteringLineAlreadyLettered { .. } => "LETTERING_LINE_ALREADY_LETTERED",
            Self::LetteringUnbalanced { .. } => "LETTERING_UNBALANCED",
            Self::LetteringIsDocument => "LETTERING_IS_DOCUMENT",
            Self::LetteringConcurrentChange => "LETTERING_CONCURRENT_CHANGE",
            Self::LetteringProposalsTooManyLines { .. } => "LETTERING_PROPOSALS_TOO_MANY_LINES",
            Self::FiscalYearInvalid => "FISCAL_YEAR_INVALID",
            Self::OpeningComplementRefused { reason, .. } => reason.code(),
            Self::ConfigurationRequired(_) => "CONFIGURATION_REQUIRED",
            Self::BankAccountClosed { .. } => "BANK_ACCOUNT_CLOSED",
            Self::PaymentBatchAccountHasNoIban { .. } => "PAYMENT_BATCH_ACCOUNT_HAS_NO_IBAN",
            Self::PaymentBatchAccountNotSwiss { .. } => "PAYMENT_BATCH_ACCOUNT_NOT_SWISS",
            Self::PaymentBatchAccountIsQrIban { .. } => "PAYMENT_BATCH_ACCOUNT_IS_QR_IBAN",
            Self::PaymentBatchFileDownloaded { .. } => "PAYMENT_BATCH_FILE_DOWNLOADED",
            Self::PaymentBatchFileNotDownloaded { .. } => "PAYMENT_BATCH_FILE_NOT_DOWNLOADED",
            Self::PaymentBatchCancelled { .. } => "PAYMENT_BATCH_CANCELLED",
            Self::PaymentBatchFilePartlyReleased { .. } => "PAYMENT_BATCH_FILE_PARTLY_RELEASED",
            Self::PaymentBatchCompanyNameTooLong { .. } => "PAYMENT_BATCH_COMPANY_NAME_TOO_LONG",
            Self::PaymentBatchCreditorNameTooLong { .. } => "PAYMENT_BATCH_CREDITOR_NAME_TOO_LONG",
            Self::PaymentBatchItemNotReleasable { .. } => "PAYMENT_BATCH_ITEM_NOT_RELEASABLE",
            Self::ConnectionUnavailable(_) => "CONNECTION_UNAVAILABLE",
            Self::InvalidInput(_) => "INVALID_INPUT",
            Self::Invariant(_) => "INVARIANT_VIOLATION",
            Self::DataLengthOrRange(_) => "DATA_LENGTH_OR_RANGE",
            Self::Sqlx(_) => "DATABASE_ERROR",
        }
    }
}

/// Convertit une `sqlx::Error` en `DbError` en détectant les violations de
/// contraintes via les codes d'erreur numériques MariaDB/MySQL (stables et
/// locale-indépendants).
///
/// Codes détectés :
/// - **1062** : `ER_DUP_ENTRY` — contrainte unique
/// - **1451/1452** : violations de clé étrangère
/// - **4025** : `ER_CONSTRAINT_FAILED` (MariaDB 10.2+)
/// - **3819** : `ER_CHECK_CONSTRAINT_VIOLATED` (MySQL 8.0.16+, fallback)
/// - **1406** : `ER_DATA_TOO_LONG` — donnée trop longue pour la colonne (D2 12-5c)
/// - **1264** : `ER_WARN_DATA_OUT_OF_RANGE` — valeur hors plage du type (D2 12-5c)
///
/// Les erreurs de connexion (pool timeout, pool closed, IO) sont mappées
/// vers `DbError::ConnectionUnavailable` pour permettre un retry côté API.
pub fn map_db_error(err: sqlx::Error) -> DbError {
    // Erreurs de connexion / pool — retry-able
    match &err {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed => {
            return DbError::ConnectionUnavailable(err.to_string());
        }
        sqlx::Error::Io(io_err) => {
            return DbError::ConnectionUnavailable(io_err.to_string());
        }
        sqlx::Error::RowNotFound => {
            return DbError::NotFound;
        }
        _ => {}
    }

    if let Some(db_err) = err.as_database_error()
        && let Some(my_err) = db_err.try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>()
    {
        match my_err.number() {
            1062 => return DbError::UniqueConstraintViolation(my_err.message().to_string()),
            1451 | 1452 => {
                return DbError::ForeignKeyViolation(my_err.message().to_string());
            }
            4025 | 3819 => {
                return DbError::CheckConstraintViolation(my_err.message().to_string());
            }
            // Story 12-5c (D2) : donnée trop longue / hors plage à l'INSERT
            // staging d'un QR tiers non conforme → variante typée pour un
            // échec par-fichier propre (vs 500 global) côté ingestion 12-5c.
            1406 | 1264 => {
                return DbError::DataLengthOrRange(my_err.message().to_string());
            }
            _ => {}
        }
    }
    DbError::Sqlx(err)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn acc(id: i64, number: &str) -> NonPostableAccount {
        NonPostableAccount {
            account_id: id,
            account_number: number.to_string(),
        }
    }

    fn wrong(id: i64, number: &str, setting: DesignatedSetting) -> WrongTypeDesignatedAccount {
        WrongTypeDesignatedAccount {
            account_id: id,
            account_number: number.to_string(),
            setting,
            expected_type: AccountType::Asset,
            actual_type: AccountType::Liability,
            role: None,
        }
    }

    /// #1059 — le contrat de [`WrongTypeDesignatedAccounts::new`] : tri par
    /// numéro (ordre lexicographique de la chaîne), puis identifiant, puis
    /// réglage, et dédoublonnage par `(identifiant, réglage)`.
    ///
    /// Le test fixe le contrat de la **fonction**, non celui de ses appelants :
    /// `check_written` pousse une entrée par rôle, si bien qu'aucun appelant
    /// d'aujourd'hui ne lui donne de doublon exact (le constat de l'issue reste
    /// vrai à leur niveau). Les entrées, désordonnées, portent chacune un cas
    /// qu'une mutation seule ferait rougir (le tri est stable : sans un
    /// critère, l'ordre d'entrée reste) :
    /// (i) `"9"` et `"10"` — un tri numérique mettrait `"9"` d'abord ;
    /// (ii) le compte 3 désigné pour deux réglages, donnés dans l'ordre inverse
    /// de [`DesignatedSetting`] — présent deux fois, `Receivable` d'abord ;
    /// (iii) un doublon exact `(4, Payable)` — retiré ;
    /// (iv) deux identifiants sous le même numéro et le **même** réglage,
    /// donnés dans l'ordre décroissant — rendus dans l'ordre croissant.
    #[test]
    fn wrong_type_designated_accounts_sorted_then_deduped_by_id_and_setting() {
        use DesignatedSetting::{Payable, Receivable, VatRecoverable};
        let list = WrongTypeDesignatedAccounts::new([
            wrong(6, "4000", Payable),
            wrong(3, "2000", VatRecoverable),
            wrong(1, "9", Receivable),
            wrong(4, "3000", Payable),
            wrong(5, "4000", Payable),
            wrong(2, "10", Receivable),
            wrong(3, "2000", Receivable),
            wrong(4, "3000", Payable), // doublon exact
        ]);
        let rendu: Vec<(i64, &str, DesignatedSetting)> = list
            .iter()
            .map(|a| (a.account_id, a.account_number.as_str(), a.setting))
            .collect();
        assert_eq!(
            rendu,
            vec![
                (2, "10", Receivable),
                (3, "2000", Receivable),
                (3, "2000", VatRecoverable),
                (4, "3000", Payable),
                (5, "4000", Payable),
                (6, "4000", Payable),
                (1, "9", Receivable),
            ]
        );
    }

    /// Story 15-5a (C17, C31) — ordre lexicographique du numéro, puis
    /// identifiant ; dédoublonnage par identifiant.
    #[test]
    fn non_postable_accounts_sorted_lexicographically_then_by_id_and_deduped() {
        let list = NonPostableAccounts::new([
            acc(4, "2000"),
            acc(3, "1010"),
            acc(2, "10000"),
            acc(1, "1000"),
            acc(3, "1010"), // doublon
        ]);
        assert_eq!(list.numbers(), vec!["1000", "10000", "1010", "2000"]);
        assert_eq!(list.len(), 4);

        // Numéro égal (deux sociétés ne se mélangent jamais, mais l'ordre doit
        // rester total) : départage par identifiant.
        let tie = NonPostableAccounts::new([acc(9, "1000"), acc(5, "1000")]);
        let ids: Vec<i64> = tie.iter().map(|a| a.account_id).collect();
        assert_eq!(ids, vec![5, 9]);
    }

    /// Story 15-5a (C29) — `details()` rend exactement la forme du jumeau
    /// `ACCOUNT_ARCHIVED`, dans l'ordre de la liste.
    #[test]
    fn non_postable_accounts_details_shape() {
        let list = NonPostableAccounts::new([acc(7, "2000"), acc(3, "1000")]);
        assert_eq!(
            list.details(),
            serde_json::json!({
                "rejected": [
                    { "accountId": 3, "accountNumber": "1000" },
                    { "accountId": 7, "accountNumber": "2000" },
                ]
            })
        );
    }

    /// Story 15-5a (C17) — précondition « non vide ».
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "liste des comptes refusés est vide")]
    fn non_postable_accounts_empty_panics_in_debug() {
        let _ = NonPostableAccounts::new(std::iter::empty());
    }

    #[test]
    fn accounts_not_postable_error_code() {
        let err = DbError::accounts_not_postable([acc(1, "1000")]);
        assert_eq!(err.error_code(), "ACCOUNT_NOT_POSTABLE");
    }

    /// Story 15-6b (#474) — un code pour les quatre rôles.
    #[test]
    fn settlement_counterparty_is_claim_account_error_code() {
        for role in [
            SettlementAccountRole::Counterparty,
            SettlementAccountRole::Rounding,
            SettlementAccountRole::WriteOffNature,
            // Story 87-2a (AC-10) : recréé.
            SettlementAccountRole::VatPayable,
        ] {
            let err = DbError::SettlementCounterpartyIsClaimAccount {
                account_id: 1,
                account_number: Some("1100".into()),
                claim: ClaimSide::Receivable,
                role,
                batch: None,
            };
            assert_eq!(err.error_code(), "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT");
        }
    }

    /// Story 15-6c (#474) — les deux refus de configuration, un code chacun.
    #[test]
    fn configuration_claim_refusals_error_codes() {
        let ledger = DbError::BankAccountLedgerIsClaimAccount {
            account_id: 1,
            account_number: Some("1100".into()),
            claim: ClaimSide::Receivable,
        };
        assert_eq!(ledger.error_code(), "BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT");
        let linked = DbError::ClaimAccountLinkedToBankAccount {
            account_id: 1,
            account_number: None,
            claim: ClaimSide::Payable,
            bank_account_id: 7,
            bank_label: "UBS".into(),
        };
        assert_eq!(linked.error_code(), "CLAIM_ACCOUNT_LINKED_TO_BANK_ACCOUNT");
    }

    /// Story 15-6b — les discriminants machine de `details.claim` et `details.role`.
    #[test]
    fn claim_side_and_role_discriminants() {
        assert_eq!(ClaimSide::Receivable.as_str(), "receivable");
        assert_eq!(ClaimSide::Payable.as_str(), "payable");
        assert_eq!(SettlementAccountRole::Counterparty.as_str(), "counterparty");
        assert_eq!(SettlementAccountRole::Rounding.as_str(), "rounding");
        assert_eq!(
            SettlementAccountRole::WriteOffNature.as_str(),
            "write_off_nature"
        );
        // Story 87-2a (AC-10) — le rôle de la TVA due d'un transfert, recréé.
        assert_eq!(SettlementAccountRole::VatPayable.as_str(), "vat_payable");
        // Story 87-2b (AC-7) — l'impôt préalable du transfert fournisseur.
        assert_eq!(
            SettlementAccountRole::VatRecoverable.as_str(),
            "vat_recoverable"
        );
    }

    /// Story 87-2a (AC-12) — le refus d'un différé de TVA incohérent.
    #[test]
    fn vat_deferred_balance_inconsistent_error_code() {
        let err = DbError::VatDeferredBalanceInconsistent {
            piece: crate::repositories::vat_transfert::PieceRef::Invoice(4),
            vat_code_id: 7,
            vat_code: "VN".into(),
            tax_remaining: rust_decimal::Decimal::ONE,
            base_remaining: rust_decimal::Decimal::ZERO,
            reason: "tax_without_base",
        };
        assert_eq!(err.error_code(), "VAT_DEFERRED_BALANCE_INCONSISTENT");
    }

    /// Story 35-1, revue P1 (B2) — `into_number_duplicate` ne convertit que la
    /// violation qui porte SUR la contrainte nommée (`for key '…'`), jamais celle
    /// dont la seule VALEUR dupliquée contiendrait ce nom.
    #[test]
    fn into_number_duplicate_converts_only_the_named_key() {
        let convert = |message: &str| {
            DbError::UniqueConstraintViolation(message.to_string()).into_number_duplicate(
                "uq_credit_notes_number",
                NumberedDocument::CreditNote,
                "AV-{YEAR}",
                "Exercice 2026",
                "AV-2026",
            )
        };
        assert!(matches!(
            convert("Duplicate entry '1-AV-2026' for key 'uq_credit_notes_number'"),
            DbError::NumberFormatUnrenderable {
                document: NumberedDocument::CreditNote,
                cause: NumberFormatCause::Duplicate,
                number: Some(n),
                ..
            } if n == "AV-2026"
        ));
        // La forme qualifiée par la table (MySQL 8) est reconnue aussi.
        assert!(matches!(
            convert("Duplicate entry '1-AV-2026' for key 'credit_notes.uq_credit_notes_number'"),
            DbError::NumberFormatUnrenderable { .. }
        ));
        // Une autre contrainte, même si la valeur dupliquée cite le nom : inchangée.
        assert!(matches!(
            convert("Duplicate entry 'uq_credit_notes_number' for key 'uq_credit_notes_invoice'"),
            DbError::UniqueConstraintViolation(_)
        ));
        // Une autre erreur : inchangée.
        assert!(matches!(
            DbError::NotFound.into_number_duplicate(
                "uq_credit_notes_number",
                NumberedDocument::CreditNote,
                "AV-{YEAR}",
                "Exercice 2026",
                "AV-2026",
            ),
            DbError::NotFound
        ));
    }

    /// Story 35-1, revue P1 (E5) — la cause de chaque erreur de `render` ;
    /// `InvalidSeq` reste un invariant (500).
    #[test]
    fn render_errors_map_to_their_cause() {
        use kesh_core::invoice_format::FormatError as F;
        let cas = [
            (F::RenderedTooLong(65), Some(NumberFormatCause::TooLong)),
            (
                F::FiscalYearNameBrace('{'),
                Some(NumberFormatCause::BraceInFiscalYearName),
            ),
            (F::UnmatchedBrace, Some(NumberFormatCause::InvalidFormat)),
            (
                F::IllegalCharacter('!'),
                Some(NumberFormatCause::InvalidFormat),
            ),
            (
                F::UnknownPlaceholder("X".into()),
                Some(NumberFormatCause::InvalidFormat),
            ),
            (
                F::InvalidSeqPadding(0),
                Some(NumberFormatCause::InvalidFormat),
            ),
            (F::NoSeq, Some(NumberFormatCause::InvalidFormat)),
            (F::InvalidSeq(0), None),
        ];
        for (erreur, attendu) in cas {
            assert_eq!(
                NumberFormatCause::from_render_error(&erreur),
                attendu,
                "{erreur:?}"
            );
        }
        assert!(matches!(
            DbError::number_render_failed(
                NumberedDocument::Invoice,
                &F::InvalidSeq(0),
                "F-{SEQ}",
                "2026"
            ),
            DbError::Invariant(_)
        ));
        assert!(matches!(
            DbError::number_render_failed(
                NumberedDocument::Invoice,
                &F::UnmatchedBrace,
                "F-}{SEQ}",
                "2026"
            ),
            DbError::NumberFormatUnrenderable {
                cause: NumberFormatCause::InvalidFormat,
                ..
            }
        ));
    }
}
