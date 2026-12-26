//! Le paiement d'un décompte de TVA déposé — Story tva4b-3 (Epic TVA-4b,
//! conception § 6.2 et § 6.3) : fonctions **pures**, sans I/O.
//!
//! - [`lire_montant_du`] : la grammaire du montant confirmé (`amountDue`) ;
//! - [`montant_de_comparaison`] : **la seule** définition du montant que Kesh a
//!   calculé pour un dépôt (le delta pour un rectificatif) ; l'argument
//!   `acomptes_payes` est l'interface de l'Epic 87 (tous les appelants de la
//!   story passent `None`) ;
//! - [`notices_du_montant`] : les avertissements d'un montant (signaler, jamais
//!   refuser : l'AFC peut accorder ce que Kesh ne connaît pas) ;
//! - [`montants_du_texte`] et [`proposer`] : la proposition de la référence RF
//!   et du montant d'après le PDF du portail — une **proposition**, que
//!   l'utilisateur confirme ;
//! - [`echeance_du_paiement`] et [`statut_du_paiement`] : l'échéance (art. 86
//!   al. 1 LTVA ; un remboursement court dès le dépôt, art. 88 al. 4), le statut
//!   et le premier jour de retard. Aucun intérêt n'est calculé.
//!
//! Aucun nom de code du jeu suisse ; toutes périodicités, méthodes et genres.

use chrono::{Days, NaiveDate};
use rust_decimal::Decimal;
use serde_json::json;

use crate::accounting::vat_annual::{JOURS_DE_REMISE, echeance_de_remise};
use crate::accounting::vat_form::PeriodeCalendaire;
use crate::accounting::vat_returns::{InstantaneDecompte, VatReturnKind, delta_entre_instantanes};
use crate::accounting::vat_settings::VatPeriodicity;
use crate::types::CreditorReference;

// ---------------------------------------------------------------------------
// Le montant confirmé (AC-5 (3))
// ---------------------------------------------------------------------------

/// Chiffres entiers au plus (zéros de tête ôtés) : valeur absolue < 10¹⁵, ce
/// que la colonne `DECIMAL(19,4)` tient.
pub const MONTANT_DU_CHIFFRES_ENTIERS_MAX: usize = 15;
/// Décimales au plus, zéros de fin ignorés.
pub const MONTANT_DU_DECIMALES_MAX: usize = 2;

/// Pourquoi un `amountDue` est refusé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotifMontantDu {
    /// Pas un décimal (`-`? chiffres, puis `.` et chiffres facultatifs).
    Invalide,
    /// Plus de deux décimales.
    Echelle,
    /// Valeur absolue ≥ 10¹⁵.
    TropGrand,
}

/// Le montant confirmé, lu **sur le texte** avant toute conversion
/// (grammaire de `parse_decimal` du relevé saisi à la main, bornes propres) :
/// blancs de bord retirés, `-` facultatif, un ou plusieurs chiffres, puis
/// facultativement `.` et un ou plusieurs chiffres. `-0` vaut zéro, sans signe.
pub fn lire_montant_du(texte: &str) -> Result<Decimal, MotifMontantDu> {
    let s = texte.trim();
    let (negatif, sans_signe) = match s.strip_prefix('-') {
        Some(reste) => (true, reste),
        None => (false, s),
    };
    let (entier, decimales) = match sans_signe.split_once('.') {
        Some((e, f)) => (e, Some(f)),
        None => (sans_signe, None),
    };
    let chiffres = |p: &str| !p.is_empty() && p.bytes().all(|c| c.is_ascii_digit());
    if !chiffres(entier) || decimales.is_some_and(|f| !chiffres(f)) {
        return Err(MotifMontantDu::Invalide);
    }
    let entier = entier.trim_start_matches('0');
    if entier.len() > MONTANT_DU_CHIFFRES_ENTIERS_MAX {
        return Err(MotifMontantDu::TropGrand);
    }
    let decimales = decimales.unwrap_or("").trim_end_matches('0');
    if decimales.len() > MONTANT_DU_DECIMALES_MAX {
        return Err(MotifMontantDu::Echelle);
    }
    let entier = if entier.is_empty() { "0" } else { entier };
    let canonique = if decimales.is_empty() {
        entier.to_string()
    } else {
        format!("{entier}.{decimales}")
    };
    let valeur = Decimal::from_str_exact(&canonique).map_err(|_| MotifMontantDu::Invalide)?;
    Ok(if negatif && !valeur.is_zero() {
        -valeur
    } else {
        valeur
    })
}

