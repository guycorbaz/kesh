//! Story 87-3a — la **transition convenu ↔ reçu** (art. 106 OTVA), en logique
//! pure : le sens du changement de mode entre deux années, les corrections à
//! écrire sur les créances et les dettes ouvertes au 31 décembre, et la forme
//! canonique de la proposition (son empreinte se calcule dans `kesh-api`, le cœur
//! n'a pas `sha2`).
//!
//! Conception § 2.3 : « sur les créances et dettes ouvertes au 31 décembre, le
//! transfert entre comptes différés et comptes de TVA ». Le sens exact (fiche,
//! C-3a-1) :
//!
//! - **convenu → reçu** : la TVA de la part encore due, déjà déclarée en convenu,
//!   est **retirée** du compte de TVA de la ligne d'origine et portée au compte
//!   différé — l'**inverse** d'un transfert de 87-2a (C-3a-2) ; la pièce a ensuite
//!   un reste différé, que son règlement transfère ;
//! - **reçu → convenu** : le reste différé **entier** est transféré (un transfert
//!   de 87-2a, `regle = du_avant = du`, [`Issue::Encaissee`]) ; le règlement de la
//!   pièce n'écrit ensuite aucun transfert.
//!
//! Le module des transitions de **méthode** (art. 79, 81 et 107 OTVA) n'est pas
//! celui-ci : [`transition_de_methode`] en est le point d'entrée nommé, non servi
//! (C-3a-18, C-0-19). Aucune I/O.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use chrono::NaiveDate;
use rust_decimal::Decimal;

use super::vat::au_prorata;
use super::vat_codes::VatMethod;
use super::vat_lines::VatLineRole;
use super::vat_settings::{ReglageAnnee, VatConsideration};
use super::vat_transfert::{
    Cote, EntreeTransfert, Issue, PartImposee, PartSansImpot, RestesDuCote, Transfert, au_centime,
    calculer_transfert,
};

/// Le sens d'un changement de mode (`direction` du contrat).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensTransition {
    /// `N − 1` en contre-prestations convenues, `N` en reçues.
    ConvenuVersRecu,
    /// `N − 1` en reçues, `N` en convenues.
    RecuVersConvenu,
}

impl SensTransition {
    /// La valeur du contrat (`agreed_to_received`, `received_to_agreed`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ConvenuVersRecu => "agreed_to_received",
            Self::RecuVersConvenu => "received_to_agreed",
        }
    }
}

/// Pourquoi aucune transition ne se propose pour l'année (`reason`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NonApplicable {
    /// L'année portée n'est pas réglée : `N` → `year_not_set`, `N − 1` →
    /// `previous_year_not_set`.
    AnneeNonReglee(i32),
    /// Même mode les deux années (`same_consideration`).
    MemeMode,
    /// L'une des deux années n'est pas en méthode effective (TDFN, taux
    /// forfaitaire, changement de méthode) : petit epic dédié (`method_not_served`,
    /// C-3a-18).
    MethodeNonServie,
}

impl NonApplicable {
    /// La valeur de `reason` pour la transition de l'année `n`.
    pub fn reason(self, n: i32) -> &'static str {
        match self {
            Self::AnneeNonReglee(y) if y == n => "year_not_set",
            Self::AnneeNonReglee(_) => "previous_year_not_set",
            Self::MemeMode => "same_consideration",
            Self::MethodeNonServie => "method_not_served",
        }
    }
}

