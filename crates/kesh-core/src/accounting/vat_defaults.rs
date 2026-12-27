//! Story 82-3a (AC-1, AC-2) — le **code TVA par défaut proposé** pour un compte.
//!
//! Kesh propose un défaut d'après ce qu'est le compte (conception § 8, point 1) :
//! un produit reçoit la vente au taux normal, une charge l'impôt préalable sur le
//! matériel, un compte de bilan ou de TVA aucun code. La « classe » du compte ne
//! se lit **jamais** à son numéro (doc d'[`AccountRole`](crate::chart_of_accounts::AccountRole)) :
//! elle se lit à son **type**, et une **indication du plan livré**
//! ([`IndicationTva`], donnée JSON) l'affine — immobilisations, charges et
//! produits sans TVA, cotisations, dons et subventions — pour un compte resté tel
//! que le plan l'a posé ([`indication_pour`]).
//!
//! La proposition est **non datée** et se pose dans le référentiel de la méthode
//! effective (conception § 1.3) : elle ne lit ni l'inscription, ni la méthode, ni
//! le mode de la société ; c'est la proposition **sur la ligne** qui traduit le
//! défaut par son équivalence (Story tva1-4b). Elle **propose**, elle ne pose
//! rien : poser un défaut est un geste de l'utilisateur.
//!
//! Le code se cherche **par ses attributs** (genre, chiffre posé, catégorie de
//! taux), jamais par son nom ([`choisir_code`]) : un code renommé reste trouvé, un
//! code désactivé ou supprimé ne l'est pas.
//!
//! Sans I/O.

use rust_decimal_macros::dec;

use crate::accounting::vat_codes::{JEU_SUISSE, VatCodeKind, VatMethod};
use crate::accounting::vat_lines::CodeLu;
use crate::chart_of_accounts::{AccountType, ChartEntry, IndicationTva};

/// Ce que le compte devrait porter, **indépendamment** des codes de la société.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DefautPropose {
    /// Vente au taux normal (chiffre déduit du taux à la date).
    Vente,
    /// Prestation exclue (chiffre 230).
    Exclue,
    /// Impôt préalable sur le matériel et les services (chiffre 400).
    Materiel,
    /// Impôt préalable sur les investissements (chiffre 405).
    Investissement,
    /// Hors champ : subventions (chiffre 900).
    HorsChampSubvention,
    /// Hors champ : dons (chiffre 910).
    HorsChampDon,
    /// Aucun code.
    Aucun,
}

impl DefautPropose {
    /// Les sept règles, dans l'ordre de déclaration.
    pub const ALL: [DefautPropose; 7] = [
        Self::Vente,
        Self::Exclue,
        Self::Materiel,
        Self::Investissement,
        Self::HorsChampSubvention,
        Self::HorsChampDon,
        Self::Aucun,
    ];

    /// La graphie de l'API (`rule` de `GET /accounts/vat-defaults/proposals`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Vente => "sale",
            Self::Exclue => "excluded",
            Self::Materiel => "material",
            Self::Investissement => "investment",
            Self::HorsChampSubvention => "outsideSubsidy",
            Self::HorsChampDon => "outsideDonation",
            Self::Aucun => "none",
        }
    }

    /// Les attributs du code qui réalise la règle ; `None` pour [`Self::Aucun`].
    ///
    /// `form_box` est le chiffre **posé** (`vat_codes.form_box`), jamais le chiffre
    /// à une date : une vente imposable ne pose pas de chiffre (il se lit à la
    /// date), et le défaut d'un compte n'est pas daté.
    pub fn criteres(&self) -> Option<CriteresCode> {
        let (kind, form_box, rate_category) = match self {
            Self::Vente => (VatCodeKind::Sale, None, Some("normal")),
            Self::Exclue => (VatCodeKind::Sale, Some(230), None),
            Self::Materiel => (VatCodeKind::Purchase, Some(400), Some("normal")),
            Self::Investissement => (VatCodeKind::Purchase, Some(405), Some("normal")),
            Self::HorsChampSubvention => (VatCodeKind::Outside, Some(900), None),
            Self::HorsChampDon => (VatCodeKind::Outside, Some(910), None),
            Self::Aucun => return None,
        };
        Some(CriteresCode {
            kind,
            form_box,
            rate_category,
        })
    }

    /// Le nom du code du jeu suisse qui réalise la règle, **dérivé du jeu** par
    /// [`Self::criteres`] (aucun nom écrit en dur) ; `None` pour [`Self::Aucun`].
    pub fn code_du_jeu(&self) -> Option<&'static str> {
        self.criteres().and_then(|c| c.code_du_jeu())
    }
}