/// Un montant en chaîne à deux décimales, zéro sans signe (params et audit) :
/// la règle commune de `types::format_two_decimals` (arrondi au centime, puis
/// deux décimales). Les montants d'ici en ont déjà deux au plus.
pub fn montant_en_texte(m: Decimal) -> String {
    crate::types::format_two_decimals(m)
}

// ---------------------------------------------------------------------------
// Le montant de comparaison (AC-9)
// ---------------------------------------------------------------------------

/// Sur quoi se compare le montant confirmé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseDeComparaison {
    /// Le montant du décompte lui-même (`initial`, `annual`).
    Return,
    /// La différence avec la version remplacée (`correction`).
    Delta,
}

impl BaseDeComparaison {
    /// `return` ou `delta`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Return => "return",
            Self::Delta => "delta",
        }
    }
}

/// Le montant calculé par Kesh pour un dépôt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparaison {
    pub basis: BaseDeComparaison,
    /// Signé : positif dû à l'AFC, négatif remboursé.
    pub computed_amount_due: Decimal,
    /// Pour un rectificatif, le total de la période (`payable_rounded` de la
    /// version) ; `None` sinon.
    pub period_total: Option<Decimal>,
    /// Les acomptes payés déduits (Story 87-5a) : `Some(total)` — `Some(0)`
    /// sans acompte payé — pour la seule version initiale retenue d'une année
    /// annuelle (`paiement_tva::comparaison_de`), `None` pour toute autre.
    pub instalments_paid: Option<Decimal>,
}

/// Le montant de comparaison d'une version — **seule** définition :
///
/// - `initial`, `annual` : `payable_rounded` de l'instantané (arrondi aux 5
///   centimes compris ; une concordance porte déjà le delta) ;
/// - `correction` : `payable_rounded` de la version moins celui de la version
///   remplacée (`delta_entre_instantanes`), le total de la période à part ;
/// - `acomptes_payes` (`Some`, `initial` seulement) : déduits, le résultat
///   pouvant devenir négatif (l'AFC rembourse le trop-versé).
///
/// Erreur (un invariant, jamais un repli) : une correction sans version
/// remplacée, ou des acomptes sur un autre genre qu'`initial`.
pub fn montant_de_comparaison(
    kind: VatReturnKind,
    instantane: &InstantaneDecompte,
    remplacee: Option<&InstantaneDecompte>,
    acomptes_payes: Option<Decimal>,
) -> Result<Comparaison, String> {
    if acomptes_payes.is_some() && kind != VatReturnKind::Initial {
        return Err(format!(
            "acomptes payés sur un décompte de genre {kind} : seul un décompte initial en porte"
        ));
    }
    match kind {
        VatReturnKind::Initial | VatReturnKind::Annual => {
            let total = instantane.totals.payable_rounded;
            Ok(Comparaison {
                basis: BaseDeComparaison::Return,
                computed_amount_due: total - acomptes_payes.unwrap_or(Decimal::ZERO),
                period_total: None,
                instalments_paid: acomptes_payes,
            })
        }
        VatReturnKind::Correction => {
            let remplacee =
                remplacee.ok_or_else(|| "un rectificatif sans version remplacée".to_string())?;
            let delta = delta_entre_instantanes(remplacee, instantane);
            Ok(Comparaison {
                basis: BaseDeComparaison::Delta,
                computed_amount_due: delta.totals.payable_rounded.delta,
                period_total: Some(instantane.totals.payable_rounded),
                instalments_paid: None,
            })
        }
    }
}

// ---------------------------------------------------------------------------
// Les avertissements (AC-9, AC-15)
// ---------------------------------------------------------------------------

