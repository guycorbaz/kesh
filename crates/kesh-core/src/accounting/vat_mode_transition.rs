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
//! **La période de chaque règlement.** La transition se confirme souvent après des
//! règlements de `N`. L'art. 106 OTVA corrige les débiteurs et créanciers
//! « existants au moment de ce passage », et la TVA d'une contre-prestation reçue
//! appartient à la période où elle est reçue. La correction du 1er janvier porte
//! donc sur le reste dû **à la fin de la première période de décompte** de `N`
//! ([`PieceOuverte::du`]) ; chaque geste postérieur (règlement, solde, avoir :
//! [`EtatApres`]) reçoit une **régularisation** à sa date ([`Regularisation`]),
//! l'inverse de la part qu'il a éteinte. La somme des écritures vaut la correction
//! sur le reste dû actuel, et chaque période porte ce qu'elle porterait si la
//! transition avait été confirmée le 1er janvier.
//!
//! Le module des transitions de **méthode** (art. 79, 81 et 107 OTVA) n'est pas
//! celui-ci : [`transition_de_methode`] en est le point d'entrée nommé, non servi
//! (C-3a-18, C-0-19). Aucune I/O.

use std::collections::{BTreeMap, BTreeSet};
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

/// Une ligne codée de l'écriture d'origine de la pièce, ou de ses transitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneDeLaPiece {
    pub code_id: i64,
    pub compte_id: i64,
    /// `tax` ou `base` ([`PieceOuverte::ventes`], [`Passages::tva`]),
    /// `tax_deferred` ou `base_deferred` ([`PieceOuverte::differees`]).
    pub role: VatLineRole,
    /// Le côté de la ligne : pour une ligne de TVA, celui de son compte (une
    /// acquisition a les deux) ; pour une ligne de base, le côté naturel de la
    /// pièce.
    pub cote: Cote,
    /// Le montant, positif dans le sens du côté.
    pub montant: Decimal,
}

/// Une pièce ouverte au 31.12.`N − 1` (AC-1), lue par le dépôt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceOuverte {
    pub piece: PieceTransition,
    pub label: String,
    /// Le reste dû à la fin de la première période de l'année `N` (facture
    /// fournisseur ouverte alors : le TTC) ; le reste dû actuel quand aucun geste
    /// ne la suit ([`Self::apres`]).
    pub du: Decimal,
    /// Le montant TTC.
    pub ttc: Decimal,
    /// `true` si au moins une ligne de l'écriture d'origine porte un `vat_role`,
    /// **rôles différés compris** — le seul discriminant d'une pièce non codée
    /// (AC-2).
    pub codee: bool,
    /// Les lignes de rôle `tax` et `base` de l'écriture d'origine (non vides
    /// pour une pièce codée en convenu seulement), la TVA d'importation exclue.
    pub ventes: Vec<LigneDeLaPiece>,
    /// Story 87-7b1 — ses lignes `tax_deferred` et `base_deferred` (pièce écrite
    /// en reçu).
    pub differees: Vec<LigneDeLaPiece>,
    /// Le reste différé lu par 87-2a, par côté ; vide = aucune ligne différée.
    pub restes: BTreeMap<Cote, RestesDuCote>,
    /// `true` si la lecture du reste a refusé (`VAT_DEFERRED_BALANCE_INCONSISTENT`,
    /// AC-4 de 87-2a) : la pièce est ignorée `inconsistent_remaining`, l'écart se
    /// voit à la concordance.
    pub restes_incoherents: bool,
    /// Story 87-7b1 — ce que ses transitions vivantes ont fait ; vide pour une
    /// pièce jamais transitionnée.
    pub passages: Passages,
    /// `true` si l'année de la pièce est en contre-prestations reçues : le
    /// recodage la refuse, une pièce non codée ne s'y rattrape pas ainsi.
    pub annee_en_recu: bool,
    /// Les gestes postérieurs à la première période de `N`, et ceux de `N` qui en ont
    /// déjà suivi le mode, par (date, écriture), et l'état de la pièce après chacun.
    pub apres: Vec<EtatApres>,
}