/// Le sens de la transition de `n_moins_1` vers `n` (AC-1, AC-3), l'année `n`
/// donnée pour nommer celle qui manque. Ordre des refus : `N` non réglée, `N − 1`
/// non réglée, même méthode et même mode (rien ne change, quelle que soit la
/// méthode), méthode non effective (l'une ou l'autre), même mode.
///
/// Story 87-3b (revue P1, M-3) : sans le troisième rang, deux années TDFN ou au
/// taux forfaitaire identiques rendaient `method_not_served`, et l'écran
/// annonçait chaque année une transition « pas encore proposée » qui n'était pas
/// due.
pub fn sens_de_la_transition(
    annee: i32,
    n_moins_1: Option<&ReglageAnnee>,
    n: Option<&ReglageAnnee>,
) -> Result<SensTransition, NonApplicable> {
    let n = n.ok_or(NonApplicable::AnneeNonReglee(annee))?;
    let p = n_moins_1.ok_or(NonApplicable::AnneeNonReglee(annee - 1))?;
    if p.method == n.method && p.consideration == n.consideration {
        return Err(NonApplicable::MemeMode);
    }
    if p.method != VatMethod::Effective || n.method != VatMethod::Effective {
        return Err(NonApplicable::MethodeNonServie);
    }
    match (p.consideration, n.consideration) {
        (VatConsideration::Agreed, VatConsideration::Received) => {
            Ok(SensTransition::ConvenuVersRecu)
        }
        (VatConsideration::Received, VatConsideration::Agreed) => {
            Ok(SensTransition::RecuVersConvenu)
        }
        _ => Err(NonApplicable::MemeMode),
    }
}

/// **Transitions de méthode** (art. 79, 81 et 107 OTVA) et TDFN en reçu : non
/// servies — petit epic dédié après les Epics 86 et 87 (fichier d'epic, « Hors
/// epic » ; C-0-19, C-3a-18). Point d'entrée nommé, sans numéro d'epic : l'epic
/// dédié branche son calcul derrière ce nom (paramètres fixés par lui). Rend
/// toujours [`NonApplicable::MethodeNonServie`].
pub fn transition_de_methode(
    _n_moins_1: Option<&ReglageAnnee>,
    _n: Option<&ReglageAnnee>,
) -> Result<Proposition, NonApplicable> {
    Err(NonApplicable::MethodeNonServie)
}

/// Le genre d'une pièce ouverte (`kind` du contrat).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GenrePiece {
    /// Facture client (`invoice`).
    Facture,
    /// Facture fournisseur (`supplierInvoice`).
    FactureFournisseur,
}

impl GenrePiece {
    /// La valeur du contrat.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Facture => "invoice",
            Self::FactureFournisseur => "supplierInvoice",
        }
    }

    /// Le côté naturel de la pièce (sens de ses bases).
    pub fn cote(self) -> Cote {
        match self {
            Self::Facture => Cote::Vente,
            Self::FactureFournisseur => Cote::Achat,
        }
    }
}

/// Une pièce : genre et identifiant (le pendant pur de `PieceRef` du dépôt).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PieceTransition {
    pub genre: GenrePiece,
    pub id: i64,
}

/// Une ligne codée `tax` ou `base` de l'écriture d'origine de la pièce.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneDeLaPiece {
    pub code_id: i64,
    pub compte_id: i64,
    /// [`VatLineRole::Tax`] ou [`VatLineRole::Base`] (les autres rôles ne sont
    /// pas lus dans `ventes`).
    pub role: VatLineRole,
    /// Le côté de la ligne : pour une ligne `tax`, celui du rôle de son compte
    /// (`VatPayable` → vente, sinon achat : une acquisition a les deux) ; pour
    /// une ligne `base`, le côté naturel de la pièce.
    pub cote: Cote,
    /// Le montant, positif dans le sens du côté.
    pub montant: Decimal,
}