/// D'où vient la proposition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SourceDefaut {
    /// L'indication du plan livré, reconnue sur un compte intact.
    Plan,
    /// La règle du type du compte.
    Type,
}

impl SourceDefaut {
    /// La graphie de l'API (`source`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Plan => "plan",
            Self::Type => "type",
        }
    }
}

/// Pourquoi la règle ne propose aucun code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotifAucun {
    /// Compte de TVA : jamais de défaut (conception § 1.2).
    CompteDeTva,
    /// Compte non imputable : il ne reçoit aucune ligne.
    NonImputable,
    /// Compte de bilan (actif ou passif sans indication).
    Bilan,
    /// Le plan livré indique « sans TVA ».
    Plan,
}

impl MotifAucun {
    /// Le code de l'API (`reason`). `CompteDeTva` et `NonImputable` ne sortent
    /// pas de la route de proposition, qui écarte ces comptes en amont.
    pub fn as_code(&self) -> &'static str {
        match self {
            Self::CompteDeTva => "VAT_ACCOUNT",
            Self::NonImputable => "NOT_POSTABLE",
            Self::Bilan => "BALANCE_SHEET",
            Self::Plan => "PLAN",
        }
    }
}

/// Ce que la règle lit d'un compte. Le rôle n'y entre pas : il ne sert qu'à
/// dire si c'est un compte de TVA (`AccountRole::is_vat_account`, choix
/// C-82-3a-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompteAProposer {
    /// Le type du compte.
    pub account_type: AccountType,
    /// `false` pour un compte de regroupement ou fermé à l'imputation.
    pub postable: bool,
    /// `true` pour un compte de TVA (les six rôles de `is_vat_account`).
    pub est_compte_de_tva: bool,
}

/// La règle de proposition (AC-1), **totale** : compte de TVA → aucun, même
/// contre une indication ; non imputable → aucun ; indication du plan → elle ;
/// sinon le type (produit → vente, charge → matériel, bilan → aucun).
pub fn proposer_defaut(
    compte: &CompteAProposer,
    indication: Option<IndicationTva>,
) -> (DefautPropose, SourceDefaut, Option<MotifAucun>) {
    if compte.est_compte_de_tva {
        return (
            DefautPropose::Aucun,
            SourceDefaut::Type,
            Some(MotifAucun::CompteDeTva),
        );
    }
    if !compte.postable {
        return (
            DefautPropose::Aucun,
            SourceDefaut::Type,
            Some(MotifAucun::NonImputable),
        );
    }
    if let Some(i) = indication {
        let defaut = match i {
            IndicationTva::Investment => DefautPropose::Investissement,
            IndicationTva::NoVat => DefautPropose::Aucun,
            IndicationTva::Excluded => DefautPropose::Exclue,
            IndicationTva::OutsideSubsidy => DefautPropose::HorsChampSubvention,
            IndicationTva::OutsideDonation => DefautPropose::HorsChampDon,
        };
        let motif = (defaut == DefautPropose::Aucun).then_some(MotifAucun::Plan);
        return (defaut, SourceDefaut::Plan, motif);
    }
    match compte.account_type {
        AccountType::Revenue => (DefautPropose::Vente, SourceDefaut::Type, None),
        AccountType::Expense => (DefautPropose::Materiel, SourceDefaut::Type, None),
        AccountType::Asset | AccountType::Liability => (
            DefautPropose::Aucun,
            SourceDefaut::Type,
            Some(MotifAucun::Bilan),
        ),
    }
}