/// L'état d'une pièce après un geste (règlement, escompte, perte, avoir, paiement)
/// postérieur à la première période de `N` ; les champs de même nom de
/// [`PieceOuverte`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EtatApres {
    /// L'écriture du geste.
    pub ecriture: i64,
    /// Sa date : celle de la régularisation.
    pub date: NaiveDate,
    /// `true` si le geste a été passé quand une transition de la même année, contre-
    /// passée depuis, portait sur la pièce : il a **déjà** suivi le mode de `N`. Sa
    /// part reste dans la correction du 1er janvier, sans régularisation. L'appelant
    /// ne compte son écriture dans aucun reste.
    pub deja_dans_le_mode: bool,
    /// `false` pour un geste qui éteint le dû en **diminuant la contre-prestation** :
    /// escompte, perte, avoir ; `true` pour tout autre (la TVA reste due).
    pub encaisse: bool,
    pub du: Decimal,
    pub restes: BTreeMap<Cote, RestesDuCote>,
    pub restes_incoherents: bool,
    pub passages: Passages,
}

/// Story 87-7b1 (AC-1, AC-2) — les écritures de transition **vivantes** d'une
/// pièce, et ses règlements en cours.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Passages {
    /// Par (côté, code), `(base, impôt)` net **apporté** au différé, tous comptes
    /// confondus : positif vers le reçu, négatif vers le convenu.
    pub apport_impose: BTreeMap<(Cote, i64), (Decimal, Decimal)>,
    /// Pour un code sans impôt, la base nette apportée, par (code, compte).
    pub apport_base: BTreeMap<(i64, i64), Decimal>,
    /// Leurs lignes `tax`, dans l'ordre de passage : positives quand elles
    /// déclarent, négatives quand elles retirent.
    pub tva: Vec<LigneDeLaPiece>,
    /// Le nombre de règlements en cours : un centime d'arrondi par règlement.
    pub reglements: u32,
}

impl Passages {
    /// `true` si aucune transition vivante ne porte sur la pièce.
    fn aucun(&self) -> bool {
        self.apport_impose.is_empty() && self.apport_base.is_empty() && self.tva.is_empty()
    }
}

/// Story 87-7b1 (AC-1) — une part de la TVA (ou de la base) du reste dû qui est à
/// un compte **ordinaire**, donc déjà déclarée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartOrdinaire {
    pub cote: Cote,
    pub code_id: i64,
    /// Le compte de TVA ; pour un code sans impôt, le compte de produit ou de
    /// charge.
    pub compte_id: i64,
    /// `0` pour un code sans impôt.
    pub impot: Decimal,
    /// La base (la même des deux côtés d'une acquisition).
    pub base: Decimal,
}