/// Une pièce ouverte au 31.12.`N − 1` (AC-1), lue par le dépôt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceOuverte {
    pub piece: PieceTransition,
    pub label: String,
    /// Le reste dû actuel (facture fournisseur ouverte : le TTC).
    pub du: Decimal,
    /// Le montant TTC.
    pub ttc: Decimal,
    /// `true` si au moins une ligne de l'écriture d'origine porte un `vat_role`,
    /// **rôles différés compris** — le seul discriminant d'une pièce non codée
    /// (AC-2).
    pub codee: bool,
    /// Les lignes de rôle `tax` et `base` de l'écriture d'origine (non vides
    /// pour une pièce codée en convenu seulement).
    pub ventes: Vec<LigneDeLaPiece>,
    /// Le reste différé lu par 87-2a, par côté ; vide = aucune ligne différée.
    pub restes: BTreeMap<Cote, RestesDuCote>,
    /// `true` si la lecture du reste a refusé (`VAT_DEFERRED_BALANCE_INCONSISTENT`,
    /// AC-4 de 87-2a) : la pièce est ignorée `inconsistent_remaining`, l'écart se
    /// voit à la concordance.
    pub restes_incoherents: bool,
    /// Story 87-6a1 (AC-10) — `Some` pour une pièce **écrite en reçu** dont les
    /// écritures de transition (somme signée, vivantes et contre-passations
    /// comprises) **sortent** la TVA ou la base du différé : reçu → convenu
    /// passée, non contre-passée. Si le différé porte moins que son reste dû
    /// ([`parts_a_reprendre`] non vide — reste nul, ou part remise au différé par
    /// une annulation d'après la transition, revue P1 M-3), la pièce est signalée
    /// `redeferral_required`, non plus `already_deferred`. `None` pour toute autre
    /// pièce.
    pub sortie_du_differe: Option<SortieDuDiffere>,
}

/// Story 87-6a1 (AC-10) — ce que le dépôt lit d'une pièce écrite en reçu dont une
/// transition reçu → convenu vivante a sorti la TVA du différé.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SortieDuDiffere {
    /// Les lignes **différées** de l'écriture d'origine (`base_deferred`,
    /// `tax_deferred`), jamais celles des écritures de transition : `tax_deferred`
    /// au côté du rôle de son compte différé (`VatPayableDeferred` → vente,
    /// sinon achat pour une facture fournisseur ; toujours vente pour une facture
    /// client), `base_deferred` au côté naturel de la pièce ; montants positifs
    /// dans le sens du côté.
    pub lignes: Vec<LigneDeLaPiece>,
    /// Par (côté, code), le compte de TVA **ordinaire** où la transition vivante
    /// a passé l'impôt (lignes `tax` de ses écritures).
    pub comptes_tva: BTreeMap<(Cote, i64), i64>,
    /// Story 87-6a1 (revue P1, M-3) — par (côté, code), `(base, impôt)` que les
    /// écritures de transition (somme signée) ont **sortis** du différé, positifs ;
    /// la borne de ce que [`parts_a_reprendre`] peut demander de re-différer.
    pub sorties: BTreeMap<(Cote, i64), (Decimal, Decimal)>,
}

/// Story 87-6a1 (AC-10) — une entrée de `toReverse` : la TVA (ou la base, pour un
/// code sans impôt) qu'une transition convenu → reçu aurait dû re-différer, au
/// reste dû actuel, par (côté, code).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartAReprendre {
    pub cote: Cote,
    pub code_id: i64,
    /// Le compte ordinaire où la transition reçu → convenu a passé l'impôt de ce
    /// code de ce côté ; `None` pour un code sans impôt (ou un compte non lu).
    pub compte_tva: Option<i64>,
    /// La base au prorata du reste dû (portée une seule fois, du côté de la ligne
    /// `base_deferred` ; `0` pour l'autre côté d'une acquisition).
    pub base: Decimal,
    /// L'impôt au prorata du reste dû (`0` pour un code sans impôt).
    pub impot: Decimal,
}