/// Le montant confirmé diffère du montant calculé.
pub const NOTICE_AMOUNT_DUE_DIFFERS: &str = "VAT_AMOUNT_DUE_DIFFERS";
/// Un rectificatif confirmé au total de la période plutôt qu'à la différence.
pub const NOTICE_AMOUNT_DUE_EQUALS_PERIOD_TOTAL: &str = "VAT_AMOUNT_DUE_EQUALS_PERIOD_TOTAL";
/// Un montant à payer sans référence RF.
pub const NOTICE_RF_REFERENCE_MISSING: &str = "VAT_RF_REFERENCE_MISSING";
/// Aucun PDF du portail n'est joint au décompte.
pub const NOTICE_PAYMENT_NO_PORTAL_PDF: &str = "VAT_PAYMENT_NO_PORTAL_PDF";
/// Une pièce du portail est illisible (absente, altérée, PDF illisible).
pub const NOTICE_PAYMENT_DOCUMENT_UNREADABLE: &str = "VAT_PAYMENT_DOCUMENT_UNREADABLE";

/// La liste close des notices du paiement, dans l'ordre où elles sont rendues
/// (distincte de celle de 84-4a).
pub const NOTICES_DU_PAIEMENT: [&str; 5] = [
    NOTICE_AMOUNT_DUE_DIFFERS,
    NOTICE_AMOUNT_DUE_EQUALS_PERIOD_TOTAL,
    NOTICE_RF_REFERENCE_MISSING,
    NOTICE_PAYMENT_NO_PORTAL_PDF,
    NOTICE_PAYMENT_DOCUMENT_UNREADABLE,
];

/// Un avertissement : son code et ses paramètres (montants en chaînes) ; le
/// message est traduit par l'API.
pub type Avis = (&'static str, serde_json::Value);

/// Les avertissements d'un montant `montant` (signé) et d'une référence `rf`,
/// contre `comparaison` — une seule fonction pour la confirmation et la
/// proposition. Égalité décimale, l'échelle ignorée ; un signe contraire est
/// un écart.
pub fn notices_du_montant(
    montant: Decimal,
    rf: Option<&str>,
    comparaison: &Comparaison,
) -> Vec<Avis> {
    let mut avis = Vec::new();
    let calcule = comparaison.computed_amount_due;
    if montant != calcule {
        avis.push((
            NOTICE_AMOUNT_DUE_DIFFERS,
            json!({
                "amountDue": montant_en_texte(montant),
                "computedAmountDue": montant_en_texte(calcule),
                "difference": montant_en_texte(montant - calcule),
                "basis": comparaison.basis.as_str(),
            }),
        ));
        if let Some(total) = comparaison.period_total
            && montant == total
        {
            avis.push((
                NOTICE_AMOUNT_DUE_EQUALS_PERIOD_TOTAL,
                json!({
                    "amountDue": montant_en_texte(montant),
                    "periodTotal": montant_en_texte(total),
                    "computedAmountDue": montant_en_texte(calcule),
                }),
            ));
        }
    }
    if montant > Decimal::ZERO && rf.is_none() {
        avis.push((
            NOTICE_RF_REFERENCE_MISSING,
            json!({ "amountDue": montant_en_texte(montant) }),
        ));
    }
    avis
}

// ---------------------------------------------------------------------------
// Les montants d'un texte (AC-16)
// ---------------------------------------------------------------------------

/// Les mots qui désignent la ligne d'un montant (comparés sans casse).
pub const MOTS_DU_MONTANT: [&str; 6] = ["montant", "betrag", "importo", "amount", "total", "chf"];

/// Les séparateurs de milliers admis.
const SEPARATEURS_DE_MILLIERS: [char; 5] = ['\'', '’', '\u{00A0}', '\u{202F}', ' '];

/// Les montants d'une ligne, en valeur absolue : deux décimales exactement
/// (séparateur `.` ou `,`), partie entière de 1 à 15 chiffres nus ou groupée
/// par milliers (`1` à `3` chiffres puis groupes de trois, au même séparateur
/// `'`, `’`, U+00A0, U+202F ou espace) ; non collé à un chiffre ni à un `.`, `,`
/// ou une apostrophe qui suit un chiffre, et non suivi d'un chiffre ni d'un
/// `.`/`,` suivi d'un chiffre (une date n'est pas un montant). Le point des
/// milliers n'est pas lu : ambigu, la proposition rend alors « aucun ».
///
/// L'espace ordinaire sépare aussi des mots d'un nombre (« Page 3 100.00 ») :
/// un montant groupé par des espaces ordinaires rend **aussi** la lecture nue
/// de son dernier groupe (`3100.00` et `100.00`), si bien que la proposition
/// les dit ambigus, sauf égalité au montant calculé (revue de code P1, L2) ;
/// la queue d'un groupe qui commence par `0` n'est pas lue (« 10 000.00 » ne
/// rend pas `0.00`, revue de code P2, L2).
pub fn montants_du_texte(ligne: &str) -> Vec<Decimal> {
    montants_lus(ligne).into_iter().map(|(v, _)| v).collect()
}

/// Comme [`montants_du_texte`], et dit pour chaque montant s'il est la **queue**
/// (lecture nue du dernier groupe) d'un montant groupé par des espaces
/// ordinaires : une lecture possible, non certaine.
fn montants_lus(ligne: &str) -> Vec<(Decimal, bool)> {
    let c: Vec<char> = ligne.chars().collect();
    let mut montants = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if !c[i].is_ascii_digit() || !debut_admis(&c, i) {
            i += 1;
            continue;
        }
        match lire_un_montant(&c, i) {
            Some((valeur, fin, dernier_groupe)) => {
                montants.push((valeur, false));
                montants.extend(dernier_groupe.map(|v| (v, true)));
                i = fin;
            }
            None => i += 1,
        }
    }
    montants
}