/// Story 87-7b1 (AC-1) — la part **ordinaire** du reste dû d'une pièce, par (côté,
/// code, compte). Pour l'impôt comme pour la base :
///
/// ```text
/// attendu   = écriture d'origine × reste dû / TTC   (un seul prorata, au centime)
/// ordinaire = max(0, min(attendu − différé, plafond))
/// plafond   = ce que l'origine a mis au compte ordinaire − apport net des transitions
/// ```
///
/// Un complément d'un centime par règlement au plus, quand le différé n'est pas
/// nul, est un arrondi et compte pour nul. Le compte se lit par une **pile** : les
/// lignes `tax` de l'origine puis des transitions s'y rejouent dans l'ordre, et la
/// part se prend au sommet ; la base se partage alors au prorata de l'impôt pris à
/// chaque compte, le dernier prenant le reste.
///
/// Une pièce écrite au convenu et jamais transitionnée garde le calcul d'origine :
/// chaque compte au prorata du reste dû.
pub fn parts_ordinaires(p: &PieceOuverte) -> Vec<PartOrdinaire> {
    if p.ttc <= Decimal::ZERO || p.du <= Decimal::ZERO {
        return Vec::new();
    }
    let du_reste = |x: Decimal| au_centime(au_prorata(x, p.ttc, p.du));
    let intacte = p.differees.is_empty() && p.passages.aucun() && !p.a_un_reste();
    let tolerance = Decimal::new(i64::from(p.passages.reglements), 2);
    let complement = |attendu: Decimal, differe: Decimal, plafond: Decimal| {
        let x = (attendu - differe).min(plafond).max(Decimal::ZERO);
        if !differe.is_zero() && x <= tolerance {
            Decimal::ZERO
        } else {
            x
        }
    };
    let toutes = || p.ventes.iter().chain(&p.differees);
    let somme = |lignes: &[LigneDeLaPiece], f: &dyn Fn(&LigneDeLaPiece) -> bool| -> Decimal {
        lignes.iter().filter(|l| f(l)).map(|l| l.montant).sum()
    };
    let imposes: BTreeSet<(Cote, i64)> = toutes()
        .filter(|l| l.role.is_tax())
        .map(|l| (l.cote, l.code_id))
        .collect();
    let mut parts = Vec::new();
    for (cote, code_id) in &imposes {
        let taxe = |l: &LigneDeLaPiece| l.role.is_tax() && (l.cote, l.code_id) == (*cote, *code_id);
        let assiette = |l: &LigneDeLaPiece| !l.role.is_tax() && l.code_id == *code_id;
        let (oi, ob) = (somme(&p.ventes, &taxe), somme(&p.ventes, &assiette));
        let repartie: Vec<(i64, Decimal, Decimal)> = if intacte {
            let mut par_compte: BTreeMap<i64, Decimal> = BTreeMap::new();
            for l in p.ventes.iter().filter(|l| taxe(l)) {
                *par_compte.entry(l.compte_id).or_default() += l.montant;
            }
            partager_la_base(ob, &par_compte)
                .into_iter()
                .map(|(c, i, b)| (c, du_reste(i), du_reste(b)))
                .collect()
        } else {
            let (porte_i, porte_b) = p
                .restes
                .get(cote)
                .and_then(|r| r.imposes.iter().find(|i| i.code_id == *code_id))
                .map_or((Decimal::ZERO, Decimal::ZERO), |i| (i.impot, i.base));
            let (apport_b, apport_i) = p
                .passages
                .apport_impose
                .get(&(*cote, *code_id))
                .copied()
                .unwrap_or_default();
            let di = somme(&p.differees, &taxe);
            let db = somme(&p.differees, &assiette);
            let impot = complement(du_reste(oi + di), porte_i, oi - apport_i);
            let base = complement(du_reste(ob + db), porte_b, ob - apport_b);
            if impot.is_zero() || base.is_zero() {
                continue;
            }
            let pile = p.ventes.iter().chain(&p.passages.tva).filter(|l| taxe(l));
            partager_la_base(base, &prendre_au_sommet(pile, impot))
        };
        parts.extend(
            repartie
                .into_iter()
                .filter(|(_, i, b)| *i > Decimal::ZERO && *b > Decimal::ZERO)
                .map(|(compte_id, impot, base)| PartOrdinaire {
                    cote: *cote,
                    code_id: *code_id,
                    compte_id,
                    impot,
                    base,
                }),
        );
    }
    let naturel = p.piece.genre.cote();
    let sans_impot: BTreeSet<(i64, i64)> = toutes()
        .filter(|l| !l.role.is_tax() && !imposes.iter().any(|(_, c)| *c == l.code_id))
        .map(|l| (l.code_id, l.compte_id))
        .collect();
    for (code_id, compte_id) in sans_impot {
        let du_code = |l: &LigneDeLaPiece| (l.code_id, l.compte_id) == (code_id, compte_id);
        let ordinaire = somme(&p.ventes, &du_code);
        let porte = p.restes.get(&naturel).map_or(Decimal::ZERO, |r| {
            r.sans_impot
                .iter()
                .filter(|x| (x.code_id, x.compte_id) == (code_id, compte_id))
                .map(|x| x.base)
                .sum()
        });
        let apport = p
            .passages
            .apport_base
            .get(&(code_id, compte_id))
            .copied()
            .unwrap_or_default();
        let base = complement(
            du_reste(ordinaire + somme(&p.differees, &du_code)),
            porte,
            ordinaire - apport,
        );
        if !base.is_zero() {
            parts.push(PartOrdinaire {
                cote: naturel,
                code_id,
                compte_id,
                impot: Decimal::ZERO,
                base,
            });
        }
    }
    parts
}