/// Les attributs d'un code qui réalise une règle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CriteresCode {
    /// Le genre.
    pub kind: VatCodeKind,
    /// Le chiffre **posé** (`None` : aucun chiffre posé).
    pub form_box: Option<u16>,
    /// La catégorie de taux (`None` : sans catégorie).
    pub rate_category: Option<&'static str>,
}

impl CriteresCode {
    /// `true` si un code de ces attributs réalise la règle (égalité exacte des
    /// trois, l'absence comprise).
    pub fn satisfait_par(
        &self,
        kind: VatCodeKind,
        form_box: Option<u16>,
        rate_category: Option<&str>,
    ) -> bool {
        self.kind == kind && self.form_box == form_box && self.rate_category == rate_category
    }

    /// Le nom de l'unique code de [`JEU_SUISSE`] qui satisfait ces critères
    /// (`None` s'il n'y en a aucun ou plusieurs ; le test du module garde
    /// l'unicité pour chaque règle).
    pub fn code_du_jeu(&self) -> Option<&'static str> {
        let mut trouves = JEU_SUISSE
            .iter()
            .filter(|c| self.satisfait_par(c.kind, c.form_box, c.rate_category));
        let premier = trouves.next()?;
        trouves.next().is_none().then_some(premier.code)
    }
}

/// Un code de la société, candidat au défaut : son identifiant, son nom, son
/// chiffre posé et ce que les contrôles en lisent ([`CodeLu`], construit par
/// `kesh_db::repositories::vat_lines::code_lu`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeCandidat<'a> {
    /// `vat_codes.id`.
    pub id: i64,
    /// `vat_codes.code`.
    pub code: &'a str,
    /// Le chiffre posé (`VatCode::form_box_u16`).
    pub form_box: Option<u16>,
    /// Genre, juridiction, catégorie, méthodes, actif, part déductible.
    pub lu: CodeLu,
}

