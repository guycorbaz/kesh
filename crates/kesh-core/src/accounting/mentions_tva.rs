//! Story 85-6 (Epic 85, TVA-5) — les **mentions de TVA** d'une facture ou d'un
//! avoir imprimé (art. 26 LTVA) : la table unique « chiffre du code → mention »,
//! la liste des États de l'Union européenne et la fonction pure qui dit quelles
//! mentions un document porte.
//!
//! La mention se lit **par le genre et le chiffre** (`form_box`) du code de
//! chaque ligne, jamais par son nom (le jeu de codes est réglable), et quelle
//! que soit sa juridiction : le chiffre est la classification suisse de la ligne
//! (Story 81-1c, AC-4). Aucun accès à la base : l'appelant (`kesh-api`) lit les
//! codes des lignes et le statut TVA à la date du document.
//!
//! Story 85-6b1 — la **case « autoliquidation par le preneur »** d'une facture :
//! la règle de sa proposition ([`proposer_autoliquidation`], vecteurs communs
//! `tests/fixtures/autoliquidation-vecteurs.json`), la case effective
//! ([`autoliquidation_effective`]), ses avertissements
//! ([`avertissements_autoliquidation`]) ; la mention ne s'imprime que si la case
//! est cochée ([`mentions_du_document`]).

use std::collections::BTreeSet;

use rust_decimal::Decimal;

use super::vat_codes::VatCodeKind;
use super::vat_form::{
    CHIFFRE_A_L_ETRANGER, CHIFFRE_EXCLUES, CHIFFRE_EXONEREES, CHIFFRE_PROCEDURE_DE_DECLARATION,
};
use super::vat_lines::CodeLu;
use super::vat_settings::{MotifNonAssujetti, StatutTva};

/// Une mention de TVA imprimée sous le total d'un document (C-6-1 : une fois par
/// catégorie présente). L'ordre de déclaration est l'ordre d'impression : 220,
/// 221 (suivie de l'autoliquidation qu'elle appelle), 225, 230.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MentionTva {
    /// Chiffre 220 — prestation exonérée (art. 23 ou 107 LTVA ; texte neutre, Q-6-2).
    Exoneree,
    /// Chiffre 221 — prestation fournie à l'étranger.
    ALetranger,
    /// Autoliquidation par le preneur (art. 226 point 11 bis de la directive
    /// 2006/112/CE) : déclenchée **par la case de la facture seule** (Story
    /// 85-6b1, AC-10), jamais par un code ni un chiffre ([`mention_du_chiffre`]
    /// ne la rend pas).
    Autoliquidation,
    /// Chiffre 225 — transfert selon la procédure de déclaration (art. 38 LTVA).
    ProcedureDeDeclaration,
    /// Chiffre 230 — prestation exclue du champ de l'impôt (art. 21 LTVA).
    Exclue,
}

impl MentionTva {
    /// Les cinq mentions, dans l'ordre d'impression.
    pub const ALL: [MentionTva; 5] = [
        Self::Exoneree,
        Self::ALetranger,
        Self::Autoliquidation,
        Self::ProcedureDeDeclaration,
        Self::Exclue,
    ];

    /// La clé de catalogue du texte de la mention (`kesh-i18n` et `I18N_KEYS`
    /// de `kesh-qrbill`).
    pub fn cle(&self) -> &'static str {
        match self {
            Self::Exoneree => "invoice-pdf-mention-exempt",
            Self::ALetranger => "invoice-pdf-mention-abroad",
            Self::Autoliquidation => "invoice-pdf-mention-reverse-charge",
            Self::ProcedureDeDeclaration => "invoice-pdf-mention-reporting-procedure",
            Self::Exclue => "invoice-pdf-mention-excluded",
        }
    }
}

/// **La** table des mentions (AC-7) : la mention qu'appelle une ligne d'un code
/// de genre `genre` et de chiffre `chiffre`, ou `None`. Totale sur les chiffres
/// fixes des genres `Sale` et `Outside` ; un chiffre sans mention (205, 235,
/// 280, 900, 910) rend `None`, de même que tout chiffre d'un autre genre.
pub fn mention_du_chiffre(genre: VatCodeKind, chiffre: u16) -> Option<MentionTva> {
    match (genre, chiffre) {
        (VatCodeKind::Sale, CHIFFRE_EXONEREES) => Some(MentionTva::Exoneree),
        (VatCodeKind::Sale, CHIFFRE_A_L_ETRANGER) => Some(MentionTva::ALetranger),
        (VatCodeKind::Sale, CHIFFRE_PROCEDURE_DE_DECLARATION) => {
            Some(MentionTva::ProcedureDeDeclaration)
        }
        (VatCodeKind::Sale, CHIFFRE_EXCLUES) => Some(MentionTva::Exclue),
        _ => None,
    }
}

