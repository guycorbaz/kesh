//! Plan comptable suisse — chargement et validation.
//!
//! Ce module charge les plans comptables standards suisses (PME, Association,
//! Indépendant) depuis des fichiers JSON embarqués dans le binaire via
//! `include_str!()`. Il fournit les types et la validation nécessaires
//! pour alimenter la table `accounts` en DB.

use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use crate::errors::CoreError;

/// Type de compte comptable selon la norme suisse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum AccountType {
    Asset,
    Liability,
    Revenue,
    Expense,
}

impl AccountType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Asset => "Asset",
            Self::Liability => "Liability",
            Self::Revenue => "Revenue",
            Self::Expense => "Expense",
        }
    }

    /// Les quatre types, dans l'ordre de déclaration.
    pub const ALL: [AccountType; 4] = [Self::Asset, Self::Liability, Self::Revenue, Self::Expense];
}

/// Lecture **à l'octet** de la valeur stockée (`Asset`, `Liability`, `Revenue`,
/// `Expense`) — Story tva1-4b : les contrôles de TVA lisent le type d'un compte
/// en texte, sans conversion depuis le type de `kesh-db`.
impl std::str::FromStr for AccountType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .find(|t| t.as_str() == s)
            .copied()
            .ok_or_else(|| format!("AccountType inconnu : {s}"))
    }
}

/// Rôle métier explicite d'un compte (Story 14-3a).
///
/// Le rôle dit **à quoi sert** un compte, indépendamment de son numéro : le plan
/// comptable suisse est un usage, pas une obligation légale, et l'utilisateur
/// peut renuméroter ses comptes. Aucune logique applicative ne doit déduire un
/// rôle d'un numéro.
///
/// # Duplication assumée avec `kesh-db`
///
/// Cet enum existe **en double** : ici (`Deserialize` seul, pour les plans JSON)
/// et dans `kesh_db::entities::account::AccountRole` (avec les impls `sqlx`).
/// Ce n'est **pas** une négligence : `sqlx` n'est une dépendance que de
/// `kesh-db`, et l'orphan rule Rust interdit d'implémenter `Type<MySql>` sur un
/// type de `kesh-core` depuis `kesh-db` (`error[E0117]`) ; l'inverse créerait un
/// cycle Cargo. `AccountType` est dupliqué pour exactement la même raison.
/// Le garde-fou est le test de cohérence, pas la fusion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum AccountRole {
    /// Créances clients (débiteurs).
    Receivable,
    /// Produit par défaut de facturation.
    DefaultRevenue,
    /// Dettes fournisseurs (créanciers).
    Payable,
    /// Impôt préalable (TVA récupérable).
    VatRecoverable,
    /// TVA due.
    VatPayable,
    /// Décompte TVA.
    VatSettlement,
    /// Capital (social / de l'exploitant / de l'association).
    EquityCapital,
    /// Autres fonds propres : réserves, fonds affectés ou libres, prélèvements
    /// et apports privés. Intitulé volontairement **neutre** — les numéros
    /// 2850/2860 désignent des « fonds » en association mais des mouvements de
    /// capital de l'exploitant chez l'indépendant. La sémantique fine est
    /// portée par le nom du compte, pas par le rôle.
    EquityOther,
    /// Bénéfice / perte reporté.
    RetainedEarnings,
    /// Résultat de l'exercice.
    CurrentYearResult,
    /// TVA due sur créances ouvertes (mode « contre-prestations reçues »,
    /// Story tva1-4a ; employé en TVA-7). Non singleton.
    VatPayableDeferred,
    /// Impôt préalable sur dettes ouvertes (mode « contre-prestations reçues »,
    /// Story tva1-4a ; employé en TVA-7). Non singleton.
    VatRecoverableDeferred,
    /// TVA due à l'étranger (Story 81-1c, note sur la TVA étrangère, TVA-1.4).
    /// Non singleton ; compte de TVA (jamais de code par défaut).
    ForeignVatPayable,
    /// TVA récupérable à l'étranger (Story 81-1c, TVA-1.4). Non singleton ;
    /// compte de TVA (jamais de code par défaut).
    ForeignVatRecoverable,
}

impl AccountRole {
    /// Les 14 rôles, dans l'ordre de déclaration (source du test de cohérence).
    pub const ALL: [AccountRole; 14] = [
        Self::Receivable,
        Self::DefaultRevenue,
        Self::Payable,
        Self::VatRecoverable,
        Self::VatPayable,
        Self::VatSettlement,
        Self::EquityCapital,
        Self::EquityOther,
        Self::RetainedEarnings,
        Self::CurrentYearResult,
        Self::VatPayableDeferred,
        Self::VatRecoverableDeferred,
        Self::ForeignVatPayable,
        Self::ForeignVatRecoverable,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Receivable => "Receivable",
            Self::DefaultRevenue => "DefaultRevenue",
            Self::Payable => "Payable",
            Self::VatRecoverable => "VatRecoverable",
            Self::VatPayable => "VatPayable",
            Self::VatSettlement => "VatSettlement",
            Self::EquityCapital => "EquityCapital",
            Self::EquityOther => "EquityOther",
            Self::RetainedEarnings => "RetainedEarnings",
            Self::CurrentYearResult => "CurrentYearResult",
            Self::VatPayableDeferred => "VatPayableDeferred",
            Self::VatRecoverableDeferred => "VatRecoverableDeferred",
            Self::ForeignVatPayable => "ForeignVatPayable",
            Self::ForeignVatRecoverable => "ForeignVatRecoverable",
        }
    }

    /// `true` si au plus **un compte actif** par société peut porter ce rôle.
    ///
    /// # ⚠️ Liste synchronisée à TROIS endroits
    ///
    /// 1. le `CASE WHEN active AND role IN (…)` de la colonne générée
    ///    `accounts.singleton_role` (migration `20260722000001_accounts_role_postable.sql`) ;
    /// 2. `kesh_db::entities::account::AccountRole::is_singleton()` ;
    /// 3. **ici** — nécessaire car [`validate_chart`] est privé à ce crate et
    ///    `kesh-core` ne peut pas atteindre `kesh-db`.
    ///
    /// Toute modification doit toucher les trois. Le test
    /// `singleton_list_matches_sql_generation_expression` (crate `kesh-db`)
    /// compare la liste Rust à l'expression SQL réellement en base.
    pub fn is_singleton(&self) -> bool {
        match self {
            Self::Receivable
            | Self::DefaultRevenue
            | Self::Payable
            | Self::VatRecoverable
            | Self::VatPayable
            | Self::VatSettlement
            | Self::RetainedEarnings
            | Self::CurrentYearResult => true,
            // Multi-valués : une société a couramment plusieurs comptes de
            // capital ou de fonds propres divers (2800 + 2850 + 2860).
            Self::EquityCapital | Self::EquityOther => false,
            // Rôles différés (Story tva1-4a, question Q-4-3) : non singletons
            // dès leur déclaration — en faire des singletons plus tard serait
            // un `MODIFY COLUMN` de `singleton_role` (P3).
            Self::VatPayableDeferred | Self::VatRecoverableDeferred => false,
            // Rôles de TVA étrangère (Story 81-1c) : non singletons, pour la
            // même raison (et une société peut tenir un compte par pays).
            Self::ForeignVatPayable | Self::ForeignVatRecoverable => false,
        }
    }

    /// `true` pour un rôle de compte de TVA : due, récupérable, leurs variantes
    /// différées et la TVA étrangère due et récupérable (les six). Un tel compte
    /// ne porte jamais de code TVA par défaut (conception § 1.2).
    ///
    /// **La seule liste de `kesh-core`** (Story 82-3a, AC-2) : les contrôles de
    /// ligne (`vat_lines`) l'appellent. Sa jumelle est
    /// `kesh_db::entities::account::AccountRole::is_vat_account` ; le test
    /// `is_vat_account_identique_dans_les_deux_enums` (crate `kesh-db`) compare
    /// les quatorze rôles des deux enums.
    pub fn is_vat_account(&self) -> bool {
        matches!(
            self,
            Self::VatPayable
                | Self::VatRecoverable
                | Self::VatPayableDeferred
                | Self::VatRecoverableDeferred
                | Self::ForeignVatPayable
                | Self::ForeignVatRecoverable
        )
    }

    /// `true` si `account_type` (PascalCase : `"Asset"`, `"Liability"`,
    /// `"Revenue"`, `"Expense"`) peut porter ce rôle.
    ///
    /// # Contrainte volontairement minimale — code review 14-3a, décision D1
    ///
    /// On ne valide que la frontière **bilan / résultat**, jamais le côté du
    /// bilan :
    ///
    /// - `DefaultRevenue` est le seul rôle d'un compte de **résultat**, et c'est
    ///   forcément un produit ;
    /// - les 13 autres sont des postes de **bilan** — `Asset` ou `Liability`, au
    ///   choix de l'utilisateur.
    ///
    /// Refuser un côté précis serait retomber dans le travers que la Story
    /// 14-3a corrige : encoder *une* lecture du plan suisse. Contre-exemple
    /// concret — l'impôt préalable (`VatRecoverable`, 1171) est un **actif**
    /// alors que la TVA due (`VatPayable`, 2200) est un **passif** ; une table
    /// « rôles TVA → passif » serait fausse dès le premier compte. Ce qui reste
    /// interdit est ce qui est indiscutablement faux : un rôle de bilan posé sur
    /// un compte de charge ou de produit, qui ferait générer à la Story 14-3b
    /// des écritures du mauvais côté.
    ///
    /// Un `account_type` inconnu retourne `false` — mieux vaut refuser une
    /// valeur qu'on ne sait pas juger que l'accepter par défaut.
    pub fn accepts_account_type(&self, account_type: &str) -> bool {
        match self {
            Self::DefaultRevenue => account_type == "Revenue",
            _ => matches!(account_type, "Asset" | "Liability"),
        }
    }
}