/// Story 87-6a1 (AC-10) — `toReverse` d'une pièce signalée : par (côté, code),
/// **l'écart** entre ce que le différé devrait porter au reste dû — les lignes
/// différées de l'écriture d'origine au prorata **une seule fois**
/// (`au_prorata(x, ttc, du)`, reste dû actuel, au centime) — et ce qu'il porte
/// (`p.restes`), borné par ce que les transitions en ont sorti
/// ([`SortieDuDiffere::sorties`]) et jamais négatif ; triées par (code, côté).
/// Une entrée nulle (base et impôt) n'est pas rendue.
///
/// Revue P1 (M-3) : le reste nul (la pièce transitionnée telle quelle) en est le
/// cas particulier — l'écart y vaut le prorata entier ; un encaissement d'avant la
/// transition annulé après elle remet une part au différé, et l'écart n'est plus
/// que la part que la transition a déclarée. Un écart négatif (le différé porte
/// plus que le prorata) n'est pas signalé ; à l'arrondi près, l'écart peut
/// valoir un centime (angle mort A-8).
pub fn parts_a_reprendre(p: &PieceOuverte, s: &SortieDuDiffere) -> Vec<PartAReprendre> {
    if p.ttc <= Decimal::ZERO || p.du <= Decimal::ZERO {
        return Vec::new();
    }
    let mut sommes: BTreeMap<(i64, Cote), (Decimal, Decimal)> = BTreeMap::new();
    for l in &s.lignes {
        let e = sommes
            .entry((l.code_id, l.cote))
            .or_insert((Decimal::ZERO, Decimal::ZERO));
        match l.role {
            VatLineRole::BaseDeferred => e.0 += l.montant,
            VatLineRole::TaxDeferred => e.1 += l.montant,
            VatLineRole::Base | VatLineRole::Tax => {}
        }
    }
    let part = |x: Decimal| {
        let mut y = au_centime(au_prorata(x, p.ttc, p.du));
        y.rescale(2);
        y
    };
    // Ce que le différé porte, par (code, côté) : `(base, impôt)`.
    let mut portes: BTreeMap<(i64, Cote), (Decimal, Decimal)> = BTreeMap::new();
    for (cote, r) in &p.restes {
        for i in &r.imposes {
            let e = portes.entry((i.code_id, *cote)).or_default();
            e.0 += i.base;
            e.1 += i.impot;
        }
        for x in &r.sans_impot {
            portes.entry((x.code_id, *cote)).or_default().0 += x.base;
        }
    }
    let ecart = |attendu: Decimal, porte: Decimal, sorti: Decimal| {
        let mut y = (attendu - porte).min(sorti).max(Decimal::ZERO);
        y.rescale(2);
        y
    };
    sommes
        .into_iter()
        .filter_map(|((code_id, cote), (base, impot))| {
            let (pb, pi) = portes.get(&(code_id, cote)).copied().unwrap_or_default();
            let (sb, si) = s.sorties.get(&(cote, code_id)).copied().unwrap_or_default();
            let (base, impot) = (ecart(part(base), pb, sb), ecart(part(impot), pi, si));
            if base.is_zero() && impot.is_zero() {
                return None;
            }
            let compte_tva = if impot.is_zero() {
                None
            } else {
                s.comptes_tva.get(&(cote, code_id)).copied()
            };
            Some(PartAReprendre {
                cote,
                code_id,
                compte_tva,
                base,
                impot,
            })
        })
        .collect()
}

impl PieceOuverte {
    /// `true` si un reste différé au moins est non nul.
    pub fn a_un_reste(&self) -> bool {
        self.restes.values().any(|r| !r.est_nul())
    }
}

/// Pourquoi une pièce ouverte n'est pas proposée (`ignored[].reason`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotifIgnore {
    /// Pièce sans code : à recoder d'abord (Epic 82).
    NonCodee,
    /// Pièce qui a déjà un reste différé (convenu → reçu).
    DejaDifferee,
    /// Reste incohérent (refus de 87-2a) : l'écart se voit à la concordance.
    ResteIncoherent,
    /// Story 87-6a1 (AC-10) — pièce écrite en reçu, passée au convenu par une
    /// transition vivante (sa TVA déclarée comme en convenu) et encore ouverte :
    /// Kesh ne la re-diffère pas, il la signale avec la TVA en cause
    /// ([`PieceIgnoree::a_reprendre`]) ; l'automatisation est à la Story 87-7.
    ReDiffererRequis,
}

impl MotifIgnore {
    /// La valeur du contrat.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NonCodee => "not_coded",
            Self::DejaDifferee => "already_deferred",
            Self::ResteIncoherent => "inconsistent_remaining",
            Self::ReDiffererRequis => "redeferral_required",
        }
    }
}

/// Une pièce ouverte non proposée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceIgnoree {
    pub piece: PieceTransition,
    pub label: String,
    pub motif: MotifIgnore,
    /// Story 87-6a1 (AC-10) — `toReverse`, non vide pour le seul motif
    /// [`MotifIgnore::ReDiffererRequis`] (hors forme canonique).
    pub a_reprendre: Vec<PartAReprendre>,
}