/// Les États membres de l'Union européenne, en codes ISO 3166-1 alpha-2
/// (`GR` pour la Grèce, non `EL`), **au 2026-12-10** : vingt-sept États,
/// Royaume-Uni exclu depuis le 2020-02-01, Croatie membre depuis le 2013-07-01.
/// Corrigée ici seulement (C-6-3).
pub const ETATS_DE_L_UE: [&str; 27] = [
    "AT", "BE", "BG", "CY", "CZ", "DE", "DK", "EE", "ES", "FI", "FR", "GR", "HR", "HU", "IE", "IT",
    "LT", "LU", "LV", "MT", "NL", "PL", "PT", "RO", "SE", "SI", "SK",
];

/// Story 85-6b1 (AC-5, Q-6b1-1) — le **territoire TVA de l'Union** tel que la case
/// d'autoliquidation le lit : les vingt-sept [`ETATS_DE_L_UE`] **et Monaco** (`MC`),
/// rattaché au territoire TVA français (art. 7 de la directive), sans en faire un
/// État membre. Vingt-huit codes triés ; l'île de Man n'y est pas, et les territoires
/// exclus (Canaries, départements d'outre-mer…) ne se distinguent pas du pays (le
/// manuel dit de décocher). Tenue égale à la liste `territoireTvaUe` des vecteurs
/// communs, que le miroir de l'écran lit.
pub const TERRITOIRE_TVA_DE_L_UE: [&str; 28] = [
    "AT", "BE", "BG", "CY", "CZ", "DE", "DK", "EE", "ES", "FI", "FR", "GR", "HR", "HU", "IE", "IT",
    "LT", "LU", "LV", "MC", "MT", "NL", "PL", "PT", "RO", "SE", "SI", "SK",
];

/// Le code d'une ligne tel que les mentions le lisent : son genre, son chiffre
/// (`None` pour un code imposable, dont le chiffre se déduit du taux) et son
/// attribut d'autoliquidation (Story 85-6b1, lu par la proposition de la case,
/// jamais par les mentions).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeDeMention {
    pub genre: VatCodeKind,
    pub chiffre: Option<u16>,
    pub autoliquidation: bool,
}

/// Story 85-6b1 (AC-1) — **la seule conversion** vers [`CodeDeMention`] : depuis
/// le code lu ([`CodeLu`], construit par le dépôt).
impl From<&CodeLu> for CodeDeMention {
    fn from(c: &CodeLu) -> Self {
        Self {
            genre: c.kind,
            chiffre: c.form_box,
            autoliquidation: c.reverse_charge,
        }
    }
}

/// Les mentions d'un document (AC-7, AC-8), dans l'ordre d'impression, sans
/// doublon :
///
/// - une par catégorie appelée par le code d'une ligne ([`mention_du_chiffre`]),
///   **seulement** si la société est assujettie à la date du document
///   (`assujetti`, C-6-5) ;
/// - l'autoliquidation **si et seulement si** la case de la facture est cochée
///   (`autoliquidation`, Story 85-6b1, AC-10), quels que soient les codes des
///   lignes et **quel que soit l'assujettissement suisse** (C-6b-2 : l'obligation
///   vient du droit de l'État du client). Aucun code ni chiffre ne la déclenche.
///
/// `codes` : les codes des lignes **codées** (une ligne sans code n'appelle
/// rien).
pub fn mentions_du_document(
    codes: &[CodeDeMention],
    assujetti: bool,
    autoliquidation: bool,
) -> Vec<MentionTva> {
    let mut mentions: BTreeSet<MentionTva> = BTreeSet::new();
    if assujetti {
        mentions.extend(
            codes
                .iter()
                .filter_map(|c| c.chiffre.and_then(|ch| mention_du_chiffre(c.genre, ch))),
        );
    }
    if autoliquidation {
        mentions.insert(MentionTva::Autoliquidation);
    }
    mentions.into_iter().collect()
}