impl std::str::FromStr for AccountRole {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .find(|r| r.as_str() == s)
            .copied()
            .ok_or_else(|| format!("AccountRole inconnu : {s}"))
    }
}

/// Nature d'un **écart soldé** sur une facture (Story 25-4-d1, #384) : ce qui
/// reste dû et que le comptable choisit d'abandonner, en l'imputant au compte
/// de la nature.
///
/// Comme le compte de différences d'arrondi, c'est un **marqueur de plan** et
/// non un rôle de compte : le plan désigne l'entrée par défaut, la société la
/// règle dans ses paramètres. Le reste d'arrondi n'est pas une nature de ce
/// type — il a déjà son marqueur, `roundingDifference`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WriteOffNature {
    /// Escompte accordé au client.
    Discount,
    /// Frais bancaires retenus par la banque du client.
    BankFees,
    /// Perte sur débiteur.
    BadDebt,
}

impl WriteOffNature {
    /// Toutes les natures, dans l'ordre d'affichage.
    pub const ALL: [Self; 3] = [Self::Discount, Self::BankFees, Self::BadDebt];

    /// La graphie JSON du marqueur.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Discount => "discount",
            Self::BankFees => "bankFees",
            Self::BadDebt => "badDebt",
        }
    }

    /// Le libellé du compte dans les messages de validation du plan.
    fn account_label(&self) -> DesignatedAccountLabel {
        match self {
            Self::Discount => DesignatedAccountLabel {
                singular: "compte d'escompte",
                plural: "comptes d'escompte",
            },
            Self::BankFees => DesignatedAccountLabel {
                singular: "compte de frais bancaires",
                plural: "comptes de frais bancaires",
            },
            Self::BadDebt => DesignatedAccountLabel {
                singular: "compte de pertes sur créances",
                plural: "comptes de pertes sur créances",
            },
        }
    }
}

/// Indication de **code TVA par défaut** d'une entrée du plan livré (Story
/// 82-3a, AC-2), clé JSON `vatDefault`.
///
/// Comme `roundingDifference` et `writeOffNature`, c'est une **indication** et
/// non un rôle : elle ne propose rien seule, elle **affine** la règle générique
/// du type (`accounting::vat_defaults::proposer_defaut` : produit → vente au
/// taux normal, charge → impôt préalable sur le matériel, bilan → aucun). Une
/// indication ne sert donc qu'à dire **autre chose** que le type. Elle ne nomme
/// **aucun code** : elle désigne une règle, que `DefautPropose::criteres`
/// traduit en genre, chiffre posé et catégorie — un renommage du jeu ou d'un code
/// ne touche ni les plans ni la règle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IndicationTva {
    /// Immobilisation : impôt préalable sur les investissements (405).
    Investment,
    /// Aucun code (salaires, assurances, amortissements, produits financiers…).
    #[serde(rename = "none")]
    NoVat,
    /// Prestation exclue (230), p. ex. cotisations des membres d'une association.
    Excluded,
    /// Hors champ : subventions (900).
    OutsideSubsidy,
    /// Hors champ : dons (910).
    OutsideDonation,
}

impl IndicationTva {
    /// La graphie JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Investment => "investment",
            Self::NoVat => "none",
            Self::Excluded => "excluded",
            Self::OutsideSubsidy => "outsideSubsidy",
            Self::OutsideDonation => "outsideDonation",
        }
    }
}

/// Libellés d'un compte désigné par marqueur, pour les messages de
/// [`validate_designated_account`].
struct DesignatedAccountLabel {
    singular: &'static str,
    plural: &'static str,
}

/// Le compte de différences d'arrondi : ses messages sont ceux de la Story
/// 25-4-c3-a2, mot pour mot.
const ROUNDING_LABEL: DesignatedAccountLabel = DesignatedAccountLabel {
    singular: "compte de différences d'arrondi",
    plural: "comptes de différences d'arrondi",
};

/// Entrée d'un plan comptable JSON.
///
/// Les noms sont multilingues (clés : `"fr"`, `"de"`, `"it"`, `"en"`).
/// `parent_number` référence le numéro du compte parent dans la hiérarchie.
/// `role` est optionnel : un plan sans annotation reste valide (non-breaking).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartEntry {
    pub number: String,
    pub name: HashMap<String, String>,
    #[serde(rename = "type")]
    pub account_type: AccountType,
    pub parent_number: Option<String>,
    #[serde(default)]
    pub role: Option<AccountRole>,
    /// Postabilité **imposée par le plan**, quand elle ne se déduit ni de la
    /// hiérarchie ni du rôle (Story 24-5).
    ///
    /// `None` — le cas de la quasi-totalité des entrées — laisse
    /// [`is_postable`] décider seule ; un plan sans annotation reste donc
    /// valide et se comporte comme avant (non-breaking, comme `role`).
    ///
    /// ⚠️ Ce champ ne sait que **retirer** la postabilité : `Some(true)` ne
    /// rouvre ni un compte de regroupement ni le résultat de l'exercice.
    #[serde(default)]
    pub postable: Option<bool>,
    /// Marque **l'**entrée qui deviendra le compte de **différences d'arrondi**
    /// d'une société créée depuis ce plan (Story 25-4-c3-a2, #476) : ses réglages
    /// de facturation la désignent d'office (`default_rounding_account_id`).
    ///
    /// Un **marqueur** et non un rôle de compte (arbitrage du 2026-09-30) ni un
    /// numéro dans le code : le numéro — `6940` dans les plans livrés — vit dans
    /// les données. `false` par défaut : un plan sans marqueur reste valide, et ses
    /// sociétés choisiront le compte dans les paramètres.
    #[serde(default)]
    pub rounding_difference: bool,
    /// Marque l'entrée qui deviendra le compte par défaut d'une **nature
    /// d'écart soldé** (Story 25-4-d1, #384) — escompte, frais bancaires, perte
    /// sur débiteur. Même logique que `rounding_difference` : au plus une entrée
    /// par nature, et jamais deux marqueurs sur une même entrée.
    #[serde(default)]
    pub write_off_nature: Option<WriteOffNature>,
    /// Indication de code TVA par défaut (Story 82-3a, [`IndicationTva`]).
    /// **N'est pas** un marqueur exclusif : une entrée qui porte
    /// `writeOffNature` ou `roundingDifference` peut aussi la porter (6900,
    /// 6940). `None` par défaut : la règle du type s'applique.
    #[serde(default)]
    pub vat_default: Option<IndicationTva>,
}