/// Rejoue les lignes `tax` comme une pile (une ligne positive s'ajoute au sommet,
/// une négative se prend sur le même compte, en partant du sommet), puis prend
/// `part` au sommet : le montant pris à chaque compte.
fn prendre_au_sommet<'a>(
    lignes: impl Iterator<Item = &'a LigneDeLaPiece>,
    part: Decimal,
) -> BTreeMap<i64, Decimal> {
    fn retirer(
        pile: &mut [(i64, Decimal)],
        mut reste: Decimal,
        compte: Option<i64>,
        mut pris: impl FnMut(i64, Decimal),
    ) {
        for (c, m) in pile.iter_mut().rev() {
            if compte.is_none_or(|x| x == *c) {
                let x = reste.min(*m);
                *m -= x;
                reste -= x;
                if !x.is_zero() {
                    pris(*c, x);
                }
            }
        }
    }
    let mut pile: Vec<(i64, Decimal)> = Vec::new();
    for l in lignes {
        if l.montant > Decimal::ZERO {
            pile.push((l.compte_id, l.montant));
        } else {
            retirer(&mut pile, -l.montant, Some(l.compte_id), |_, _| {});
        }
    }
    let mut par_compte: BTreeMap<i64, Decimal> = BTreeMap::new();
    retirer(&mut pile, part, None, |c, x| {
        *par_compte.entry(c).or_default() += x;
    });
    par_compte
}

/// Partage la base d'un code au prorata de l'impôt de chaque compte, le dernier
/// prenant le reste : `(compte, impôt, base)`.
fn partager_la_base(
    base: Decimal,
    impots: &BTreeMap<i64, Decimal>,
) -> Vec<(i64, Decimal, Decimal)> {
    let total: Decimal = impots.values().copied().sum();
    let mut restante = base;
    let n = impots.len();
    impots
        .iter()
        .enumerate()
        .map(|(k, (compte, impot))| {
            let b = if k + 1 == n || total.is_zero() {
                restante
            } else {
                au_prorata(base, total, *impot)
            };
            restante -= b;
            (*compte, *impot, b)
        })
        .collect()
}