/// `true` si un montant peut commencer à `i` : ni chiffre avant, ni `.`, `,`
/// ou apostrophe collé à un chiffre.
fn debut_admis(c: &[char], i: usize) -> bool {
    if i == 0 {
        return true;
    }
    let avant = c[i - 1];
    if avant.is_ascii_digit() {
        return false;
    }
    let colle = matches!(avant, '.' | ',' | '\'' | '’');
    !(colle && i >= 2 && c[i - 2].is_ascii_digit())
}

/// Le montant qui commence à `i` (un chiffre), l'indice qui le suit et, pour
/// un montant groupé par des espaces ordinaires, la lecture nue de son dernier
/// groupe.
fn lire_un_montant(c: &[char], i: usize) -> Option<(Decimal, usize, Option<Decimal>)> {
    let mut j = i;
    while j < c.len() && c[j].is_ascii_digit() {
        j += 1;
    }
    let tete: String = c[i..j].iter().collect();
    // (a) partie entière nue.
    if tete.len() <= MONTANT_DU_CHIFFRES_ENTIERS_MAX
        && let Some((valeur, fin)) = decimales(c, j, &tete)
    {
        return Some((valeur, fin, None));
    }
    // (b) groupée par milliers, au même séparateur.
    if tete.len() > 3 {
        return None;
    }
    let sep = *c.get(j)?;
    if !SEPARATEURS_DE_MILLIERS.contains(&sep) {
        return None;
    }
    let mut entier = tete;
    let mut k = j;
    while c.get(k) == Some(&sep)
        && (1..=3).all(|n| c.get(k + n).is_some_and(|x| x.is_ascii_digit()))
        && !c.get(k + 4).is_some_and(|x| x.is_ascii_digit())
    {
        entier.extend(&c[k + 1..k + 4]);
        k += 4;
        if entier.len() > MONTANT_DU_CHIFFRES_ENTIERS_MAX {
            return None;
        }
    }
    if k == j {
        return None;
    }
    let (valeur, fin) = decimales(c, k, &entier)?;
    // Un groupe qui commence par 0 ne s'écrit jamais comme montant nu : pas de queue.
    let dernier_groupe = if sep == ' ' && c[k - 3] != '0' {
        let groupe: String = c[k - 3..k].iter().collect();
        decimales(c, k, &groupe).map(|(v, _)| v)
    } else {
        None
    };
    Some((valeur, fin, dernier_groupe))
}

/// Le séparateur décimal à `k`, deux chiffres exactement, et la fin admise.
fn decimales(c: &[char], k: usize, entier: &str) -> Option<(Decimal, usize)> {
    let chiffre = |n: usize| c.get(n).is_some_and(|x| x.is_ascii_digit());
    if !matches!(c.get(k), Some('.' | ',')) || !chiffre(k + 1) || !chiffre(k + 2) {
        return None;
    }
    let fin = k + 3;
    if chiffre(fin) || (matches!(c.get(fin), Some('.' | ',')) && chiffre(fin + 1)) {
        return None;
    }
    let texte = format!("{entier}.{}{}", c[k + 1], c[k + 2]);
    Decimal::from_str_exact(&texte).ok().map(|v| (v, fin))
}