/// Résout le nom d'un compte dans la langue demandée, avec fallback FR.
pub fn resolve_name(entry: &ChartEntry, lang: &str) -> String {
    let key = lang.to_lowercase();
    entry
        .name
        .get(&key)
        .or_else(|| entry.name.get("fr"))
        .cloned()
        .unwrap_or_else(|| entry.number.clone())
}

// Plans comptables embarqués dans le binaire.
const PME_JSON: &str = include_str!("../../assets/charts/pme.json");
const ASSOCIATION_JSON: &str = include_str!("../../assets/charts/association.json");
const INDEPENDANT_JSON: &str = include_str!("../../assets/charts/independant.json");

/// Charge et valide le plan comptable correspondant au type d'organisation.
///
/// `org_type` doit être `"Pme"`, `"Association"` ou `"Independant"` (insensible à la casse).
///
/// # Validation
/// - Tous les numéros de compte sont uniques.
/// - Chaque `parent_number` référence un numéro existant dans le plan.
pub fn load_chart(org_type: &str) -> Result<Vec<ChartEntry>, CoreError> {
    let json = match org_type.to_lowercase().as_str() {
        "pme" => PME_JSON,
        "association" => ASSOCIATION_JSON,
        "independant" => INDEPENDANT_JSON,
        _ => return Err(CoreError::UnknownChartType(org_type.to_string())),
    };

    let entries: Vec<ChartEntry> = serde_json::from_str(json)
        .map_err(|e| CoreError::InvalidChart(format!("JSON parse error: {e}")))?;

    validate_chart(&entries)?;

    Ok(entries)
}

/// Valide l'intégrité du plan comptable.
fn validate_chart(entries: &[ChartEntry]) -> Result<(), CoreError> {
    let mut numbers = HashSet::new();

    // Vérifier l'unicité des numéros
    for entry in entries {
        if !numbers.insert(&entry.number) {
            return Err(CoreError::InvalidChart(format!(
                "numéro de compte dupliqué : {}",
                entry.number
            )));
        }
    }

    // Vérifier que chaque parent_number référence un numéro existant
    for entry in entries {
        if let Some(ref parent) = entry.parent_number
            && !numbers.contains(parent)
        {
            return Err(CoreError::InvalidChart(format!(
                "compte {} référence un parent inexistant : {}",
                entry.number, parent
            )));
        }
    }

    // Story 14-3a : un rôle singleton ne peut être porté que par un compte par
    // société — le détecter dès le JSON évite qu'une faute de frappe dans un
    // plan livré ne se transforme en violation de `uq_accounts_company_singleton_role`
    // au moment du seed, où le diagnostic serait bien plus obscur.
    let mut singletons = HashSet::new();
    for entry in entries {
        if let Some(role) = entry.role
            && role.is_singleton()
            && !singletons.insert(role)
        {
            return Err(CoreError::InvalidChart(format!(
                "rôle singleton dupliqué : {} (compte {})",
                role.as_str(),
                entry.number
            )));
        }
    }

    // Code review 14-3a (D1) : un rôle posé sur un type de compte incompatible
    // — p. ex. `Payable` sur une charge — passerait le seed sans bruit et ferait
    // générer à la Story 14-3b des écritures du mauvais côté du bilan.
    for entry in entries {
        if let Some(role) = entry.role
            && !role.accepts_account_type(entry.account_type.as_str())
        {
            return Err(CoreError::InvalidChart(format!(
                "compte {} : le rôle {} est incompatible avec le type {}",
                entry.number,
                role.as_str(),
                entry.account_type.as_str()
            )));
        }
    }

    // Story 25-4-c3-a2 : le compte de différences d'arrondi — au plus un, de charge
    // ou de produit, imputable. Mêmes conditions que la validation du réglage
    // (`validate_account_of`, `kesh-api`) : un plan livré ne doit pas désigner un
    // compte que les paramètres refuseraient. Story 25-4-d1 : les comptes des
    // natures d'écart soldé suivent les mêmes règles, par le même helper.
    let parents = parent_numbers(entries);
    // Deux marqueurs sur une même entrée en feraient deux réglages distincts
    // pointant le même compte — l'un des deux serait désigné à l'insu de l'autre.
    // Contrôlé AVANT les validations par marqueur : sinon une entrée doublement
    // marquée ET d'un mauvais type recevrait le message de type, qui oriente
    // vers le mauvais correctif (revue de code P1).
    if let Some(entry) = entries
        .iter()
        .find(|e| e.rounding_difference && e.write_off_nature.is_some())
    {
        return Err(CoreError::InvalidChart(format!(
            "compte {} : porte deux marqueurs (différences d'arrondi et {})",
            entry.number,
            entry
                .write_off_nature
                .map(|n| n.as_str())
                .unwrap_or_default()
        )));
    }

    validate_vat_defaults(entries)?;

    validate_designated_account(
        entries.iter().filter(|e| e.rounding_difference),
        &parents,
        &ROUNDING_LABEL,
    )?;
    for nature in WriteOffNature::ALL {
        validate_designated_account(
            entries
                .iter()
                .filter(|e| e.write_off_nature == Some(nature)),
            &parents,
            &nature.account_label(),
        )?;
    }
    Ok(())
}

/// Story 82-3a (AC-2) — les indications `vatDefault` d'un plan : `investment`
/// sur un actif seulement ; `excluded`, `outsideSubsidy`, `outsideDonation` sur
/// un produit seulement ; aucune indication sur un compte de TVA (qui n'a
/// jamais de défaut, `AccountRole::is_vat_account`). `none` est admis partout.
fn validate_vat_defaults(entries: &[ChartEntry]) -> Result<(), CoreError> {
    for entry in entries {
        let Some(indication) = entry.vat_default else {
            continue;
        };
        if let Some(role) = entry.role
            && role.is_vat_account()
        {
            return Err(CoreError::InvalidChart(format!(
                "compte {} : un compte de TVA ({}) ne porte pas d'indication de code TVA ({})",
                entry.number,
                role.as_str(),
                indication.as_str()
            )));
        }
        let attendu = match indication {
            IndicationTva::NoVat => None,
            IndicationTva::Investment => Some(AccountType::Asset),
            IndicationTva::Excluded
            | IndicationTva::OutsideSubsidy
            | IndicationTva::OutsideDonation => Some(AccountType::Revenue),
        };
        if let Some(t) = attendu
            && entry.account_type != t
        {
            return Err(CoreError::InvalidChart(format!(
                "compte {} : l'indication de code TVA {} exige un compte {}, pas {}",
                entry.number,
                indication.as_str(),
                t.as_str(),
                entry.account_type.as_str()
            )));
        }
    }
    Ok(())
}

/// Le numéro de l'entrée marquée compte de **différences d'arrondi** d'un plan,
/// s'il en a une (Story 25-4-c3-a2). `validate_chart` garantit qu'il y en a au
/// plus une ; c'est la seule recherche du marqueur — ne pas la recopier.
pub fn rounding_difference_number(entries: &[ChartEntry]) -> Option<&str> {
    entries
        .iter()
        .find(|e| e.rounding_difference)
        .map(|e| e.number.as_str())
}

/// Le numéro de l'entrée marquée compte de la nature d'écart soldé `nature`,
/// s'il y en a une (Story 25-4-d1). `validate_chart` garantit qu'il y en a au
/// plus une.
pub fn write_off_account_number(entries: &[ChartEntry], nature: WriteOffNature) -> Option<&str> {
    entries
        .iter()
        .find(|e| e.write_off_nature == Some(nature))
        .map(|e| e.number.as_str())
}