/// Un lot de parts = **un appel** de `lignes_de_transfert` (C-3a-20) : un côté,
/// le compte de TVA d'où la TVA est retirée (convenu → reçu, compte de la ligne
/// `tax` d'origine) ou `None` (reçu → convenu : compte désigné ; ou lot sans part
/// imposée).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LotDeParts {
    /// Le côté des lignes (une acquisition a deux côtés).
    pub cote: Cote,
    pub compte_tva_origine: Option<i64>,
    pub parts_imposees: Vec<PartImposee>,
    pub parts_sans_impot: Vec<PartSansImpot>,
}

impl LotDeParts {
    /// Le transfert de 87-2a que le lot écrit (`issue = Encaissee` : toute part
    /// d'une transition est transférée, ou retirée en sens inverse).
    pub fn transfert(&self) -> Transfert {
        Transfert {
            issue: Issue::Encaissee,
            parts_imposees: self.parts_imposees.clone(),
            parts_sans_impot: self.parts_sans_impot.clone(),
        }
    }
}

/// La correction d'une pièce : ses lots, dans l'ordre d'écriture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectionDePiece {
    pub piece: PieceTransition,
    pub label: String,
    pub du: Decimal,
    pub lots: Vec<LotDeParts>,
}

/// La proposition d'une année.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Proposition {
    pub pieces: Vec<CorrectionDePiece>,
    pub ignorees: Vec<PieceIgnoree>,
}

impl Proposition {
    /// `true` si aucune pièce n'est corrigée.
    pub fn est_vide(&self) -> bool {
        self.pieces.is_empty()
    }
}

/// Les comptes cibles **résolus** par le dépôt, `None` quand la résolution
/// refuse (C-3a-16).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ComptesCibles {
    pub tva_due: Option<i64>,
    pub impot_prealable: Option<i64>,
    pub differe_vente: Option<i64>,
    pub differe_achat: Option<i64>,
}

/// Les comptes cibles qu'une proposition exige (AC-6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ComptesRequis {
    pub tva_due: bool,
    pub impot_prealable: bool,
    pub differe_vente: bool,
    pub differe_achat: bool,
}

/// L'identifiant écrit dans une part imposée de convenu → reçu quand le compte
/// différé n'est pas résolu : jamais écrit au grand livre (la confirmation refuse
/// avant, AC-7 étape 4-bis) ; servi `null` à l'aperçu (C-3a-16). Un identifiant
/// de compte vaut au moins 1.
pub const COMPTE_NON_RESOLU: i64 = 0;

/// Les comptes cibles que `proposition` exige : par côté, **seulement** pour un
/// lot qui porte une part imposée — convenu → reçu, le compte différé du côté ;
/// reçu → convenu, le compte de TVA désigné du côté (TVA due pour la vente,
/// impôt préalable pour l'achat). Une pièce aux seuls codes sans impôt n'en exige
/// aucun (C-3a-15).
pub fn comptes_requis(sens: SensTransition, proposition: &Proposition) -> ComptesRequis {
    let mut r = ComptesRequis::default();
    for lot in proposition.pieces.iter().flat_map(|p| &p.lots) {
        if lot.parts_imposees.is_empty() {
            continue;
        }
        match (sens, lot.cote) {
            (SensTransition::ConvenuVersRecu, Cote::Vente) => r.differe_vente = true,
            (SensTransition::ConvenuVersRecu, Cote::Achat) => r.differe_achat = true,
            (SensTransition::RecuVersConvenu, Cote::Vente) => r.tva_due = true,
            (SensTransition::RecuVersConvenu, Cote::Achat) => r.impot_prealable = true,
        }
    }
    r
}