/// Story fix-2218 — la société est-elle **hors inscription**, et seulement
/// cela ? Seule écriture du motif pour l'impression de la colonne TVA.
///
/// `MotifNonAssujetti::AnneeNonReglee` (une inscription couvre la date, son
/// année n'est pas réglée) est une société **inscrite** : `false`. Une date
/// assujettie : `false`.
pub fn hors_inscription(statut: &StatutTva) -> bool {
    matches!(
        statut,
        StatutTva::NonAssujetti {
            motif: MotifNonAssujetti::HorsInscription
        }
    )
}

/// Story fix-2218 — **la** règle de la colonne TVA d'un document imprimé
/// (facture, rappel, avoir) : elle s'imprime, **sauf** si la société est hors
/// inscription à la date qui fait foi ([`hors_inscription`]) **et** qu'aucun
/// taux n'est strictement positif.
///
/// `taux` : les taux de **toutes** les lignes, en pourcent ; les lignes de
/// commentaire et de titre portent un taux nul et ne comptent donc pas. Les
/// taux se comparent en valeur (`8.1` = `8.10`).
pub fn colonne_tva_imprimee(
    hors_inscription: bool,
    taux: impl IntoIterator<Item = Decimal>,
) -> bool {
    !hors_inscription || taux.into_iter().any(|t| t > Decimal::ZERO)
}

/// Un numéro TVA est-il présent (ni absent, ni blanc) ?
fn numero_present(numero: Option<&str>) -> bool {
    numero.is_some_and(|n| !n.trim().is_empty())
}

/// Le pays est-il dans [`TERRITOIRE_TVA_DE_L_UE`] (comparaison exacte du code ISO
/// alpha-2, comme l'avertissement pays de 85-4a) ?
fn du_territoire_tva_de_l_ue(pays: &str) -> bool {
    TERRITOIRE_TVA_DE_L_UE.contains(&pays)
}

/// Story 85-6b1 (AC-5) — **la** règle de proposition de la case
/// « autoliquidation par le preneur » : vraie **si et seulement si** une ligne
/// codée porte un code à l'attribut, le pays du client est dans
/// [`TERRITOIRE_TVA_DE_L_UE`] et son numéro TVA est présent et non blanc. Pays
/// inconnu : faux (on n'affirme que ce dont on est sûr). Le chiffre seul ne propose
/// rien ; la juridiction du code n'entre pas dans la règle.
pub fn proposer_autoliquidation(
    codes: &[CodeDeMention],
    pays: Option<&str>,
    numero_tva: Option<&str>,
) -> bool {
    codes.iter().any(|c| c.autoliquidation)
        && pays.is_some_and(du_territoire_tva_de_l_ue)
        && numero_present(numero_tva)
}

/// Story 85-6b1 (AC-5) — la case effective : le choix de l'utilisateur, sinon la
/// proposition.
pub fn autoliquidation_effective(choix: Option<bool>, proposee: bool) -> bool {
    choix.unwrap_or(proposee)
}

/// Une ligne d'un document telle que les avertissements de la case la lisent
/// (Story 85-6b1, AC-8) — une à une, pour garder les positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneAutoliquidation {
    /// Position 1-based de la ligne.
    pub position: usize,
    /// Ligne chiffrée (`line_type.is_priced()`).
    pub chiffree: bool,
    /// Taux de TVA de la ligne.
    pub taux: Decimal,
    /// Attribut d'autoliquidation du code de la ligne ; `None` sans code.
    pub attribut: Option<bool>,
}

/// Le cas de `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT` (`details.case`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CasClientAutoliquidation {
    /// Pays du client inconnu.
    PaysInconnu,
    /// Pays hors du territoire TVA de l'UE (Suisse comprise).
    PaysHorsUe,
    /// Pays du territoire, numéro TVA absent ou blanc.
    SansNumero,
}

impl CasClientAutoliquidation {
    /// La valeur de `details.case`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PaysInconnu => "country_unknown",
            Self::PaysHorsUe => "country_not_eu",
            Self::SansNumero => "no_vat_number",
        }
    }
}