/// Valide les entrées portant un même marqueur de compte désigné : au plus une,
/// de charge ou de produit, imputable, sans rôle. Partagé par le compte de
/// différences d'arrondi et les natures d'écart soldé — ne pas le recopier.
fn validate_designated_account<'a>(
    mut marked: impl Iterator<Item = &'a ChartEntry>,
    parents: &HashSet<&str>,
    label: &DesignatedAccountLabel,
) -> Result<(), CoreError> {
    let Some(entry) = marked.next() else {
        return Ok(());
    };
    if let Some(second) = marked.next() {
        return Err(CoreError::InvalidChart(format!(
            "plusieurs {} : {} et {}",
            label.plural, entry.number, second.number
        )));
    }
    if !matches!(
        entry.account_type,
        AccountType::Expense | AccountType::Revenue
    ) {
        return Err(CoreError::InvalidChart(format!(
            "compte {} : le {} doit être une charge ou un produit, pas {}",
            entry.number,
            label.singular,
            entry.account_type.as_str()
        )));
    }
    if !is_postable(entry, parents) {
        return Err(CoreError::InvalidChart(format!(
            "compte {} : le {} doit être imputable",
            entry.number, label.singular
        )));
    }
    // Un compte à rôle est déjà désigné ailleurs (produit par défaut…) : le
    // marquer aussi en ferait silencieusement deux réglages distincts.
    if let Some(role) = entry.role {
        return Err(CoreError::InvalidChart(format!(
            "compte {} : le {} ne peut pas porter de rôle ({})",
            entry.number,
            label.singular,
            role.as_str()
        )));
    }
    Ok(())
}

/// `true` si l'entrée doit être créée **postable**.
///
/// ⚠️ La ligne de résumé disait l'inverse jusqu'à la Story 24-5 — la fonction a
/// toujours rendu `true` pour un compte **imputable**. Corrigé plutôt que laissé,
/// parce qu'un résumé faux se lit plus souvent que le corps qu'il résume.
///
/// **Trois** causes de non-postabilité, toutes **chart-agnostiques** (aucun
/// numéro codé en dur) :
/// 1. l'entrée porte `postable: Some(false)` — le plan l'impose (Story 24-5) ;
/// 2. l'entrée est le parent d'une autre entrée du plan — c'est un compte titre
///    ou de regroupement, on ne poste pas dessus ;
/// 3. l'entrée porte le rôle [`AccountRole::CurrentYearResult`] — en modèle
///    « temps réel virtuel » (Story 14-1), l'application **calcule** le résultat
///    de l'exercice à chaque rendu ; y poster serait un double-comptage garanti.
///
/// ⛔ La première cause ne fait que **retirer** : `Some(true)` ne court-circuite
/// rien et laisse les deux autres s'appliquer. Sans cela, un plan pourrait rouvrir
/// un compte de regroupement ou le résultat de l'exercice, c'est-à-dire défaire
/// depuis une donnée l'invariant que le code tient.
///
/// [`AccountRole::RetainedEarnings`] reste postable : un utilisateur qui migre
/// depuis un autre logiciel doit pouvoir poser son report à nouveau d'ouverture.
/// C'est la ligne de partage avec la cause 1 — un report à nouveau est une
/// **donnée** que l'utilisateur apporte, un bilan d'ouverture un **état** que
/// Kesh dérive.
///
/// Cette fonction est la **contrepartie exacte** des `UPDATE` de backfill des
/// migrations `20260722000001_accounts_role_postable.sql` et
/// `20260909000001_closing_accounts_not_postable.sql` ; l'invariant
/// « seed ≡ backfill » est vérifié par un test dédié dans `kesh-db`.
pub fn is_postable(entry: &ChartEntry, parent_numbers: &HashSet<&str>) -> bool {
    if entry.postable == Some(false) {
        return false;
    }
    if parent_numbers.contains(entry.number.as_str()) {
        return false;
    }
    entry.role != Some(AccountRole::CurrentYearResult)
}