/// Calcule la proposition (AC-1, AC-2) : les pièces triées (genre, id), chacune
/// corrigée, ignorée ou absente.
pub fn proposer(
    sens: SensTransition,
    pieces: &[PieceOuverte],
    comptes: ComptesCibles,
) -> Proposition {
    let mut tri: Vec<&PieceOuverte> = pieces.iter().collect();
    tri.sort_by_key(|p| p.piece);
    let mut sortie = Proposition::default();
    for p in tri {
        let ignorer = |motif| PieceIgnoree {
            piece: p.piece,
            label: p.label.clone(),
            motif,
            a_reprendre: Vec::new(),
        };
        if p.restes_incoherents {
            sortie.ignorees.push(ignorer(MotifIgnore::ResteIncoherent));
            continue;
        }
        let lots = match sens {
            SensTransition::ConvenuVersRecu => {
                if !p.codee {
                    sortie.ignorees.push(ignorer(MotifIgnore::NonCodee));
                    continue;
                }
                // Story 87-6a1 (AC-10) — écrite en reçu, sortie du différé par une
                // transition reçu → convenu vivante, et le différé porte moins que
                // son reste dû (revue P1, M-3 : l'écart, reste nul compris) : sa
                // TVA est déclarée comme en convenu ; Kesh ne la re-diffère pas, il
                // la signale (et n'écrit rien pour elle).
                if !p.restes.is_empty()
                    && let Some(s) = &p.sortie_du_differe
                {
                    let a_reprendre = parts_a_reprendre(p, s);
                    if !a_reprendre.is_empty() {
                        sortie.ignorees.push(PieceIgnoree {
                            a_reprendre,
                            ..ignorer(MotifIgnore::ReDiffererRequis)
                        });
                        continue;
                    }
                }
                // Un reste non nul (transition déjà passée), ou une pièce écrite
                // en différé (lignes différées, aucune ligne `tax`/`base` :
                // reçu → convenu → reçu, revue de l'étape 0, L5) : déjà différée.
                // Une transition contre-passée laisse un reste nul et des lignes
                // `tax`/`base` : la pièce se propose de nouveau.
                if p.a_un_reste() || (!p.restes.is_empty() && p.ventes.is_empty()) {
                    sortie.ignorees.push(ignorer(MotifIgnore::DejaDifferee));
                    continue;
                }
                lots_convenu_vers_recu(p, comptes)
            }
            SensTransition::RecuVersConvenu => {
                if p.restes.is_empty() && !p.codee {
                    sortie.ignorees.push(ignorer(MotifIgnore::NonCodee));
                    continue;
                }
                match lots_recu_vers_convenu(p) {
                    Some(lots) => lots,
                    None => {
                        sortie.ignorees.push(ignorer(MotifIgnore::ResteIncoherent));
                        continue;
                    }
                }
            }
        };
        if lots.is_empty() {
            continue;
        }
        sortie.pieces.push(CorrectionDePiece {
            piece: p.piece,
            label: p.label.clone(),
            du: p.du,
            lots,
        });
    }
    sortie
}