// ---------------------------------------------------------------------------
// La proposition (AC-15)
// ---------------------------------------------------------------------------

/// Ce qu'une QR-facture d'une pièce a donné (montant déjà filtré en CHF par
/// l'appelant).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrLue {
    pub reference_scor: Option<String>,
    pub amount: Option<Decimal>,
}

/// La lecture d'une pièce `portal_pdf` lisible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LecturePiece {
    pub document_id: i64,
    pub qr: Option<QrLue>,
    /// Le texte de chaque page lue.
    pub pages: Vec<String>,
}

/// Le statut d'une valeur proposée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatutProposition {
    Proposed,
    Ambiguous,
    NotFound,
}

impl StatutProposition {
    /// `proposed`, `ambiguous`, `not_found`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Ambiguous => "ambiguous",
            Self::NotFound => "not_found",
        }
    }
}

/// D'où vient une valeur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceProposition {
    QrBill,
    Text,
}

impl SourceProposition {
    /// `qr_bill` ou `text`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::QrBill => "qr_bill",
            Self::Text => "text",
        }
    }
}

/// Le sens du montant proposé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Payment,
    Refund,
}

impl Direction {
    /// `payment` ou `refund`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Payment => "payment",
            Self::Refund => "refund",
        }
    }
}

/// Une valeur trouvée, sa source et sa pièce.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidat<T> {
    pub value: T,
    pub source: SourceProposition,
    pub document_id: i64,
}

/// La référence proposée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceProposee {
    pub status: StatutProposition,
    pub value: Option<CreditorReference>,
    pub source: Option<SourceProposition>,
    pub document_id: Option<i64>,
    pub candidates: Vec<Candidat<CreditorReference>>,
}

/// Le montant proposé (`value` signé).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MontantPropose {
    pub status: StatutProposition,
    pub value: Option<Decimal>,
    pub direction: Direction,
    pub source: Option<SourceProposition>,
    pub document_id: Option<i64>,
    pub matches_computed: bool,
    /// En valeur absolue (le PDF ne porte pas de signe).
    pub candidates: Vec<Candidat<Decimal>>,
}

/// La proposition complète, et ses avertissements.
#[derive(Debug, Clone, PartialEq)]
pub struct PropositionPaiement {
    pub reference: ReferenceProposee,
    pub montant: MontantPropose,
    pub avis: Vec<Avis>,
}

/// Ajoute `c` s'il n'est pas déjà là (par valeur ; le premier garde sa source).
fn ajouter<T: PartialEq>(liste: &mut Vec<Candidat<T>>, c: Candidat<T>) {
    if !liste.iter().any(|x| x.value == c.value) {
        liste.push(c);
    }
}