/// Collecte les numéros qui sont parents d'au moins une entrée du plan.
pub fn parent_numbers(entries: &[ChartEntry]) -> HashSet<&str> {
    entries
        .iter()
        .filter_map(|e| e.parent_number.as_deref())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_pme_chart() {
        let chart = load_chart("Pme").unwrap();
        assert!(chart.len() >= 80, "PME chart should have ~80+ accounts");

        // Vérifier un compte connu
        let caisse = chart.iter().find(|e| e.number == "1000").unwrap();
        assert_eq!(caisse.name.get("fr").unwrap(), "Caisse");
        assert_eq!(caisse.name.get("de").unwrap(), "Kasse");
        assert_eq!(caisse.account_type, AccountType::Asset);
        assert_eq!(caisse.parent_number.as_deref(), Some("10"));
    }

    #[test]
    fn load_association_chart() {
        let chart = load_chart("Association").unwrap();
        assert!(
            chart.len() >= 50,
            "Association chart should have ~50+ accounts"
        );

        // Comptes spécifiques aux associations
        let cotisations = chart.iter().find(|e| e.number == "3000").unwrap();
        assert_eq!(
            cotisations.name.get("fr").unwrap(),
            "Cotisations des membres"
        );

        let fonds = chart.iter().find(|e| e.number == "2850").unwrap();
        assert_eq!(fonds.name.get("fr").unwrap(), "Fonds affectés");
    }

    #[test]
    fn load_independant_chart() {
        let chart = load_chart("Independant").unwrap();
        assert!(
            chart.len() >= 50,
            "Independant chart should have ~50+ accounts"
        );

        // Comptes spécifiques aux indépendants
        let capital = chart.iter().find(|e| e.number == "2800").unwrap();
        assert_eq!(capital.name.get("fr").unwrap(), "Capital de l'exploitant");

        let prelevements = chart.iter().find(|e| e.number == "2850").unwrap();
        assert_eq!(prelevements.name.get("fr").unwrap(), "Prélèvements privés");
    }

    #[test]
    fn load_chart_case_insensitive() {
        assert!(load_chart("pme").is_ok());
        assert!(load_chart("PME").is_ok());
        assert!(load_chart("Pme").is_ok());
    }

    #[test]
    fn load_chart_unknown_type() {
        let err = load_chart("unknown").unwrap_err();
        assert_eq!(err.error_code(), "UNKNOWN_CHART_TYPE");
    }

    #[test]
    fn all_charts_have_four_languages() {
        let langs = ["fr", "de", "it", "en"];
        for org_type in &["Pme", "Association", "Independant"] {
            let chart = load_chart(org_type).unwrap();
            for entry in &chart {
                for lang in &langs {
                    assert!(
                        entry.name.contains_key(*lang),
                        "Chart {org_type}, account {} missing language {lang}",
                        entry.number
                    );
                }
            }
        }
    }

    #[test]
    fn all_charts_have_unique_numbers() {
        for org_type in &["Pme", "Association", "Independant"] {
            let chart = load_chart(org_type).unwrap();
            let mut seen = HashSet::new();
            for entry in &chart {
                assert!(
                    seen.insert(&entry.number),
                    "Chart {org_type}: duplicate number {}",
                    entry.number
                );
            }
        }
    }

    #[test]
    fn all_charts_have_valid_parent_references() {
        for org_type in &["Pme", "Association", "Independant"] {
            let chart = load_chart(org_type).unwrap();
            let numbers: HashSet<_> = chart.iter().map(|e| &e.number).collect();
            for entry in &chart {
                if let Some(ref parent) = entry.parent_number {
                    assert!(
                        numbers.contains(parent),
                        "Chart {org_type}: account {} references missing parent {parent}",
                        entry.number
                    );
                }
            }
        }
    }

    #[test]
    fn all_charts_root_accounts_have_no_parent() {
        for org_type in &["Pme", "Association", "Independant"] {
            let chart = load_chart(org_type).unwrap();
            let roots: Vec<_> = chart.iter().filter(|e| e.number.len() == 1).collect();
            assert!(
                !roots.is_empty(),
                "Chart {org_type} should have root accounts"
            );
            for root in &roots {
                assert!(
                    root.parent_number.is_none(),
                    "Chart {org_type}: root account {} should have no parent",
                    root.number
                );
            }
        }
    }

    #[test]
    fn resolve_name_returns_requested_language() {
        let entry = ChartEntry {
            number: "1000".to_string(),
            name: HashMap::from([
                ("fr".to_string(), "Caisse".to_string()),
                ("de".to_string(), "Kasse".to_string()),
            ]),
            account_type: AccountType::Asset,
            parent_number: None,
            role: None,
            postable: None,
            rounding_difference: false,
            write_off_nature: None,
            vat_default: None,
        };
        assert_eq!(resolve_name(&entry, "de"), "Kasse");
        assert_eq!(resolve_name(&entry, "DE"), "Kasse");
    }

    #[test]
    fn resolve_name_falls_back_to_french() {
        let entry = ChartEntry {
            number: "1000".to_string(),
            name: HashMap::from([("fr".to_string(), "Caisse".to_string())]),
            account_type: AccountType::Asset,
            parent_number: None,
            role: None,
            postable: None,
            rounding_difference: false,
            write_off_nature: None,
            vat_default: None,
        };
        assert_eq!(resolve_name(&entry, "de"), "Caisse");
    }

    #[test]
    fn resolve_name_falls_back_to_number() {
        let entry = ChartEntry {
            number: "1000".to_string(),
            name: HashMap::new(),
            account_type: AccountType::Asset,
            parent_number: None,
            role: None,
            postable: None,
            rounding_difference: false,
            write_off_nature: None,
            vat_default: None,
        };
        assert_eq!(resolve_name(&entry, "fr"), "1000");
    }

    #[test]
    fn validate_chart_rejects_duplicate_numbers() {
        let entries = vec![
            ChartEntry {
                number: "1000".to_string(),
                name: HashMap::from([("fr".to_string(), "A".to_string())]),
                account_type: AccountType::Asset,
                parent_number: None,
                role: None,
                postable: None,
                rounding_difference: false,
                write_off_nature: None,
                vat_default: None,
            },
            ChartEntry {
                number: "1000".to_string(),
                name: HashMap::from([("fr".to_string(), "B".to_string())]),
                account_type: AccountType::Asset,
                parent_number: None,
                role: None,
                postable: None,
                rounding_difference: false,
                write_off_nature: None,
                vat_default: None,
            },
        ];
        let err = validate_chart(&entries).unwrap_err();
        assert!(err.to_string().contains("dupliqué"));
    }

    #[test]
    fn validate_chart_rejects_invalid_parent() {
        let entries = vec![ChartEntry {
            number: "1000".to_string(),
            name: HashMap::from([("fr".to_string(), "Caisse".to_string())]),
            account_type: AccountType::Asset,
            parent_number: Some("999".to_string()),
            role: None,
            postable: None,
            rounding_difference: false,
            write_off_nature: None,
            vat_default: None,
        }];
        let err = validate_chart(&entries).unwrap_err();
        assert!(err.to_string().contains("parent inexistant"));
    }

    // =======================================================================
    // Story 14-3a — rôles dans les plans comptables
    // =======================================================================

    #[test]
    fn each_chart_carries_expected_roles() {
        for org in ["Pme", "Association", "Independant"] {
            let chart = load_chart(org).unwrap();
            let with_role: Vec<_> = chart.iter().filter(|e| e.role.is_some()).collect();
            assert!(
                with_role.len() >= 10,
                "{org} : au moins 10 comptes doivent porter un rôle, trouvé {}",
                with_role.len()
            );

            // Les 8 rôles singleton apparaissent EXACTEMENT une fois par plan.
            for role in AccountRole::ALL.iter().filter(|r| r.is_singleton()) {
                let n = chart.iter().filter(|e| e.role == Some(*role)).count();
                assert_eq!(
                    n,
                    1,
                    "{org} : le rôle singleton {} doit apparaître exactement une fois (trouvé {n})",
                    role.as_str()
                );
            }
        }
    }

    #[test]
    fn equity_other_differs_across_charts_but_stays_multi_valued() {
        // PME : 2900 seul. Association/Indépendant : 2850 + 2860. Ensembles
        // disjoints — d'où un backfill unique WHERE number IN ('2900','2850','2860').
        let pme: Vec<&str> = load_chart("Pme")
            .unwrap()
            .iter()
            .filter(|e| e.role == Some(AccountRole::EquityOther))
            .map(|e| e.number.clone().leak() as &str)
            .collect();
        assert_eq!(pme, vec!["2900"]);

        for org in ["Association", "Independant"] {
            let chart = load_chart(org).unwrap();
            let mut nums: Vec<&str> = chart
                .iter()
                .filter(|e| e.role == Some(AccountRole::EquityOther))
                .map(|e| e.number.as_str())
                .collect();
            nums.sort_unstable();
            assert_eq!(nums, vec!["2850", "2860"], "{org}");
        }
        assert!(!AccountRole::EquityOther.is_singleton());
    }

    #[test]
    fn validate_chart_rejects_duplicate_singleton_role() {
        let mk = |number: &str, role: Option<AccountRole>| ChartEntry {
            number: number.into(),
            name: HashMap::from([("fr".to_string(), format!("Compte {number}"))]),
            account_type: AccountType::Asset,
            parent_number: None,
            role,
            postable: None,
            rounding_difference: false,
            write_off_nature: None,
            vat_default: None,
        };

        // Deux comptes portant Receivable (singleton) → rejet.
        let dup = vec![
            mk("1100", Some(AccountRole::Receivable)),
            mk("1101", Some(AccountRole::Receivable)),
        ];
        let err = validate_chart(&dup).expect_err("doublon de rôle singleton attendu");
        assert!(
            format!("{err:?}").contains("Receivable"),
            "le message doit nommer le rôle : {err:?}"
        );

        // Deux comptes EquityOther (multi-valué) → accepté.
        let ok = vec![
            mk("2850", Some(AccountRole::EquityOther)),
            mk("2860", Some(AccountRole::EquityOther)),
        ];
        validate_chart(&ok).expect("EquityOther est multi-valué");
    }

    #[test]
    fn role_accepts_only_the_right_side_of_the_chart() {
        // `DefaultRevenue` est le seul rôle d'un compte de résultat.
        assert!(AccountRole::DefaultRevenue.accepts_account_type("Revenue"));
        assert!(!AccountRole::DefaultRevenue.accepts_account_type("Asset"));
        assert!(!AccountRole::DefaultRevenue.accepts_account_type("Liability"));

        // Les 13 autres sont des postes de bilan, des DEUX côtés : l'impôt
        // préalable est un actif, la TVA due un passif — d'où la contrainte
        // volontairement lâche (D1).
        // Les rôles différés (tva1-4a) et de TVA étrangère (81-1c) en héritent :
        // aucun côté imposé.
        for role in [
            AccountRole::VatPayableDeferred,
            AccountRole::VatRecoverableDeferred,
            AccountRole::ForeignVatPayable,
            AccountRole::ForeignVatRecoverable,
        ] {
            assert!(role.accepts_account_type("Asset") && role.accepts_account_type("Liability"));
            assert!(!role.accepts_account_type("Revenue") && !role.accepts_account_type("Expense"));
        }
        assert!(AccountRole::VatRecoverable.accepts_account_type("Asset"));
        assert!(AccountRole::VatPayable.accepts_account_type("Liability"));
        assert!(AccountRole::Receivable.accepts_account_type("Asset"));
        assert!(AccountRole::EquityCapital.accepts_account_type("Liability"));

        // Mais jamais sur un compte de résultat.
        for role in AccountRole::ALL {
            if role == AccountRole::DefaultRevenue {
                continue;
            }
            assert!(
                !role.accepts_account_type("Expense"),
                "{} ne doit pas être posable sur une charge",
                role.as_str()
            );
            assert!(
                !role.accepts_account_type("Revenue"),
                "{} ne doit pas être posable sur un produit",
                role.as_str()
            );
        }

        // Type inconnu → refus (on ne juge pas ce qu'on ne connaît pas).
        assert!(!AccountRole::Receivable.accepts_account_type("Bogus"));
    }

    #[test]
    fn validate_chart_rejects_role_on_incompatible_type() {
        let entries = vec![ChartEntry {
            number: "6500".into(),
            name: HashMap::from([("fr".to_string(), "Frais admin".to_string())]),
            account_type: AccountType::Expense,
            parent_number: None,
            role: Some(AccountRole::Payable),
            postable: None,
            rounding_difference: false,
            write_off_nature: None,
            vat_default: None,
        }];
        let err = validate_chart(&entries).expect_err("Payable sur une charge doit être rejeté");
        let msg = format!("{err:?}");
        assert!(
            msg.contains("Payable") && msg.contains("Expense"),
            "le message doit nommer le rôle et le type : {msg}"
        );
    }

    #[test]
    fn shipped_charts_have_coherent_role_types() {
        // Les 3 plans livrés doivent passer la contrainte D1 — `load_chart`
        // appelle déjà `validate_chart`, ce test rend l'intention explicite.
        for org in ["Pme", "Association", "Independant"] {
            let chart = load_chart(org).unwrap_or_else(|e| panic!("plan {org} invalide : {e:?}"));
            for entry in &chart {
                if let Some(role) = entry.role {
                    assert!(
                        role.accepts_account_type(entry.account_type.as_str()),
                        "plan {org}, compte {} : rôle {} sur type {}",
                        entry.number,
                        role.as_str(),
                        entry.account_type.as_str()
                    );
                }
            }
        }
    }

    #[test]
    fn chart_without_role_field_still_parses() {
        // Non-breaking : un plan JSON sans `role` reste valide (#[serde(default)]).
        let json = r#"[{"number":"1","name":{"fr":"Actifs"},"type":"Asset","parentNumber":null}]"#;
        let entries: Vec<ChartEntry> = serde_json::from_str(json).unwrap();
        assert_eq!(entries[0].role, None);
    }

    #[test]
    fn postability_is_chart_agnostic() {
        let chart = load_chart("Pme").unwrap();
        let parents = parent_numbers(&chart);

        let by_number = |n: &str| chart.iter().find(|e| e.number == n).unwrap();

        // Comptes titres (ont des enfants) → non-postables, sans référence au numéro.
        assert!(
            !is_postable(by_number("1"), &parents),
            "1 est un compte titre"
        );
        assert!(
            !is_postable(by_number("10"), &parents),
            "10 est un compte titre"
        );
        assert!(
            !is_postable(by_number("28"), &parents),
            "28 est un compte titre"
        );

        // Feuille ordinaire → postable.
        assert!(is_postable(by_number("1000"), &parents));

        // Le compte de résultat est non-postable (l'app le calcule, Story 14-1).
        assert!(!is_postable(by_number("2979"), &parents));

        // Le report à nouveau reste postable (soldes d'ouverture d'un migrant).
        assert!(is_postable(by_number("2970"), &parents));
    }

    #[test]
    fn account_role_from_str_round_trip() {
        for r in AccountRole::ALL {
            assert_eq!(r.as_str().parse::<AccountRole>().unwrap(), r);
        }
        assert!("Bogus".parse::<AccountRole>().is_err());
    }

    /// Story 81-1c (AC-6) — quatorze rôles ; les deux rôles de TVA étrangère,
    /// derniers déclarés, ne sont pas des singletons.
    #[test]
    fn les_roles_de_tva_etrangere() {
        assert_eq!(AccountRole::ALL.len(), 14);
        assert_eq!(
            &AccountRole::ALL[12..],
            &[
                AccountRole::ForeignVatPayable,
                AccountRole::ForeignVatRecoverable
            ]
        );
        for r in [
            AccountRole::ForeignVatPayable,
            AccountRole::ForeignVatRecoverable,
        ] {
            assert!(!r.is_singleton(), "{}", r.as_str());
        }
        assert_eq!(
            "ForeignVatPayable".parse::<AccountRole>(),
            Ok(AccountRole::ForeignVatPayable)
        );
        assert!("foreignVatPayable".parse::<AccountRole>().is_err());
    }

    // =======================================================================
    // Story 24-5 — postabilité imposée par le plan (comptes de clôture)
    // =======================================================================

    /// Entrée de test : feuille, sans rôle, postabilité au choix.
    fn entry_24_5(number: &str, role: Option<AccountRole>, postable: Option<bool>) -> ChartEntry {
        ChartEntry {
            number: number.into(),
            name: HashMap::from([("fr".to_string(), format!("Compte {number}"))]),
            account_type: AccountType::Expense,
            parent_number: None,
            role,
            postable,
            rounding_difference: false,
            write_off_nature: None,
            vat_default: None,
        }
    }

    #[test]
    fn postable_false_retire_la_postabilite_dune_feuille_sans_role() {
        let entry = entry_24_5("9000", None, Some(false));
        let parents = HashSet::new();
        assert!(
            !is_postable(&entry, &parents),
            "`postable: Some(false)` doit retirer la postabilité, y compris \
             sur une feuille qu'aucune autre cause n'atteint"
        );
    }

    #[test]
    fn postable_none_se_comporte_comme_avant() {
        let feuille = entry_24_5("6000", None, None);
        let parents = HashSet::new();
        assert!(
            is_postable(&feuille, &parents),
            "sans annotation, une feuille sans rôle reste postable — c'est ce qui \
             rend le champ non-breaking pour un plan qui ne le porte pas"
        );
    }

    #[test]
    fn postable_true_ne_rouvre_pas_un_compte_de_regroupement() {
        let parent = entry_24_5("90", None, Some(true));
        let parents = HashSet::from(["90"]);
        assert!(
            !is_postable(&parent, &parents),
            "`Some(true)` ne doit RIEN forcer : un compte qui a des enfants reste \
             un compte de regroupement, sans quoi une donnée de plan pourrait \
             défaire l'invariant que le code tient"
        );
    }

    #[test]
    fn postable_true_ne_rouvre_pas_le_resultat_de_lexercice() {
        let entry = entry_24_5("2979", Some(AccountRole::CurrentYearResult), Some(true));
        let parents = HashSet::new();
        assert!(
            !is_postable(&entry, &parents),
            "`Some(true)` ne doit pas rouvrir le compte dont l'application CALCULE \
             le solde — y poster serait un double-comptage garanti (Story 14-1)"
        );
    }

    #[test]
    fn postable_false_et_les_autres_causes_se_cumulent_sans_se_contredire() {
        let parents = HashSet::from(["90"]);
        // Les deux causes à la fois : le résultat est le même, false.
        assert!(!is_postable(&entry_24_5("90", None, Some(false)), &parents));
        assert!(!is_postable(
            &entry_24_5("2979", Some(AccountRole::CurrentYearResult), Some(false)),
            &parents
        ));
    }

    #[test]
    fn un_plan_sans_le_champ_postable_reste_deserialisable() {
        // La forme exacte d'une entrée des plans livrés AVANT la Story 24-5.
        let json =
            r#"[{"number":"1000","name":{"fr":"Caisse"},"type":"Asset","parentNumber":null}]"#;
        let entries: Vec<ChartEntry> =
            serde_json::from_str(json).expect("un plan sans `postable` doit rester valide");
        assert_eq!(entries[0].postable, None);
        assert_eq!(entries[0].role, None);
    }

    #[test]
    fn les_trois_plans_ferment_exactement_les_trois_comptes_de_cloture() {
        for org in ["Pme", "Association", "Independant"] {
            let chart = load_chart(org).unwrap();
            let fermes: Vec<&str> = chart
                .iter()
                .filter(|e| e.postable == Some(false))
                .map(|e| e.number.as_str())
                .collect();
            assert_eq!(
                fermes,
                vec!["9000", "9100", "9200"],
                "plan {org} : exactement les trois comptes de clôture doivent porter \
                 l'annotation — ni `9` ni `90`, qui sont DÉJÀ fermés comme parents"
            );

            // Et la conséquence, qui est ce qui compte vraiment.
            let parents = parent_numbers(&chart);
            for number in ["9", "90", "9000", "9100", "9200"] {
                let entry = chart.iter().find(|e| e.number == number).unwrap();
                assert!(
                    !is_postable(entry, &parents),
                    "plan {org} : le compte {number} ne doit accepter aucune écriture"
                );
            }
        }
    }

    // =======================================================================
    // Story 25-4-c3-a2 — le compte de différences d'arrondi (marqueur de plan)
    // =======================================================================

    /// Chaque plan livré porte **exactement un** compte de différences d'arrondi :
    /// `6940`, une charge imputable, nommée dans les quatre langues.
    #[test]
    fn each_shipped_chart_marks_exactly_one_rounding_account() {
        for org in ["Pme", "Association", "Independant"] {
            let chart = load_chart(org).expect("load_chart");
            let marked: Vec<&ChartEntry> = chart.iter().filter(|e| e.rounding_difference).collect();
            assert_eq!(marked.len(), 1, "{org} : un seul compte marqué");
            let entry = marked[0];
            assert_eq!(entry.number, "6940", "{org}");
            assert_eq!(entry.account_type, AccountType::Expense, "{org}");
            assert!(
                is_postable(entry, &parent_numbers(&chart)),
                "{org} : imputable"
            );
            for lang in ["fr", "de", "it", "en"] {
                assert!(
                    entry.name.get(lang).is_some_and(|n| !n.is_empty()),
                    "{org} : nom {lang} manquant"
                );
            }
            assert_eq!(rounding_difference_number(&chart), Some("6940"), "{org}");
        }
    }

    fn rounding_entry(number: &str, account_type: AccountType) -> ChartEntry {
        ChartEntry {
            account_type,
            rounding_difference: true,
            ..entry_24_5(number, None, None)
        }
    }

    #[test]
    fn validate_chart_rejects_two_rounding_accounts() {
        let entries = vec![
            rounding_entry("6940", AccountType::Expense),
            rounding_entry("6941", AccountType::Expense),
        ];
        let err = validate_chart(&entries).unwrap_err();
        assert!(
            err.to_string()
                .contains("plusieurs comptes de différences d'arrondi"),
            "{err}"
        );
    }

    #[test]
    fn validate_chart_rejects_rounding_account_of_wrong_type() {
        for account_type in [AccountType::Asset, AccountType::Liability] {
            let err = validate_chart(&[rounding_entry("1099", account_type)]).unwrap_err();
            assert!(err.to_string().contains("charge ou un produit"), "{err}");
        }
        // Charge et produit sont acceptés.
        validate_chart(&[rounding_entry("6940", AccountType::Expense)]).expect("charge");
        validate_chart(&[rounding_entry("7940", AccountType::Revenue)]).expect("produit");
    }

    #[test]
    fn validate_chart_rejects_non_postable_rounding_account() {
        // Un compte de regroupement : parent d'une autre entrée.
        let parent = rounding_entry("69", AccountType::Expense);
        let child = ChartEntry {
            parent_number: Some("69".into()),
            ..entry_24_5("6940", None, None)
        };
        let err = validate_chart(&[parent, child]).unwrap_err();
        assert!(err.to_string().contains("imputable"), "{err}");
        // Imposé non imputable par le plan.
        let closed = ChartEntry {
            postable: Some(false),
            ..rounding_entry("6940", AccountType::Expense)
        };
        let err = validate_chart(&[closed]).unwrap_err();
        assert!(err.to_string().contains("imputable"), "{err}");
    }

    #[test]
    fn validate_chart_rejects_rounding_account_with_a_role() {
        let with_role = ChartEntry {
            role: Some(AccountRole::DefaultRevenue),
            ..rounding_entry("3000", AccountType::Revenue)
        };
        let err = validate_chart(&[with_role]).unwrap_err();
        assert!(
            err.to_string().contains("ne peut pas porter de rôle"),
            "{err}"
        );
    }

    #[test]
    fn chart_without_rounding_marker_still_parses() {
        let json = r#"[{"number": "6900", "name": {"fr": "Charges financières"}, "type": "Expense", "parentNumber": null}]"#;
        let entries: Vec<ChartEntry> = serde_json::from_str(json).expect("parse");
        assert!(!entries[0].rounding_difference);
        validate_chart(&entries).expect("valide sans marqueur");
        assert_eq!(rounding_difference_number(&entries), None);
    }

    // =======================================================================
    // Story 25-4-d1 — les comptes des natures d'écart soldé
    // =======================================================================

    /// Fige le contenu des plans livrés : le nombre exact d'entrées et les
    /// comptes que chaque nature désigne. Aucun autre test ne compte les entrées
    /// (seulement des bornes) — sans celui-ci, un compte ajouté ou perdu ne
    /// serait vu par rien.
    #[test]
    fn shipped_charts_have_exact_counts_and_write_off_markers() {
        use WriteOffNature::*;
        for (org, count, expected) in [
            (
                "Pme",
                86,
                [
                    (Discount, Some("3800")),
                    (BankFees, Some("6900")),
                    (BadDebt, Some("3805")),
                ],
            ),
            (
                "Independant",
                86,
                [
                    (Discount, Some("3800")),
                    (BankFees, Some("6900")),
                    (BadDebt, Some("3805")),
                ],
            ),
            // Le 3800 des associations est « Autres produits » : pas d'escompte par défaut.
            (
                "Association",
                83,
                [
                    (Discount, None),
                    (BankFees, Some("6900")),
                    (BadDebt, Some("3805")),
                ],
            ),
        ] {
            let chart = load_chart(org).unwrap();
            assert_eq!(chart.len(), count, "{org}");
            for (nature, number) in expected {
                assert_eq!(
                    write_off_account_number(&chart, nature),
                    number,
                    "{org} {nature:?}"
                );
            }
            let bad_debt = chart.iter().find(|e| e.number == "3805").unwrap();
            assert_eq!(bad_debt.name.get("fr").unwrap(), "Pertes sur créances");
            assert_eq!(bad_debt.name.get("de").unwrap(), "Verluste aus Forderungen");
            assert_eq!(bad_debt.name.get("it").unwrap(), "Perdite su crediti");
            assert_eq!(bad_debt.name.get("en").unwrap(), "Bad debt losses");
            assert_eq!(bad_debt.account_type, AccountType::Revenue);
            assert_eq!(bad_debt.parent_number.as_deref(), Some("30"));
        }
    }

    fn write_off_entry(number: &str, nature: WriteOffNature) -> ChartEntry {
        ChartEntry {
            write_off_nature: Some(nature),
            ..entry_24_5(number, None, None)
        }
    }

    #[test]
    fn write_off_marker_parses_its_three_spellings() {
        let json = r#"[
            {"number": "3800", "name": {"fr": "A"}, "type": "Revenue", "parentNumber": null, "writeOffNature": "discount"},
            {"number": "6900", "name": {"fr": "B"}, "type": "Expense", "parentNumber": null, "writeOffNature": "bankFees"},
            {"number": "3805", "name": {"fr": "C"}, "type": "Revenue", "parentNumber": null, "writeOffNature": "badDebt"}
        ]"#;
        let entries: Vec<ChartEntry> = serde_json::from_str(json).expect("parse");
        validate_chart(&entries).expect("valide");
        for (nature, number) in [
            (WriteOffNature::Discount, "3800"),
            (WriteOffNature::BankFees, "6900"),
            (WriteOffNature::BadDebt, "3805"),
        ] {
            assert_eq!(write_off_account_number(&entries, nature), Some(number));
        }
        // Une graphie inconnue est refusée au parsing, pas ignorée.
        let typo = r#"[{"number": "1", "name": {}, "type": "Expense", "parentNumber": null, "writeOffNature": "bankfees"}]"#;
        assert!(serde_json::from_str::<Vec<ChartEntry>>(typo).is_err());
    }

    #[test]
    fn validate_chart_rejects_two_accounts_of_one_nature() {
        for nature in WriteOffNature::ALL {
            let err = validate_chart(&[
                write_off_entry("6900", nature),
                write_off_entry("6901", nature),
            ])
            .unwrap_err();
            assert!(err.to_string().contains("plusieurs comptes"), "{err}");
            assert!(err.to_string().contains("6900 et 6901"), "{err}");
        }
        // Deux natures différentes sur deux comptes : accepté.
        validate_chart(&[
            write_off_entry("6900", WriteOffNature::BankFees),
            write_off_entry("6901", WriteOffNature::BadDebt),
        ])
        .expect("natures distinctes");
    }

    #[test]
    fn validate_chart_rejects_write_off_account_of_wrong_type() {
        for nature in WriteOffNature::ALL {
            for account_type in [AccountType::Asset, AccountType::Liability] {
                let entry = ChartEntry {
                    account_type,
                    ..write_off_entry("1099", nature)
                };
                let err = validate_chart(&[entry]).unwrap_err();
                assert!(err.to_string().contains("charge ou un produit"), "{err}");
            }
            let revenue = ChartEntry {
                account_type: AccountType::Revenue,
                ..write_off_entry("3800", nature)
            };
            validate_chart(&[revenue]).expect("produit");
        }
    }

    #[test]
    fn validate_chart_rejects_non_postable_write_off_account() {
        let parent = write_off_entry("69", WriteOffNature::BankFees);
        let child = ChartEntry {
            parent_number: Some("69".into()),
            ..entry_24_5("6900", None, None)
        };
        let err = validate_chart(&[parent, child]).unwrap_err();
        assert!(err.to_string().contains("imputable"), "{err}");
        assert!(err.to_string().contains("frais bancaires"), "{err}");
    }

    #[test]
    fn validate_chart_rejects_write_off_account_with_a_role() {
        let with_role = ChartEntry {
            role: Some(AccountRole::DefaultRevenue),
            account_type: AccountType::Revenue,
            ..write_off_entry("3000", WriteOffNature::Discount)
        };
        let err = validate_chart(&[with_role]).unwrap_err();
        assert!(
            err.to_string().contains("ne peut pas porter de rôle"),
            "{err}"
        );
        assert!(err.to_string().contains("escompte"), "{err}");
    }

    #[test]
    fn validate_chart_rejects_an_entry_with_two_markers() {
        let both = ChartEntry {
            rounding_difference: true,
            ..write_off_entry("6940", WriteOffNature::BankFees)
        };
        let err = validate_chart(&[both]).unwrap_err();
        assert!(err.to_string().contains("deux marqueurs"), "{err}");
    }

    /// Revue de code P1 : une entrée doublement marquée ET invalide par ailleurs
    /// (type de bilan, rôle) est refusée pour son double marqueur — la cause
    /// structurelle —, et non pour son type.
    #[test]
    fn validate_chart_names_the_double_marker_before_the_type() {
        let both_on_an_asset = ChartEntry {
            rounding_difference: true,
            account_type: AccountType::Asset,
            ..write_off_entry("1099", WriteOffNature::BankFees)
        };
        let err = validate_chart(&[both_on_an_asset]).unwrap_err();
        assert!(err.to_string().contains("deux marqueurs"), "{err}");
    }

    // ----- Story 82-3a (AC-2) : l'indication `vatDefault` -----

    fn vat_entry(number: &str, t: AccountType, i: IndicationTva) -> ChartEntry {
        ChartEntry {
            account_type: t,
            vat_default: Some(i),
            ..entry_24_5(number, None, None)
        }
    }

    #[test]
    fn l_indication_se_lit_en_camel_case() {
        for (json, attendu) in [
            ("investment", IndicationTva::Investment),
            ("none", IndicationTva::NoVat),
            ("excluded", IndicationTva::Excluded),
            ("outsideSubsidy", IndicationTva::OutsideSubsidy),
            ("outsideDonation", IndicationTva::OutsideDonation),
        ] {
            let e: ChartEntry = serde_json::from_str(&format!(
                r#"{{"number":"1","name":{{"fr":"x"}},"type":"Asset","parentNumber":null,"vatDefault":"{json}"}}"#
            ))
            .unwrap();
            assert_eq!(e.vat_default, Some(attendu));
            assert_eq!(attendu.as_str(), json);
        }
    }

    #[test]
    fn validate_chart_refuse_une_indication_hors_de_son_type() {
        for t in [
            AccountType::Liability,
            AccountType::Revenue,
            AccountType::Expense,
        ] {
            let err =
                validate_chart(&[vat_entry("1500", t, IndicationTva::Investment)]).unwrap_err();
            assert!(err.to_string().contains("investment"), "{t:?} : {err}");
        }
        for i in [
            IndicationTva::Excluded,
            IndicationTva::OutsideSubsidy,
            IndicationTva::OutsideDonation,
        ] {
            for t in [
                AccountType::Asset,
                AccountType::Liability,
                AccountType::Expense,
            ] {
                let err = validate_chart(&[vat_entry("3000", t, i)]).unwrap_err();
                assert!(err.to_string().contains(i.as_str()), "{i:?} {t:?} : {err}");
            }
            assert!(validate_chart(&[vat_entry("3000", AccountType::Revenue, i)]).is_ok());
        }
        assert!(
            validate_chart(&[vat_entry(
                "1500",
                AccountType::Asset,
                IndicationTva::Investment
            )])
            .is_ok()
        );
        for t in AccountType::ALL {
            assert!(
                validate_chart(&[vat_entry("5000", t, IndicationTva::NoVat)]).is_ok(),
                "{t:?}"
            );
        }
    }

    #[test]
    fn validate_chart_refuse_une_indication_sur_un_compte_de_tva() {
        for role in AccountRole::ALL.into_iter().filter(|r| r.is_vat_account()) {
            let e = ChartEntry {
                role: Some(role),
                ..vat_entry("1170", AccountType::Asset, IndicationTva::NoVat)
            };
            let err = validate_chart(&[e]).unwrap_err();
            assert!(
                err.to_string().contains("compte de TVA"),
                "{role:?} : {err}"
            );
        }
    }

    #[test]
    fn les_six_roles_de_tva() {
        let tva: Vec<&str> = AccountRole::ALL
            .into_iter()
            .filter(|r| r.is_vat_account())
            .map(|r| r.as_str())
            .collect();
        assert_eq!(
            tva,
            [
                "VatRecoverable",
                "VatPayable",
                "VatPayableDeferred",
                "VatRecoverableDeferred",
                "ForeignVatPayable",
                "ForeignVatRecoverable"
            ]
        );
    }

    /// L'indication n'est pas un marqueur exclusif : 6900 porte `writeOffNature`
    /// et `vatDefault`, 6940 `roundingDifference` et `vatDefault`.
    #[test]
    fn l_indication_n_est_pas_un_marqueur_exclusif() {
        let frais = ChartEntry {
            vat_default: Some(IndicationTva::NoVat),
            ..write_off_entry("6900", WriteOffNature::BankFees)
        };
        let arrondi = ChartEntry {
            vat_default: Some(IndicationTva::NoVat),
            ..rounding_entry("6940", AccountType::Expense)
        };
        assert!(validate_chart(&[frais, arrondi]).is_ok());
    }

    /// Les numéros indiqués de chaque plan livré, recopiés du tableau de l'AC-2
    /// de la fiche 82-3a : un plan modifié sans la fiche rougit.
    #[test]
    fn les_indications_des_trois_plans_sont_celles_de_la_fiche() {
        use IndicationTva as I;
        type ParIndication<'a> = &'a [(I, &'a [&'a str])];
        let attendu: [(&str, ParIndication); 3] = [
            (
                "pme",
                &[
                    (I::Investment, &["1500", "1510", "1520"]),
                    (
                        I::NoVat,
                        &[
                            "3900", "5000", "5700", "5800", "6000", "6300", "6800", "6900", "6940",
                            "6950", "8000", "8010", "8900",
                        ],
                    ),
                ],
            ),
            (
                "independant",
                &[
                    (I::Investment, &["1500", "1510", "1520", "1600"]),
                    (
                        I::NoVat,
                        &[
                            "5000", "5700", "5800", "5900", "6000", "6030", "6300", "6800", "6900",
                            "6940", "6950", "8000", "8010", "8900",
                        ],
                    ),
                ],
            ),
            (
                "association",
                &[
                    (I::Investment, &["1500", "1510", "1520"]),
                    (I::Excluded, &["3000"]),
                    (I::OutsideDonation, &["3100"]),
                    (I::OutsideSubsidy, &["3200"]),
                    (
                        I::NoVat,
                        &[
                            "5000", "5700", "5800", "5900", "6000", "6300", "6800", "6900", "6940",
                            "6950", "8000", "8010", "8900",
                        ],
                    ),
                ],
            ),
        ];
        for (org, par_indication) in attendu {
            let chart = load_chart(org).unwrap();
            let mut reel: Vec<(I, String)> = chart
                .iter()
                .filter_map(|e| e.vat_default.map(|i| (i, e.number.clone())))
                .collect();
            reel.sort_by(|a, b| (a.0.as_str(), &a.1).cmp(&(b.0.as_str(), &b.1)));
            let mut voulu: Vec<(I, String)> = par_indication
                .iter()
                .flat_map(|(i, nums)| nums.iter().map(|n| (*i, n.to_string())))
                .collect();
            voulu.sort_by(|a, b| (a.0.as_str(), &a.1).cmp(&(b.0.as_str(), &b.1)));
            assert_eq!(reel, voulu, "plan {org}");
        }
    }
}