impl PieceOuverte {
    /// La pièce telle qu'elle est après le geste `e`.
    fn dans_l_etat(&self, e: &EtatApres) -> PieceOuverte {
        PieceOuverte {
            du: e.du,
            restes: e.restes.clone(),
            restes_incoherents: e.restes_incoherents,
            passages: e.passages.clone(),
            apres: Vec::new(),
            ..self.clone()
        }
    }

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
    /// Pièce sans code d'une année en contre-prestations reçues, que le recodage
    /// refuse : à régulariser par une écriture (manuel d'administration). Hors du
    /// calcul, elle n'est pas comptée une seconde fois.
    NonCodeeEnRecu,
    /// Convenu → reçu : la TVA du reste dû est déjà toute au compte différé.
    DejaDifferee,
    /// Reste incohérent (refus de 87-2a) : l'écart se voit à la concordance.
    ResteIncoherent,
    /// La pièce a été réglée, soldée ou annulée après la première période, un jour où
    /// aucune TVA ne s'écrit ligne à ligne (taux net, taux forfaitaire, hors
    /// inscription), sans laisser de TVA à corriger : convenu → reçu et encaissée ou
    /// payée (déclarée à sa facturation) ; reçu → convenu et soldée sans encaissement ou
    /// annulée (rien n'a été reçu) ; ou aucun impôt sur la pièce.
    HorsMethode,
    /// Convenu → reçu : de même, par un escompte, une perte ou un avoir, qu'aucun
    /// décompte ne compte : la TVA de sa facturation reste déclarée en trop
    /// ([`PieceIgnoree::impots`]).
    HorsMethodeEnTrop,
    /// Reçu → convenu : de même, par un encaissement ou un paiement ; la TVA différée de
    /// la pièce n'est déclarée nulle part pour ce montant ([`PieceIgnoree::impots`]).
    HorsMethodeNonDeclaree,
}

impl MotifIgnore {
    /// La valeur du contrat.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NonCodee => "not_coded",
            Self::NonCodeeEnRecu => "not_coded_received",
            Self::DejaDifferee => "already_deferred",
            Self::ResteIncoherent => "inconsistent_remaining",
            Self::HorsMethode => "settled_outside_method",
            Self::HorsMethodeEnTrop => "written_off_outside_method",
            Self::HorsMethodeNonDeclaree => "settled_outside_method_undeclared",
        }
    }
}

/// Une pièce ouverte non proposée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceIgnoree {
    pub piece: PieceTransition,
    pub label: String,
    pub motif: MotifIgnore,
    /// `(TVA due, impôt préalable)` à faire vérifier, positifs : la part éteinte par
    /// les gestes hors méthode. `None` pour un motif qui n'en laisse pas.
    pub impots: Option<(Decimal, Decimal)>,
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

/// La régularisation d'un geste postérieur à la première période de `N` : la part
/// de la correction qu'il a éteinte, écrite **à l'inverse** de la correction, à la
/// date du geste.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regularisation {
    /// L'écriture du geste régularisé : le lien écrit à l'audit.
    pub ecriture: i64,
    pub date: NaiveDate,
    /// [`EtatApres::encaisse`].
    pub encaisse: bool,
    pub lots: Vec<LotDeParts>,
}