/// La proposition de la référence RF et du montant, pure et déterministe :
///
/// 1. références : la SCOR valide de chaque QR-facture, puis celles du texte de
///    chaque page ; une seule → proposée, plusieurs → ambiguë, aucune → non
///    trouvée ;
/// 2. montants : celui d'une QR-facture (en CHF) prime ; sinon ceux du texte
///    des seules pages qui portent une référence, sur les lignes d'un mot de
///    [`MOTS_DU_MONTANT`] ou de la référence ; un seul → proposé ; plusieurs →
///    celui qui égale `|computed_amount_due|` s'il est seul — et n'est pas la
///    seule queue d'un montant groupé par des espaces —, sinon ambigus ;
/// 3. signe : une référence proposée → paiement ; sinon le signe du calcul ;
/// 4. avertissements : [`notices_du_montant`] du montant proposé (sans
///    `VAT_RF_REFERENCE_MISSING` quand la référence est ambiguë), l'absence de
///    toute pièce, une notice par pièce illisible (`illisibles` :
///    `(document_id, raison)`).
///
/// Elle n'écrit rien : la confirmer est un `PUT …/payment`.
pub fn proposer(
    lectures: &[LecturePiece],
    illisibles: &[(i64, &'static str)],
    comparaison: &Comparaison,
) -> PropositionPaiement {
    // 1. Références : les QR-factures d'abord (leur source prime).
    let mut refs: Vec<Candidat<CreditorReference>> = Vec::new();
    for l in lectures {
        if let Some(r) =
            l.qr.as_ref()
                .and_then(|q| q.reference_scor.as_deref())
                .and_then(|s| CreditorReference::parse(s).ok())
        {
            ajouter(
                &mut refs,
                Candidat {
                    value: r,
                    source: SourceProposition::QrBill,
                    document_id: l.document_id,
                },
            );
        }
    }
    // Les pages qui portent une référence (la partie paiement), par pièce.
    let mut pages_de_paiement: Vec<(i64, &str)> = Vec::new();
    for l in lectures {
        for page in &l.pages {
            let trouvees = CreditorReference::trouver_dans(page);
            if !trouvees.is_empty() {
                pages_de_paiement.push((l.document_id, page.as_str()));
            }
            for r in trouvees {
                ajouter(
                    &mut refs,
                    Candidat {
                        value: r,
                        source: SourceProposition::Text,
                        document_id: l.document_id,
                    },
                );
            }
        }
    }
    let reference = match refs.as_slice() {
        [] => ReferenceProposee {
            status: StatutProposition::NotFound,
            value: None,
            source: None,
            document_id: None,
            candidates: Vec::new(),
        },
        [seule] => ReferenceProposee {
            status: StatutProposition::Proposed,
            value: Some(seule.value.clone()),
            source: Some(seule.source),
            document_id: Some(seule.document_id),
            candidates: refs.clone(),
        },
        _ => ReferenceProposee {
            status: StatutProposition::Ambiguous,
            value: None,
            source: None,
            document_id: None,
            candidates: refs,
        },
    };

    // 2. Montants : la QR-facture prime.
    let mut montants: Vec<Candidat<Decimal>> = Vec::new();
    for l in lectures {
        if let Some(m) = l.qr.as_ref().and_then(|q| q.amount) {
            ajouter(
                &mut montants,
                Candidat {
                    value: m.abs(),
                    source: SourceProposition::QrBill,
                    document_id: l.document_id,
                },
            );
        }
    }
    // Les valeurs lues seulement comme queue d'un montant groupé par des espaces.
    let mut queues: Vec<Decimal> = Vec::new();
    if montants.is_empty() {
        for (document_id, page) in &pages_de_paiement {
            for ligne in page.lines() {
                let minuscule = ligne.to_lowercase();
                let designe = MOTS_DU_MONTANT.iter().any(|m| minuscule.contains(m))
                    || !CreditorReference::trouver_dans(ligne).is_empty();
                if !designe {
                    continue;
                }
                for (m, queue) in montants_lus(ligne) {
                    if !queue {
                        queues.retain(|q| *q != m);
                    } else if !montants.iter().any(|x| x.value == m) {
                        queues.push(m);
                    }
                    ajouter(
                        &mut montants,
                        Candidat {
                            value: m,
                            source: SourceProposition::Text,
                            document_id: *document_id,
                        },
                    );
                }
            }
        }
    }
    let calcule_abs = comparaison.computed_amount_due.abs();
    let retenu: Option<Candidat<Decimal>> = match montants.as_slice() {
        [] => None,
        [seul] => Some(seul.clone()),
        _ => {
            let egaux: Vec<&Candidat<Decimal>> =
                montants.iter().filter(|m| m.value == calcule_abs).collect();
            match egaux.as_slice() {
                // L'égalité ne départage pas en faveur d'une queue : lue seule
                // d'un montant plus grand, elle serait proposée sans notice
                // d'écart (revue de code P2, L3) ; l'utilisateur choisit.
                [un] if !queues.contains(&un.value) => Some((*un).clone()),
                _ => None,
            }
        }
    };

    // 3. Signe.
    let direction = if reference.status == StatutProposition::Proposed
        || comparaison.computed_amount_due >= Decimal::ZERO
    {
        Direction::Payment
    } else {
        Direction::Refund
    };
    let signe = |v: Decimal| match direction {
        Direction::Payment => v,
        Direction::Refund => -v,
    };
    let status = match (&retenu, montants.len()) {
        (Some(_), _) => StatutProposition::Proposed,
        (None, 0) => StatutProposition::NotFound,
        (None, _) => StatutProposition::Ambiguous,
    };
    let montant = MontantPropose {
        status,
        value: retenu.as_ref().map(|m| signe(m.value)),
        direction,
        source: retenu.as_ref().map(|m| m.source),
        document_id: retenu.as_ref().map(|m| m.document_id),
        matches_computed: retenu.as_ref().is_some_and(|m| m.value == calcule_abs),
        candidates: montants,
    };

    // 4. Avertissements.
    let mut avis = Vec::new();
    if let Some(v) = montant.value {
        avis.extend(
            notices_du_montant(v, reference.value.as_ref().map(|r| r.as_str()), comparaison)
                .into_iter()
                // Une référence ambiguë n'est pas absente : ses candidates sont
                // listées, l'utilisateur choisit (revue de code P1, L1).
                .filter(|(code, _)| {
                    *code != NOTICE_RF_REFERENCE_MISSING
                        || reference.status == StatutProposition::NotFound
                }),
        );
    }
    if lectures.is_empty() && illisibles.is_empty() {
        avis.push((NOTICE_PAYMENT_NO_PORTAL_PDF, json!({})));
    }
    for (document_id, raison) in illisibles {
        avis.push((
            NOTICE_PAYMENT_DOCUMENT_UNREADABLE,
            json!({ "documentId": document_id, "reason": raison }),
        ));
    }
    PropositionPaiement {
        reference,
        montant,
        avis,
    }
}

// ---------------------------------------------------------------------------
// L'échéance et le statut (AC-21, AC-22)
// ---------------------------------------------------------------------------

/// L'échéance du paiement d'un décompte déposé — **seule** définition :
/// `annual` → aucune (l'AFC la fixe dans sa facture) ; montant nul → aucune ;
/// montant dû (`initial`, `correction`) → l'échéance de remise de la période
/// ([`echeance_de_remise`], art. 86 al. 1 LTVA ; un rectificatif garde celle de
/// sa période) ; remboursement → `depose_le` + 60 jours (art. 88 al. 4).
/// `montant` : le montant confirmé s'il est posé, sinon le montant calculé.
pub fn echeance_du_paiement(
    kind: VatReturnKind,
    periode: &PeriodeCalendaire,
    periodicite: VatPeriodicity,
    montant: Decimal,
    depose_le: NaiveDate,
) -> Option<NaiveDate> {
    if kind == VatReturnKind::Annual || montant.is_zero() {
        return None;
    }
    if montant > Decimal::ZERO {
        Some(echeance_de_remise(periode, periodicite))
    } else {
        Some(depose_le + Days::new(JOURS_DE_REMISE))
    }
}

/// Le statut du paiement : liste close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatutPaiement {
    Open,
    Paid,
    Overdue,
    NothingDue,
}

impl StatutPaiement {
    /// `open`, `paid`, `overdue`, `nothing_due`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Paid => "paid",
            Self::Overdue => "overdue",
            Self::NothingDue => "nothing_due",
        }
    }
}

/// Le statut et le premier jour de retard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatutDuPaiement {
    pub status: StatutPaiement,
    pub interest_from: Option<NaiveDate>,
}

/// Le statut au jour `aujourd_hui` : rapproché → `paid` (Kesh ignore si le
/// paiement est venu tard) ; montant nul → `nothing_due` ; jour strictement
/// après l'échéance → `overdue`, intérêt dès le lendemain de l'échéance ;
/// sinon `open`. Aucun montant d'intérêt n'est calculé.
pub fn statut_du_paiement(
    rapproche: bool,
    montant: Decimal,
    echeance: Option<NaiveDate>,
    aujourd_hui: NaiveDate,
) -> StatutDuPaiement {
    let (status, interest_from) = if rapproche {
        (StatutPaiement::Paid, None)
    } else if montant.is_zero() {
        (StatutPaiement::NothingDue, None)
    } else {
        match echeance {
            Some(e) if aujourd_hui > e => (StatutPaiement::Overdue, e.succ_opt()),
            _ => (StatutPaiement::Open, None),
        }
    };
    StatutDuPaiement {
        status,
        interest_from,
    }
}

#[cfg(test)]
#[path = "vat_payment_tests.rs"]
mod tests;