/// Un avertissement de la case (Story 85-6b1, AC-8) — signaler, jamais bloquer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvertissementAutoliquidation {
    /// `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT` : case cochée, le client n'est pas un
    /// assujetti de l'UE connu.
    ClientNonAssujettiUe(CasClientAutoliquidation),
    /// `REVERSE_CHARGE_CODE_UNCHECKED` : des lignes portent un code à l'attribut, la
    /// case n'est pas cochée (positions 1-based).
    CodeNonCoche(Vec<usize>),
    /// `REVERSE_CHARGE_WITH_SWISS_VAT` : case cochée, des lignes chiffrées portent
    /// un taux de TVA (positions 1-based).
    AvecTvaSuisse(Vec<usize>),
}

impl AvertissementAutoliquidation {
    /// Le code de l'avertissement.
    pub fn code(&self) -> &'static str {
        match self {
            Self::ClientNonAssujettiUe(_) => "REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT",
            Self::CodeNonCoche(_) => "REVERSE_CHARGE_CODE_UNCHECKED",
            Self::AvecTvaSuisse(_) => "REVERSE_CHARGE_WITH_SWISS_VAT",
        }
    }
}

/// Story 85-6b1 (AC-8) — les avertissements de la case **effective** `coche`, du
/// client (`pays`, `numero_tva`) et des lignes, dans cet ordre : client, code non
/// coché, TVA suisse. Aucun refus.
pub fn avertissements_autoliquidation(
    coche: bool,
    pays: Option<&str>,
    numero_tva: Option<&str>,
    lignes: &[LigneAutoliquidation],
) -> Vec<AvertissementAutoliquidation> {
    let mut sortie = Vec::new();
    if coche {
        let cas = match pays {
            None => Some(CasClientAutoliquidation::PaysInconnu),
            Some(p) if !du_territoire_tva_de_l_ue(p) => Some(CasClientAutoliquidation::PaysHorsUe),
            Some(_) if !numero_present(numero_tva) => Some(CasClientAutoliquidation::SansNumero),
            Some(_) => None,
        };
        if let Some(cas) = cas {
            sortie.push(AvertissementAutoliquidation::ClientNonAssujettiUe(cas));
        }
    } else {
        let lignes_au_code: Vec<usize> = lignes
            .iter()
            .filter(|l| l.chiffree && l.attribut == Some(true))
            .map(|l| l.position)
            .collect();
        if !lignes_au_code.is_empty() {
            sortie.push(AvertissementAutoliquidation::CodeNonCoche(lignes_au_code));
        }
    }
    if coche {
        let avec_tva: Vec<usize> = lignes
            .iter()
            .filter(|l| l.chiffree && l.taux > Decimal::ZERO)
            .map(|l| l.position)
            .collect();
        if !avec_tva.is_empty() {
            sortie.push(AvertissementAutoliquidation::AvecTvaSuisse(avec_tva));
        }
    }
    sortie
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(genre: VatCodeKind, chiffre: Option<u16>) -> CodeDeMention {
        CodeDeMention {
            genre,
            chiffre,
            autoliquidation: false,
        }
    }

    /// Le code dédié : vente, 221, à l'attribut.
    fn code_dedie() -> CodeDeMention {
        CodeDeMention {
            genre: VatCodeKind::Sale,
            chiffre: Some(221),
            autoliquidation: true,
        }
    }

    /// AC-7 — la table est **totale** sur les chiffres fixes des genres `Sale`
    /// et `Outside` : chaque chiffre a une entrée ou un `None` déclaré. Un
    /// chiffre neuf dans `form_boxes()` rougit ce test au lieu de se taire.
    #[test]
    fn la_table_est_totale_sur_les_chiffres_des_ventes_et_du_hors_champ() {
        let attendu: &[(VatCodeKind, u16, Option<MentionTva>)] = &[
            (VatCodeKind::Sale, 205, None),
            (VatCodeKind::Sale, 220, Some(MentionTva::Exoneree)),
            (VatCodeKind::Sale, 221, Some(MentionTva::ALetranger)),
            (
                VatCodeKind::Sale,
                225,
                Some(MentionTva::ProcedureDeDeclaration),
            ),
            (VatCodeKind::Sale, 230, Some(MentionTva::Exclue)),
            (VatCodeKind::Sale, 235, None),
            (VatCodeKind::Sale, 280, None),
            (VatCodeKind::Outside, 900, None),
            (VatCodeKind::Outside, 910, None),
        ];
        for genre in [VatCodeKind::Sale, VatCodeKind::Outside] {
            for &chiffre in genre.form_boxes() {
                let ligne = attendu
                    .iter()
                    .find(|(g, c, _)| *g == genre && *c == chiffre)
                    .unwrap_or_else(|| {
                        panic!("chiffre {chiffre} ({genre}) sans entrée déclarée dans la table")
                    });
                assert_eq!(
                    mention_du_chiffre(genre, chiffre),
                    ligne.2,
                    "chiffre {chiffre} ({genre})"
                );
            }
        }
        // Et rien de plus que les chiffres réels.
        assert_eq!(
            attendu.len(),
            VatCodeKind::Sale.form_boxes().len() + VatCodeKind::Outside.form_boxes().len()
        );
    }

    /// Les autres genres n'appellent aucune mention, quel que soit le chiffre.
    #[test]
    fn les_genres_d_achat_n_appellent_aucune_mention() {
        for genre in [
            VatCodeKind::Purchase,
            VatCodeKind::Acquisition,
            VatCodeKind::Correction,
        ] {
            for chiffre in [220, 221, 225, 230, 400, 405, 410] {
                assert_eq!(
                    mention_du_chiffre(genre, chiffre),
                    None,
                    "{genre} {chiffre}"
                );
            }
        }
    }

    /// Chaque mention a une clé distincte de catalogue.
    #[test]
    fn chaque_mention_a_sa_cle() {
        let cles: BTreeSet<&str> = MentionTva::ALL.iter().map(MentionTva::cle).collect();
        assert_eq!(cles.len(), MentionTva::ALL.len());
    }

    #[test]
    fn une_categorie_une_fois_dans_l_ordre_d_impression() {
        let codes = [
            code(VatCodeKind::Sale, Some(230)),
            code(VatCodeKind::Sale, Some(220)),
            code(VatCodeKind::Sale, None),
            code(VatCodeKind::Sale, Some(220)),
            code(VatCodeKind::Sale, Some(225)),
            code(VatCodeKind::Sale, Some(221)),
        ];
        assert_eq!(
            mentions_du_document(&codes, true, false),
            vec![
                MentionTva::Exoneree,
                MentionTva::ALetranger,
                MentionTva::ProcedureDeDeclaration,
                MentionTva::Exclue,
            ]
        );
    }

    /// AC-8 — à une date non assujettie, aucune mention (mutation M3).
    #[test]
    fn aucune_mention_a_une_date_non_assujettie() {
        let codes = [code(VatCodeKind::Sale, Some(221))];
        assert!(mentions_du_document(&codes, false, false).is_empty());
    }

    /// AC-7 — un code imposable (sans chiffre) et les chiffres sans mention
    /// n'en appellent aucune.
    #[test]
    fn code_imposable_et_chiffres_sans_mention() {
        let codes = [
            code(VatCodeKind::Sale, None),
            code(VatCodeKind::Sale, Some(205)),
            code(VatCodeKind::Sale, Some(235)),
            code(VatCodeKind::Sale, Some(280)),
            code(VatCodeKind::Outside, Some(900)),
            code(VatCodeKind::Outside, Some(910)),
        ];
        assert!(mentions_du_document(&codes, true, false).is_empty());
    }

    /// Story 85-6b1 (AC-10, remplace `l_autoliquidation_n_est_jamais_declenchee` de
    /// 85-6) — aucun code ni chiffre ne déclenche l'autoliquidation, **même le code
    /// dédié** : seule la case la déclenche (mutation M5).
    #[test]
    fn l_autoliquidation_n_est_jamais_declenchee_par_un_code() {
        for genre in VatCodeKind::ALL {
            for chiffre in (100..=999).chain([221]) {
                assert_ne!(
                    mention_du_chiffre(genre, chiffre),
                    Some(MentionTva::Autoliquidation),
                    "{genre} {chiffre}"
                );
            }
        }
        // Case décochée, code dédié : la mention 221 seule.
        assert_eq!(
            mentions_du_document(
                &[code(VatCodeKind::Sale, Some(230)), code_dedie()],
                true,
                false
            ),
            vec![MentionTva::ALetranger, MentionTva::Exclue]
        );
    }

    /// Story 85-6b1 (AC-10) — case cochée : la mention, après celle du 221, quels que
    /// soient les codes (une vente 220, ou aucune ligne codée).
    #[test]
    fn la_case_cochee_imprime_l_autoliquidation_a_sa_place() {
        assert_eq!(
            mentions_du_document(
                &[code(VatCodeKind::Sale, Some(230)), code_dedie()],
                true,
                true
            ),
            vec![
                MentionTva::ALetranger,
                MentionTva::Autoliquidation,
                MentionTva::Exclue
            ]
        );
        assert_eq!(
            mentions_du_document(&[code(VatCodeKind::Sale, Some(220))], true, true),
            vec![MentionTva::Exoneree, MentionTva::Autoliquidation]
        );
        assert_eq!(
            mentions_du_document(&[], true, true),
            vec![MentionTva::Autoliquidation]
        );
    }

    /// Story 85-6b1 (AC-10, C-6b-2, mutation M10) — à une date non assujettie, la
    /// case cochée imprime l'autoliquidation seule ; les mentions des chiffres suisses
    /// restent soumises à l'assujettissement.
    #[test]
    fn date_non_assujettie_case_cochee_mention_seule() {
        assert_eq!(
            mentions_du_document(
                &[code_dedie(), code(VatCodeKind::Sale, Some(220))],
                false,
                true
            ),
            vec![MentionTva::Autoliquidation]
        );
        assert!(mentions_du_document(&[code_dedie()], false, false).is_empty());
    }

    /// Story 85-6b1 (AC-5) — les vecteurs communs avec le miroir de l'écran (85-6b2) :
    /// la liste `territoireTvaUe` égale [`TERRITOIRE_TVA_DE_L_UE`], chaque cas a un
    /// nom unique et non vide, et la règle rend l'attendu (mutations M1, M2, M3).
    #[test]
    fn la_table_de_vecteurs_de_l_autoliquidation() {
        let table: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/autoliquidation-vecteurs.json"
        ))
        .expect("vecteurs lisibles");
        let territoire: Vec<&str> = table["territoireTvaUe"]
            .as_array()
            .expect("territoireTvaUe")
            .iter()
            .map(|v| v.as_str().expect("code pays"))
            .collect();
        assert_eq!(territoire, TERRITOIRE_TVA_DE_L_UE.to_vec());
        let cas = table["cas"].as_array().expect("cas");
        assert!(cas.len() >= 15, "table lue à vide");
        let mut noms = BTreeSet::new();
        for c in cas {
            let nom = c["nom"].as_str().expect("nom");
            assert!(!nom.trim().is_empty(), "nom vide");
            assert!(noms.insert(nom.to_string()), "nom en double : {nom}");
            let codes: Vec<CodeDeMention> = c["codes"]
                .as_array()
                .expect("codes")
                .iter()
                .map(|k| CodeDeMention {
                    genre: k["genre"].as_str().unwrap().parse().unwrap(),
                    chiffre: k["chiffre"].as_u64().map(|n| u16::try_from(n).unwrap()),
                    autoliquidation: k["attribut"].as_bool().unwrap(),
                })
                .collect();
            assert_eq!(
                proposer_autoliquidation(&codes, c["pays"].as_str(), c["numero"].as_str()),
                c["attendu"].as_bool().unwrap(),
                "{nom}"
            );
        }
    }

    /// Story 85-6b1 (Q-6b1-1) — le territoire TVA de l'UE : les vingt-sept États et
    /// Monaco, triés, sans doublon.
    #[test]
    fn territoire_tva_de_l_ue_egale_les_etats_et_monaco() {
        let mut attendu: Vec<&str> = ETATS_DE_L_UE.to_vec();
        attendu.push("MC");
        attendu.sort_unstable();
        assert_eq!(TERRITOIRE_TVA_DE_L_UE.to_vec(), attendu);
        let uniques: BTreeSet<&str> = TERRITOIRE_TVA_DE_L_UE.iter().copied().collect();
        assert_eq!(uniques.len(), 28);
        assert!(!TERRITOIRE_TVA_DE_L_UE.contains(&"IM"));
    }

    #[test]
    fn la_case_effective_suit_le_choix_sinon_la_proposition() {
        assert!(autoliquidation_effective(None, true));
        assert!(!autoliquidation_effective(None, false));
        assert!(!autoliquidation_effective(Some(false), true));
        assert!(autoliquidation_effective(Some(true), false));
    }

    fn ligne(position: usize, taux: i64, attribut: Option<bool>) -> LigneAutoliquidation {
        LigneAutoliquidation {
            position,
            chiffree: true,
            taux: Decimal::new(taux, 1),
            attribut,
        }
    }

    /// Story 85-6b1 (AC-8) — chaque cas des trois avertissements.
    #[test]
    fn avertissements_de_la_case() {
        use AvertissementAutoliquidation as A;
        use CasClientAutoliquidation as C;
        let dedie = [ligne(1, 0, Some(true))];
        let cas = |pays, numero| avertissements_autoliquidation(true, pays, numero, &dedie);
        assert_eq!(
            cas(None, Some("DE1")),
            vec![A::ClientNonAssujettiUe(C::PaysInconnu)]
        );
        assert_eq!(
            cas(Some("CH"), Some("CHE1")),
            vec![A::ClientNonAssujettiUe(C::PaysHorsUe)]
        );
        assert_eq!(
            cas(Some("GB"), Some("GB1")),
            vec![A::ClientNonAssujettiUe(C::PaysHorsUe)]
        );
        assert_eq!(
            cas(Some("DE"), None),
            vec![A::ClientNonAssujettiUe(C::SansNumero)]
        );
        assert_eq!(
            cas(Some("MC"), Some(" ")),
            vec![A::ClientNonAssujettiUe(C::SansNumero)]
        );
        assert!(cas(Some("DE"), Some("DE1")).is_empty());
        assert!(cas(Some("MC"), Some("FR1")).is_empty());
        // Case décochée, code dédié : signalé, même sans proposition (client suisse).
        let lignes = [
            ligne(1, 81, None),
            ligne(2, 0, Some(true)),
            ligne(3, 0, Some(false)),
        ];
        assert_eq!(
            avertissements_autoliquidation(false, Some("CH"), None, &lignes),
            vec![A::CodeNonCoche(vec![2])]
        );
        assert!(
            avertissements_autoliquidation(false, Some("DE"), None, &[ligne(1, 81, None)])
                .is_empty()
        );
        // Case cochée, une ligne à TVA suisse (codée ou non) ; une ligne non chiffrée ignorée.
        let mut commentaire = ligne(4, 81, None);
        commentaire.chiffree = false;
        let lignes = [ligne(1, 81, None), ligne(2, 0, Some(true)), commentaire];
        assert_eq!(
            avertissements_autoliquidation(true, Some("DE"), Some("DE1"), &lignes),
            vec![A::AvecTvaSuisse(vec![1])]
        );
        assert_eq!(
            avertissements_autoliquidation(true, Some("CH"), None, &lignes),
            vec![
                A::ClientNonAssujettiUe(C::PaysHorsUe),
                A::AvecTvaSuisse(vec![1])
            ]
        );
        assert_eq!(C::PaysInconnu.as_str(), "country_unknown");
        assert_eq!(C::PaysHorsUe.as_str(), "country_not_eu");
        assert_eq!(C::SansNumero.as_str(), "no_vat_number");
        assert_eq!(
            A::CodeNonCoche(vec![]).code(),
            "REVERSE_CHARGE_CODE_UNCHECKED"
        );
    }

    /// C-6-3 — vingt-sept États, codes ISO alpha-2, sans doublon, sans `EL` ni
    /// `GB`.
    #[test]
    fn etats_de_l_ue_en_codes_iso() {
        let uniques: BTreeSet<&str> = ETATS_DE_L_UE.iter().copied().collect();
        assert_eq!(uniques.len(), 27);
        assert!(
            ETATS_DE_L_UE
                .iter()
                .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_uppercase()))
        );
        assert!(!ETATS_DE_L_UE.contains(&"EL"));
        assert!(!ETATS_DE_L_UE.contains(&"GB"));
        assert!(!ETATS_DE_L_UE.contains(&"CH"));
        assert!(!ETATS_DE_L_UE.contains(&"LI"));
    }

    // --- Story fix-2218 : la colonne TVA d'un document imprimé -------------

    fn hors() -> StatutTva {
        StatutTva::NonAssujetti {
            motif: MotifNonAssujetti::HorsInscription,
        }
    }

    fn annee_non_reglee() -> StatutTva {
        StatutTva::NonAssujetti {
            motif: MotifNonAssujetti::AnneeNonReglee,
        }
    }

    fn assujetti() -> StatutTva {
        use crate::accounting::vat_codes::VatMethod;
        use crate::accounting::vat_settings::{
            Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
        };
        StatutTva::Assujetti {
            inscription: Inscription {
                id: Some(1),
                du: chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                au: None,
            },
            reglage: ReglageAnnee {
                year: 2026,
                method: VatMethod::Effective,
                periodicity: VatPeriodicity::Quarterly,
                consideration: VatConsideration::Agreed,
                received_authorized_on: None,
                afc_reference: None,
                prices_include_vat: false,
                round_payable_to_5ct: false,
            },
        }
    }

    /// Seul le motif « hors inscription » compte ; l'année non réglée est une
    /// société inscrite (mutation « non assujetti tout court » : rouge).
    #[test]
    fn hors_inscription_seulement_pour_ce_motif() {
        assert!(hors_inscription(&hors()));
        assert!(!hors_inscription(&annee_non_reglee()));
        assert!(!hors_inscription(&assujetti()));
    }

    /// La table complète de la règle (critères 1 à 4).
    #[test]
    fn colonne_tva_table_complete() {
        use rust_decimal_macros::dec;
        let zero = || vec![dec!(0), dec!(0.00)];
        let un_positif = || vec![dec!(0), dec!(8.10)];
        // Critère 1 : hors inscription, tout à 0 → pas de colonne.
        assert!(!colonne_tva_imprimee(hors_inscription(&hors()), zero()));
        // Critère 2 : hors inscription, un taux positif → colonne.
        assert!(colonne_tva_imprimee(
            hors_inscription(&hors()),
            un_positif()
        ));
        // Critère 4 : année non réglée, tout à 0 → colonne.
        assert!(colonne_tva_imprimee(
            hors_inscription(&annee_non_reglee()),
            zero()
        ));
        // Critère 3 : assujetti, tout à 0 → colonne.
        assert!(colonne_tva_imprimee(hors_inscription(&assujetti()), zero()));
        // Aucune ligne chiffrée (que des commentaires) hors inscription → pas de colonne.
        assert!(!colonne_tva_imprimee(true, Vec::<Decimal>::new()));
        // Comparaison en valeur : 8.1 = 8.10, et un taux infime reste positif.
        assert!(colonne_tva_imprimee(true, [dec!(8.1)]));
        assert!(colonne_tva_imprimee(true, [dec!(0.01)]));
    }

    /// Implication (cas rare de la ligne de montant nul), lue par sa contraposée : dès que
    /// le pied a un groupe à taux positif, la colonne s'imprime — jamais de TVA sans
    /// colonne. Les jeux couvrent les deux côtés (pied à taux positif, colonne absente),
    /// compté à la fin, pour que le test ne soit pas vrai à vide.
    #[test]
    fn un_taux_positif_au_pied_imprime_la_colonne() {
        use crate::accounting::pied::{ArrondiPied, LignePied, pied};
        use crate::accounting::vat_documents::VatRounding;
        use rust_decimal_macros::dec;
        let jeux: Vec<Vec<LignePied>> = vec![
            vec![LignePied::net(dec!(100), dec!(0))],
            vec![
                LignePied::net(dec!(100), dec!(0)),
                LignePied::net(dec!(0), dec!(0.00)),
                LignePied::net(dec!(-20), dec!(0)),
            ],
            vec![],
            vec![LignePied::net(dec!(100), dec!(8.10))],
            vec![
                LignePied::net(dec!(100), dec!(0)),
                LignePied::net(dec!(50), dec!(2.6)),
            ],
            vec![LignePied::net(dec!(100), dec!(0.5))],
            // Montant nul à 8,10 : colonne, sans groupe positif au pied (sens inoffensif).
            vec![
                LignePied::net(dec!(100), dec!(0)),
                LignePied::net(dec!(0), dec!(8.10)),
            ],
            vec![LignePied::net(dec!(100), dec!(0.004))],
        ];
        let (mut pieds_a_taux_positif, mut sans_colonne) = (0, 0);
        for lignes in &jeux {
            let colonne = colonne_tva_imprimee(true, lignes.iter().map(|l| l.taux));
            if !colonne {
                sans_colonne += 1;
            }
            for regle in [VatRounding::PerRate, VatRounding::PerLine] {
                let p = pied(lignes, regle, ArrondiPied::Calcule { actif: true }).unwrap();
                if p.par_taux.iter().any(|g| g.taux > Decimal::ZERO) {
                    pieds_a_taux_positif += 1;
                    assert!(colonne, "TVA au pied sans colonne : {lignes:?}");
                }
            }
        }
        assert!(pieds_a_taux_positif > 0 && sans_colonne > 0);
    }
}