/// La correction d'une pièce : ses lots, dans l'ordre d'écriture, puis ses
/// régularisations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectionDePiece {
    pub piece: PieceTransition,
    pub label: String,
    pub du: Decimal,
    /// La correction du 1er janvier.
    pub lots: Vec<LotDeParts>,
    /// Par (date, écriture) du geste ; vide quand aucun geste ne suit la première
    /// période.
    pub regularisations: Vec<Regularisation>,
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

    /// Les dates des régularisations.
    pub fn dates_des_regularisations(&self) -> BTreeSet<NaiveDate> {
        self.pieces
            .iter()
            .flat_map(|p| p.regularisations.iter().map(|r| r.date))
            .collect()
    }

    /// Écarte, avec son motif, toute pièce dont une régularisation tombe à une date
    /// de `refusees` (aucune ligne de TVA ne s'y écrit). La pièce entière : corriger
    /// le 1er janvier sans la régularisation compterait sa TVA une fois de trop ou de
    /// moins.
    pub fn ecarter(mut self, sens: SensTransition, refusees: &BTreeSet<NaiveDate>) -> Self {
        let (dehors, dedans): (Vec<_>, Vec<_>) = self
            .pieces
            .into_iter()
            .partition(|p| p.regularisations.iter().any(|r| refusees.contains(&r.date)));
        self.pieces = dedans;
        self.ignorees.extend(dehors.into_iter().map(|p| {
            // La TVA est due sur ce qui a été encaissé, et sur cela seulement. Au
            // convenu, elle est déjà déclarée : est en trop ce qui ne l'a pas été. Au
            // reçu, elle ne l'est pas : manque ce qui l'a été.
            let encaisse_a_verifier = sens == SensTransition::RecuVersConvenu;
            let impot = |cote| {
                p.regularisations
                    .iter()
                    .filter(|r| refusees.contains(&r.date) && r.encaisse == encaisse_a_verifier)
                    .flat_map(|r| &r.lots)
                    .filter(|l| l.cote == cote)
                    .flat_map(|l| &l.parts_imposees)
                    .map(|x| x.impot)
                    .sum::<Decimal>()
            };
            let impots = Some((impot(Cote::Vente), impot(Cote::Achat)))
                .filter(|(due, prealable)| !due.is_zero() || !prealable.is_zero());
            PieceIgnoree {
                motif: match sens {
                    _ if impots.is_none() => MotifIgnore::HorsMethode,
                    SensTransition::RecuVersConvenu => MotifIgnore::HorsMethodeNonDeclaree,
                    SensTransition::ConvenuVersRecu => MotifIgnore::HorsMethodeEnTrop,
                },
                impots,
                piece: p.piece,
                label: p.label,
            }
        }));
        self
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
            impots: None,
        };
        if p.restes_incoherents || p.apres.iter().any(|e| e.restes_incoherents) {
            sortie.ignorees.push(ignorer(MotifIgnore::ResteIncoherent));
            continue;
        }
        let sans_code = match sens {
            SensTransition::ConvenuVersRecu => !p.codee,
            SensTransition::RecuVersConvenu => !p.codee && p.restes.is_empty(),
        };
        if sans_code {
            sortie.ignorees.push(ignorer(if p.annee_en_recu {
                MotifIgnore::NonCodeeEnRecu
            } else {
                MotifIgnore::NonCodee
            }));
            continue;
        }
        let lots_de = |x: &PieceOuverte| match sens {
            SensTransition::ConvenuVersRecu => Some(lots_convenu_vers_recu(x, comptes)),
            SensTransition::RecuVersConvenu => lots_recu_vers_convenu(x),
        };
        let etats: Option<Vec<Vec<LotDeParts>>> = std::iter::once(lots_de(p))
            .chain(p.apres.iter().map(|e| lots_de(&p.dans_l_etat(e))))
            .collect();
        let Some(etats) = etats else {
            sortie.ignorees.push(ignorer(MotifIgnore::ResteIncoherent));
            continue;
        };
        let (lots, regularisations) = repartir(sens, p, etats);
        if lots.is_empty() {
            // Story 87-7b1 — aucune part ordinaire à reprendre : le reste dû est
            // tout au différé, ou la pièce est écrite en reçu.
            if sens == SensTransition::ConvenuVersRecu
                && (p.a_un_reste() || !p.differees.is_empty())
            {
                sortie.ignorees.push(ignorer(MotifIgnore::DejaDifferee));
            }
            continue;
        }
        sortie.pieces.push(CorrectionDePiece {
            piece: p.piece,
            label: p.label.clone(),
            du: p.du,
            lots,
            regularisations,
        });
    }
    sortie
}

/// La place d'une part : côté, compte de TVA d'origine, compte différé (`None` :
/// un code sans impôt), code, compte de base (`0` pour une part imposée).
type Place = (Cote, Option<i64>, Option<i64>, i64, i64);

/// Des parts, `(impôt, base)` par place.
type Parts = BTreeMap<Place, (Decimal, Decimal)>;

/// Les parts des lots.
fn parts_par_place(lots: &[LotDeParts]) -> Parts {
    let mut m = Parts::new();
    for l in lots {
        for x in &l.parts_imposees {
            let differe = Some(x.compte_differe_id);
            let e = m
                .entry((l.cote, l.compte_tva_origine, differe, x.code_id, 0))
                .or_default();
            e.0 += x.impot;
            e.1 += x.base;
        }
        for x in &l.parts_sans_impot {
            m.entry((l.cote, None, None, x.code_id, x.compte_id))
                .or_default()
                .1 += x.base;
        }
    }
    m
}