/// Le code de la société qui réalise `criteres` : parmi les codes **actifs**,
/// **suisses**, **valides en méthode effective** et **déductibles à 100 %** dont
/// les trois attributs égalent les critères, celui qui porte le nom du code du
/// jeu (comparaison insensible à la casse, comme la collation de la base), sinon
/// le plus petit `id` ; aucun → `None` (choix C-82-3a-5, C-82-3a-13).
pub fn choisir_code(criteres: &CriteresCode, codes: &[CodeCandidat<'_>]) -> Option<i64> {
    let du_jeu = criteres.code_du_jeu();
    let eligibles: Vec<&CodeCandidat<'_>> = codes
        .iter()
        .filter(|c| {
            c.lu.active
                && c.lu.jurisdiction.est_suisse()
                && c.lu.methods.contains(VatMethod::Effective)
                && c.lu.deductible_pct == dec!(100)
                && criteres.satisfait_par(c.lu.kind, c.form_box, c.lu.rate_category.as_deref())
        })
        .collect();
    if let Some(nom) = du_jeu
        && let Some(c) = eligibles
            .iter()
            .filter(|c| c.code.eq_ignore_ascii_case(nom))
            .min_by_key(|c| c.id)
    {
        return Some(c.id);
    }
    eligibles.iter().map(|c| c.id).min()
}

/// L'indication du plan livré pour un compte de la société (`(numéro, type,
/// nom)`), si le compte est **resté tel que le plan l'a posé** : l'entrée de même
/// numéro, de même type, dont l'un des quatre noms égale le nom du compte
/// (exactement, après `trim`). Un compte renuméroté, retypé, renommé, ou créé au
/// numéro libre d'une entrée sous un autre nom n'a pas d'indication (choix
/// C-82-3a-2 : un faux rattachement est muet).
pub fn indication_pour(
    compte: (&str, AccountType, &str),
    plan: &[ChartEntry],
) -> Option<IndicationTva> {
    let (numero, account_type, nom) = compte;
    let nom = nom.trim();
    plan.iter()
        .find(|e| {
            e.number == numero
                && e.account_type == account_type
                && e.name.values().any(|n| n.trim() == nom)
        })
        .and_then(|e| e.vat_default)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounting::juridiction::Juridiction;
    use crate::accounting::vat_codes::MethodSet;
    use crate::chart_of_accounts::load_chart;
    use rust_decimal::Decimal;

    fn compte(t: AccountType) -> CompteAProposer {
        CompteAProposer {
            account_type: t,
            postable: true,
            est_compte_de_tva: false,
        }
    }

    #[test]
    fn un_compte_de_tva_n_a_jamais_de_defaut_meme_contre_une_indication() {
        let c = CompteAProposer {
            est_compte_de_tva: true,
            ..compte(AccountType::Asset)
        };
        assert_eq!(
            proposer_defaut(&c, Some(IndicationTva::Investment)),
            (
                DefautPropose::Aucun,
                SourceDefaut::Type,
                Some(MotifAucun::CompteDeTva)
            )
        );
    }

    #[test]
    fn un_compte_non_imputable_n_a_pas_de_defaut() {
        let c = CompteAProposer {
            postable: false,
            ..compte(AccountType::Revenue)
        };
        assert_eq!(
            proposer_defaut(&c, None),
            (
                DefautPropose::Aucun,
                SourceDefaut::Type,
                Some(MotifAucun::NonImputable)
            )
        );
    }

    #[test]
    fn l_indication_du_plan_l_emporte_sur_le_type() {
        let produit = compte(AccountType::Revenue);
        assert_eq!(
            proposer_defaut(&produit, Some(IndicationTva::NoVat)),
            (
                DefautPropose::Aucun,
                SourceDefaut::Plan,
                Some(MotifAucun::Plan)
            )
        );
        assert_eq!(
            proposer_defaut(&produit, Some(IndicationTva::Excluded)),
            (DefautPropose::Exclue, SourceDefaut::Plan, None)
        );
        assert_eq!(
            proposer_defaut(&produit, Some(IndicationTva::OutsideSubsidy)),
            (DefautPropose::HorsChampSubvention, SourceDefaut::Plan, None)
        );
        assert_eq!(
            proposer_defaut(&produit, Some(IndicationTva::OutsideDonation)),
            (DefautPropose::HorsChampDon, SourceDefaut::Plan, None)
        );
        assert_eq!(
            proposer_defaut(&compte(AccountType::Asset), Some(IndicationTva::Investment)),
            (DefautPropose::Investissement, SourceDefaut::Plan, None)
        );
    }

    #[test]
    fn sans_indication_le_type_decide() {
        assert_eq!(
            proposer_defaut(&compte(AccountType::Revenue), None),
            (DefautPropose::Vente, SourceDefaut::Type, None)
        );
        assert_eq!(
            proposer_defaut(&compte(AccountType::Expense), None),
            (DefautPropose::Materiel, SourceDefaut::Type, None)
        );
        for t in [AccountType::Asset, AccountType::Liability] {
            assert_eq!(
                proposer_defaut(&compte(t), None),
                (
                    DefautPropose::Aucun,
                    SourceDefaut::Type,
                    Some(MotifAucun::Bilan)
                ),
                "{t:?}"
            );
        }
    }

    /// Garde de cohérence avec le jeu livré : chaque règle (sauf `Aucun`) est
    /// réalisée par **exactement un** code de `JEU_SUISSE`, et `code_du_jeu()`
    /// rend ce code. Aucun nom de code n'est écrit ici.
    #[test]
    fn chaque_regle_est_realisee_par_un_seul_code_du_jeu() {
        for d in DefautPropose::ALL {
            let Some(cr) = d.criteres() else {
                assert_eq!(d, DefautPropose::Aucun);
                assert_eq!(d.code_du_jeu(), None);
                continue;
            };
            let trouves: Vec<&str> = JEU_SUISSE
                .iter()
                .filter(|c| cr.satisfait_par(c.kind, c.form_box, c.rate_category))
                .map(|c| c.code)
                .collect();
            assert_eq!(trouves.len(), 1, "{d:?} : {trouves:?}");
            assert_eq!(d.code_du_jeu(), Some(trouves[0]), "{d:?}");
            // Le code du jeu se propose en méthode effective.
            let c = JEU_SUISSE.iter().find(|c| c.code == trouves[0]).unwrap();
            assert!(c.methods.contains(VatMethod::Effective), "{d:?}");
        }
    }

    fn lu(kind: VatCodeKind, categorie: Option<&str>) -> CodeLu {
        CodeLu {
            kind,
            jurisdiction: Juridiction::CH,
            rate_category: categorie.map(str::to_string),
            methods: MethodSet::EFFECTIVE,
            active: true,
            deductible_pct: dec!(100),
            form_box: None,
            reverse_charge: false,
        }
    }

    fn vente(id: i64, code: &str) -> CodeCandidat<'_> {
        CodeCandidat {
            id,
            code,
            form_box: None,
            lu: lu(VatCodeKind::Sale, Some("normal")),
        }
    }

    fn critere_vente() -> CriteresCode {
        DefautPropose::Vente.criteres().unwrap()
    }

    #[test]
    fn choisir_code_sans_candidat() {
        assert_eq!(choisir_code(&critere_vente(), &[]), None);
        // Un code d'autres attributs ne compte pas.
        let achat = CodeCandidat {
            form_box: Some(400),
            lu: lu(VatCodeKind::Purchase, Some("normal")),
            ..vente(1, "X")
        };
        assert_eq!(choisir_code(&critere_vente(), &[achat]), None);
    }

    #[test]
    fn choisir_code_ecarte_inactif_tdfn_deductible_reduit_et_etranger() {
        let mut inactif = vente(1, "A");
        inactif.lu.active = false;
        let mut tdfn = vente(2, "B");
        tdfn.lu.methods = MethodSet {
            effective: false,
            net_tax_rate: true,
            flat_rate: false,
        };
        let mut moitie = vente(3, "C");
        moitie.lu.deductible_pct = Decimal::from(50);
        let mut etranger = vente(4, "D");
        etranger.lu.jurisdiction = "DE".parse().unwrap();
        for c in [inactif, tdfn, moitie, etranger] {
            assert_eq!(
                choisir_code(&critere_vente(), std::slice::from_ref(&c)),
                None,
                "{c:?}"
            );
        }
    }

    #[test]
    fn choisir_code_prefere_le_code_du_jeu_puis_le_plus_petit_id() {
        let nom = DefautPropose::Vente.code_du_jeu().unwrap();
        let candidats = [vente(5, "PROPRE"), vente(9, nom)];
        assert_eq!(choisir_code(&critere_vente(), &candidats), Some(9));
        let sans_le_jeu = [vente(7, "AUTRE"), vente(5, "PROPRE")];
        assert_eq!(choisir_code(&critere_vente(), &sans_le_jeu), Some(5));
        // Un code du jeu renommé par l'utilisateur reste trouvé par ses attributs.
        assert_eq!(
            choisir_code(&critere_vente(), &[vente(3, "RENOMME")]),
            Some(3)
        );
    }

    #[test]
    fn indication_pour_un_compte_intact_seulement() {
        let plan = load_chart("pme").unwrap();
        let investissement = plan
            .iter()
            .find(|e| e.vat_default == Some(IndicationTva::Investment))
            .expect("une immobilisation indiquée");
        let num = investissement.number.as_str();
        let fr = investissement.name["fr"].as_str();
        let de = investissement.name["de"].as_str();
        let t = investissement.account_type;
        assert_eq!(
            indication_pour((num, t, fr), &plan),
            Some(IndicationTva::Investment)
        );
        assert_eq!(
            indication_pour((num, t, &format!("  {de} ")), &plan),
            Some(IndicationTva::Investment),
            "nom allemand d'une société en allemand"
        );
        assert_eq!(indication_pour(("9999", t, fr), &plan), None, "renuméroté");
        assert_eq!(
            indication_pour((num, AccountType::Expense, fr), &plan),
            None,
            "retypé"
        );
        assert_eq!(
            indication_pour((num, t, "Autre chose"), &plan),
            None,
            "renommé ou créé au numéro du plan sous un autre nom"
        );
    }
}