/// Convenu → reçu : la part **encore due** de chaque code, `au_prorata(x, ttc,
/// du)` (arrondi au centime un à un, comme 87-2a), en lots par (côté, compte de
/// la ligne `tax` d'origine) ; les parts sans impôt vont au premier lot du côté
/// naturel, ou dans un lot à part (`compte_tva_origine = None`).
fn lots_convenu_vers_recu(p: &PieceOuverte, comptes: ComptesCibles) -> Vec<LotDeParts> {
    if p.ttc <= Decimal::ZERO || p.du <= Decimal::ZERO {
        return Vec::new();
    }
    let part = |x: Decimal| au_centime(au_prorata(x, p.ttc, p.du));
    let naturel = p.piece.genre.cote();
    // Impôt par (côté, code, compte de TVA) ; base par code et par compte.
    let mut impots: BTreeMap<(Cote, i64), BTreeMap<i64, Decimal>> = BTreeMap::new();
    let mut bases: BTreeMap<i64, BTreeMap<i64, Decimal>> = BTreeMap::new();
    for l in &p.ventes {
        match l.role {
            VatLineRole::Tax => {
                *impots
                    .entry((l.cote, l.code_id))
                    .or_default()
                    .entry(l.compte_id)
                    .or_insert(Decimal::ZERO) += l.montant;
            }
            VatLineRole::Base => {
                *bases
                    .entry(l.code_id)
                    .or_default()
                    .entry(l.compte_id)
                    .or_insert(Decimal::ZERO) += l.montant;
            }
            VatLineRole::BaseDeferred | VatLineRole::TaxDeferred => {}
        }
    }
    let mut lots: BTreeMap<(Cote, Option<i64>), LotDeParts> = BTreeMap::new();
    for ((cote, code_id), par_compte) in &impots {
        let base_code: Decimal = bases
            .get(code_id)
            .map_or(Decimal::ZERO, |b| b.values().copied().sum());
        let impot_code: Decimal = par_compte.values().copied().sum();
        let differe = match cote {
            Cote::Vente => comptes.differe_vente,
            Cote::Achat => comptes.differe_achat,
        }
        .unwrap_or(COMPTE_NON_RESOLU);
        // Un code dont l'impôt est sur plusieurs comptes (rare) : sa base se
        // partage au prorata de l'impôt de chaque compte, le dernier prenant le
        // reste (la somme des bases reste celle du code).
        let n = par_compte.len();
        let mut base_restante = base_code;
        for (k, (compte, impot)) in par_compte.iter().enumerate() {
            let base = if k + 1 == n || impot_code.is_zero() {
                base_restante
            } else {
                au_prorata(base_code, impot_code, *impot)
            };
            base_restante -= base;
            let (pi, pb) = (part(*impot), part(base));
            if pi <= Decimal::ZERO || pb <= Decimal::ZERO {
                continue;
            }
            lots.entry((*cote, Some(*compte)))
                .or_insert_with(|| LotDeParts {
                    cote: *cote,
                    compte_tva_origine: Some(*compte),
                    parts_imposees: Vec::new(),
                    parts_sans_impot: Vec::new(),
                })
                .parts_imposees
                .push(PartImposee {
                    code_id: *code_id,
                    compte_differe_id: differe,
                    impot: pi,
                    base: pb,
                });
        }
    }
    let codes_imposes: std::collections::BTreeSet<i64> =
        impots.keys().map(|(_, code)| *code).collect();
    let mut sans_impot = Vec::new();
    for (code_id, par_compte) in &bases {
        if codes_imposes.contains(code_id) {
            continue;
        }
        for (compte_id, base) in par_compte {
            let pb = part(*base);
            if pb <= Decimal::ZERO {
                continue;
            }
            sans_impot.push(PartSansImpot {
                code_id: *code_id,
                compte_id: *compte_id,
                base: pb,
            });
        }
    }
    let mut lots: Vec<LotDeParts> = lots.into_values().collect();
    if !sans_impot.is_empty() {
        match lots.iter_mut().find(|l| l.cote == naturel) {
            Some(l) => l.parts_sans_impot = sans_impot,
            None => lots.push(LotDeParts {
                cote: naturel,
                compte_tva_origine: None,
                parts_imposees: Vec::new(),
                parts_sans_impot: sans_impot,
            }),
        }
    }
    // Ordre déterministe : (côté, compte d'origine, `None` d'abord).
    lots.sort_by_key(|l| (l.cote, l.compte_tva_origine));
    lots
}

/// Reçu → convenu : le reste **entier** de chaque côté, par
/// [`calculer_transfert`] (`regle = du_avant = du`, `Encaissee`) — un lot par
/// côté, compte de TVA désigné (`None`). `None` : reste incohérent.
fn lots_recu_vers_convenu(p: &PieceOuverte) -> Option<Vec<LotDeParts>> {
    if !p.a_un_reste() || p.du <= Decimal::ZERO {
        return Some(Vec::new());
    }
    let ordre: [Cote; 2] = match p.piece.genre {
        GenrePiece::Facture => [Cote::Vente, Cote::Achat],
        GenrePiece::FactureFournisseur => [Cote::Achat, Cote::Vente],
    };
    let mut lots = Vec::new();
    for cote in ordre {
        let Some(r) = p.restes.get(&cote) else {
            continue;
        };
        let t = calculer_transfert(&EntreeTransfert {
            cote,
            imposes: r.imposes.clone(),
            sans_impot: r.sans_impot.clone(),
            regle: p.du,
            du_avant: p.du,
            issue: Issue::Encaissee,
        })
        .ok()?;
        if t.est_vide() {
            continue;
        }
        lots.push(LotDeParts {
            cote,
            compte_tva_origine: None,
            parts_imposees: t.parts_imposees,
            parts_sans_impot: t.parts_sans_impot,
        });
    }
    Some(lots)
}