/// Partage la correction entre le 1er janvier et les gestes qui suivent la première
/// période. `etats[0]` : la correction sur le reste dû à la fin de cette période ;
/// `etats[j]` : celle d'après le geste `j`. Le geste `j` éteint
/// `etats[j − 1] − etats[j]`, borné à une suite décroissante place par place (les
/// arrondis ne le garantissent pas). Une part imposée ne s'écrit qu'avec un impôt
/// **et** une base ; un centime isolé passe au geste suivant, ou n'est écrit nulle
/// part. La part d'un geste déjà dans le mode de `N` ne se régularise pas
/// ([`EtatApres::deja_dans_le_mode`]). La correction du 1er janvier est la dernière
/// plus tout ce que les gestes éteignent : leur somme est exacte par construction.
fn repartir(
    sens: SensTransition,
    p: &PieceOuverte,
    mut etats: Vec<Vec<LotDeParts>>,
) -> (Vec<LotDeParts>, Vec<Regularisation>) {
    if p.apres.is_empty() {
        return (etats.pop().unwrap_or_default(), Vec::new());
    }
    let etats: Vec<Parts> = etats.iter().map(|l| parts_par_place(l)).collect();
    let part = |j: usize, k: &Place| etats[j].get(k).copied().unwrap_or_default();
    let dernier = etats.len() - 1;
    let places: BTreeSet<Place> = etats.iter().flat_map(|m| m.keys().copied()).collect();
    let mut initiale = Parts::new();
    let mut gestes = vec![Parts::new(); dernier];
    for k in places {
        let (debut, fin) = (part(0, &k), part(dernier, &k));
        let mut reste = (debut.0.max(fin.0), debut.1.max(fin.1));
        let mut report = (Decimal::ZERO, Decimal::ZERO);
        let mut total = fin;
        for (j, (geste, e)) in gestes.iter_mut().zip(&p.apres).enumerate() {
            let x = part(j + 1, &k);
            let suivant = (x.0.clamp(fin.0, reste.0), x.1.clamp(fin.1, reste.1));
            report.0 += reste.0 - suivant.0;
            report.1 += reste.1 - suivant.1;
            reste = suivant;
            let imposee = k.2.is_some();
            if report.1 > Decimal::ZERO && (!imposee || report.0 > Decimal::ZERO) {
                total.0 += report.0;
                total.1 += report.1;
                let eteinte = std::mem::take(&mut report);
                if !e.deja_dans_le_mode {
                    geste.insert(k, eteinte);
                }
            }
        }
        if !total.1.is_zero() {
            initiale.insert(k, total);
        }
    }
    let genre = p.piece.genre;
    let regularisations = p
        .apres
        .iter()
        .zip(gestes)
        .filter(|(_, m)| !m.is_empty())
        .map(|(e, m)| Regularisation {
            ecriture: e.ecriture,
            date: e.date,
            encaisse: e.encaisse,
            lots: en_lots(sens, genre, m),
        })
        .collect();
    (en_lots(sens, genre, initiale), regularisations)
}

/// Les lots d'un ensemble de parts : un par (côté, compte de TVA d'origine) ; les
/// parts sans impôt au premier lot du côté naturel, ou dans un lot à part
/// (`compte_tva_origine = None`). Ordre déterministe : (côté, compte d'origine,
/// `None` d'abord) pour convenu → reçu, le côté naturel d'abord pour reçu →
/// convenu.
fn en_lots(sens: SensTransition, genre: GenrePiece, parts: Parts) -> Vec<LotDeParts> {
    let naturel = genre.cote();
    let lot = |cote, compte_tva_origine| LotDeParts {
        cote,
        compte_tva_origine,
        parts_imposees: Vec::new(),
        parts_sans_impot: Vec::new(),
    };
    let mut lots: BTreeMap<(Cote, Option<i64>), LotDeParts> = BTreeMap::new();
    let mut sans_impot = Vec::new();
    for ((cote, origine, differe, code_id, compte_id), (impot, base)) in parts {
        match differe {
            Some(compte_differe_id) => lots
                .entry((cote, origine))
                .or_insert_with(|| lot(cote, origine))
                .parts_imposees
                .push(PartImposee {
                    code_id,
                    compte_differe_id,
                    impot,
                    base,
                }),
            None => sans_impot.push(PartSansImpot {
                code_id,
                compte_id,
                base,
            }),
        }
    }
    let mut lots: Vec<LotDeParts> = lots.into_values().collect();
    if !sans_impot.is_empty() {
        match lots.iter_mut().find(|l| l.cote == naturel) {
            Some(l) => l.parts_sans_impot = sans_impot,
            None => lots.push(LotDeParts {
                parts_sans_impot: sans_impot,
                ..lot(naturel, None)
            }),
        }
    }
    match sens {
        SensTransition::ConvenuVersRecu => lots.sort_by_key(|l| (l.cote, l.compte_tva_origine)),
        SensTransition::RecuVersConvenu => lots.sort_by_key(|l| l.cote != naturel),
    }
    lots
}

/// Convenu → reçu : la part ordinaire du reste dû ([`parts_ordinaires`]), en lots
/// ([`en_lots`]).
fn lots_convenu_vers_recu(p: &PieceOuverte, comptes: ComptesCibles) -> Vec<LotDeParts> {
    let mut parts = Parts::new();
    for x in parts_ordinaires(p) {
        let place = if x.impot.is_zero() {
            (x.cote, None, None, x.code_id, x.compte_id)
        } else {
            let differe = match x.cote {
                Cote::Vente => comptes.differe_vente,
                Cote::Achat => comptes.differe_achat,
            };
            let differe = Some(differe.unwrap_or(COMPTE_NON_RESOLU));
            (x.cote, Some(x.compte_id), differe, x.code_id, 0)
        };
        let e = parts.entry(place).or_default();
        e.0 += x.impot;
        e.1 += x.base;
    }
    en_lots(SensTransition::ConvenuVersRecu, p.piece.genre, parts)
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

/// Un compte de la forme canonique, `-` s'il n'est pas résolu.
fn compte(c: Option<i64>) -> String {
    c.map_or_else(|| "-".to_string(), |c| c.to_string())
}

/// Les lots d'une écriture dans la forme canonique : lots et parts triés.
fn ecrire_les_lots(s: &mut String, lots: &[LotDeParts]) {
    let mut lots: Vec<&LotDeParts> = lots.iter().collect();
    lots.sort_by_key(|l| (l.cote, l.compte_tva_origine));
    for l in lots {
        let _ = writeln!(s, "L|{}|{}", l.cote.as_str(), compte(l.compte_tva_origine));
        let mut imp: Vec<&PartImposee> = l.parts_imposees.iter().collect();
        imp.sort_by_key(|x| (x.code_id, x.compte_differe_id));
        for x in imp {
            let differe = (x.compte_differe_id != COMPTE_NON_RESOLU).then_some(x.compte_differe_id);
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

/// La **forme canonique** de la proposition (AC-4) : sens, date, pièces triées
/// (genre, id), lots triés (côté, compte d'origine, `None` d'abord, le compte
/// d'origine écrit), parts triées (code, compte), montants à quatre décimales, puis
/// chaque régularisation (`R`, écriture du geste, date, lots),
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
        ecrire_les_lots(&mut s, &p.lots);
        for r in &p.regularisations {
            let _ = writeln!(s, "R|{}|{}", r.ecriture, r.date.format("%Y-%m-%d"));
            ecrire_les_lots(&mut s, &r.lots);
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