/// Un montant à quatre décimales, pour la forme canonique.
fn quatre(x: Decimal) -> String {
    let mut y = x.round_dp(4);
    y.rescale(4);
    y.to_string()
}

/// La **forme canonique** de la proposition (AC-4) : sens, date, pièces triées
/// (genre, id), lots triés (côté, compte d'origine, `None` d'abord, le compte
/// d'origine écrit), parts triées (code, compte), montants à quatre décimales,
/// pièces ignorées, et, parmi les `comptes`, ceux que [`comptes_requis`] exige
/// seulement (un compte exigé non résolu écrit `-`). Son SHA-256 hexadécimal est
/// l'empreinte (calculée dans `kesh-api`).
pub fn forme_canonique(
    sens: SensTransition,
    date: NaiveDate,
    proposition: &Proposition,
    comptes: &ComptesCibles,
) -> String {
    let mut s = String::new();
    let compte = |c: Option<i64>| c.map_or_else(|| "-".to_string(), |c| c.to_string());
    let _ = writeln!(s, "S|{}|{}", sens.as_str(), date.format("%Y-%m-%d"));
    let mut pieces: Vec<&CorrectionDePiece> = proposition.pieces.iter().collect();
    pieces.sort_by_key(|p| p.piece);
    for p in pieces {
        let _ = writeln!(
            s,
            "P|{}|{}|{}",
            p.piece.genre.as_str(),
            p.piece.id,
            quatre(p.du)
        );
        let mut lots: Vec<&LotDeParts> = p.lots.iter().collect();
        lots.sort_by_key(|l| (l.cote, l.compte_tva_origine));
        for l in lots {
            let _ = writeln!(s, "L|{}|{}", l.cote.as_str(), compte(l.compte_tva_origine));
            let mut imp: Vec<&PartImposee> = l.parts_imposees.iter().collect();
            imp.sort_by_key(|x| (x.code_id, x.compte_differe_id));
            for x in imp {
                let differe =
                    (x.compte_differe_id != COMPTE_NON_RESOLU).then_some(x.compte_differe_id);
                let _ = writeln!(
                    s,
                    "I|{}|{}|{}|{}",
                    x.code_id,
                    compte(differe),
                    quatre(x.impot),
                    quatre(x.base)
                );
            }
            let mut sans: Vec<&PartSansImpot> = l.parts_sans_impot.iter().collect();
            sans.sort_by_key(|x| (x.code_id, x.compte_id));
            for x in sans {
                let _ = writeln!(s, "B|{}|{}|{}", x.code_id, x.compte_id, quatre(x.base));
            }
        }
    }
    let mut ign: Vec<&PieceIgnoree> = proposition.ignorees.iter().collect();
    ign.sort_by_key(|p| p.piece);
    for p in ign {
        let _ = writeln!(
            s,
            "X|{}|{}|{}",
            p.piece.genre.as_str(),
            p.piece.id,
            p.motif.as_str()
        );
    }
    let r = comptes_requis(sens, proposition);
    for (exige, nom, valeur) in [
        (r.tva_due, "tva_due", comptes.tva_due),
        (
            r.impot_prealable,
            "impot_prealable",
            comptes.impot_prealable,
        ),
        (r.differe_vente, "differe_vente", comptes.differe_vente),
        (r.differe_achat, "differe_achat", comptes.differe_achat),
    ] {
        if exige {
            let _ = writeln!(s, "C|{nom}|{}", compte(valeur));
        }
    }
    s
}

#[cfg(test)]
#[path = "vat_mode_transition_tests.rs"]
mod tests;
