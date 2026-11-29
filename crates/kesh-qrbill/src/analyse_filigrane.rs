//! L'analyse du filigrane « spécimen » d'un PDF — Story 66-1a (#1771), AC7 (b) et AC8.
//!
//! **Réservé aux tests**, comme [`crate::empreinte`] (feature `test-support`) : partagé par
//! les tests de `kesh-qrbill` et par ceux de `kesh-api`, qui analysent le spécimen que la
//! route joint au courriel. Le comparateur `empreinte` est gelé (49-1b, AC1 (6)) et ne lit
//! que `Td`/`Tj` dans ses textes : ce module lit les **opérations** elles-mêmes, `Tm`,
//! `q`/`Q` et les couleurs de remplissage comprises.

use printpdf::lopdf::content::Operation;

use crate::empreinte::{nombre, texte_du_tj};

/// Millimètres par point typographique.
const MM_PAR_POINT: f32 = 25.4 / 72.0;

/// Le bloc du filigrane, repéré dans la suite des opérations d'un PDF.
#[derive(Debug, Clone, PartialEq)]
pub struct BlocDuFiligrane {
    /// L'index du `q` qui encadre le bloc de texte, s'il y en a un.
    pub q: Option<usize>,
    /// L'index du `Q` qui répond à ce `q`.
    pub fin_q: Option<usize>,
    /// L'index du `BT` du bloc qui porte le libellé.
    pub bt: usize,
    /// L'index du `ET` qui le ferme.
    pub et: usize,
    /// La matrice `Tm` du bloc (six nombres), si le bloc en porte une.
    pub tm: Option<[f32; 6]>,
    /// Le bloc contient-il un `Td` ?
    pub td: bool,
    /// Une couleur de remplissage (`rg`, `g`, `sc`, `scn`) est-elle posée entre le `q` et
    /// le `BT` ?
    pub couleur_dans_l_encadrement: bool,
}

impl BlocDuFiligrane {
    /// L'ordonnée de l'origine du `Tm`, en mm.
    pub fn ordonnee_mm(&self) -> Option<f32> {
        self.tm.map(|m| m[5] * MM_PAR_POINT)
    }

    /// L'abscisse de l'origine du `Tm`, en mm.
    pub fn abscisse_mm(&self) -> Option<f32> {
        self.tm.map(|m| m[4] * MM_PAR_POINT)
    }

    /// Les index retirés pour comparer le spécimen à la facture : de `q` à `Q` compris
    /// s'ils existent, sinon de `BT` à `ET`.
    pub fn etendue(&self) -> std::ops::RangeInclusive<usize> {
        match (self.q, self.fin_q) {
            (Some(q), Some(f)) => q..=f,
            _ => self.bt..=self.et,
        }
    }
}

/// Le premier bloc `BT … ET` dont un `Tj` porte exactement `libelle` (décodé en WinAnsi),
/// avec son encadrement `q … Q` le plus proche s'il l'enveloppe.
pub fn bloc_du_filigrane(ops: &[Operation], libelle: &str) -> Option<BlocDuFiligrane> {
    let tj = ops
        .iter()
        .position(|op| op.operator == "Tj" && texte_du_tj(op) == libelle)?;
    let bt = (0..tj).rev().find(|&i| ops[i].operator == "BT")?;
    let et = (tj..ops.len()).find(|&i| ops[i].operator == "ET")?;
    let bloc = &ops[bt..=et];
    let tm = bloc.iter().find(|op| op.operator == "Tm").map(|op| {
        let mut m = [0.0; 6];
        for (k, o) in op.operands.iter().take(6).enumerate() {
            m[k] = nombre(o);
        }
        m
    });
    let td = bloc.iter().any(|op| op.operator == "Td");
    // Le `q` ouvert au moment du `BT` (pile rejouée depuis le début).
    let mut pile: Vec<usize> = Vec::new();
    for (i, op) in ops.iter().enumerate().take(bt) {
        match op.operator.as_str() {
            "q" => pile.push(i),
            "Q" => {
                pile.pop();
            }
            _ => {}
        }
    }
    let q = pile.last().copied();
    let fin_q = q.and_then(|q| q_correspondant(ops, q));
    let fin_q = fin_q.filter(|&f| f > et);
    let q = if fin_q.is_some() { q } else { None };
    let couleur_dans_l_encadrement =
        q.is_some_and(|q| ops[q..bt].iter().any(|op| est_un_remplissage(&op.operator)));
    Some(BlocDuFiligrane {
        q,
        fin_q,
        bt,
        et,
        tm,
        td,
        couleur_dans_l_encadrement,
    })
}

/// Le `Q` qui répond au `q` d'index `q`.
fn q_correspondant(ops: &[Operation], q: usize) -> Option<usize> {
    let mut profondeur = 0usize;
    for (i, op) in ops.iter().enumerate().skip(q) {
        match op.operator.as_str() {
            "q" => profondeur += 1,
            "Q" => {
                profondeur = profondeur.checked_sub(1)?;
                if profondeur == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Les opérateurs qui posent une couleur de remplissage.
fn est_un_remplissage(operateur: &str) -> bool {
    matches!(operateur, "rg" | "g" | "k" | "sc" | "scn")
}

/// La couleur de remplissage en vigueur **juste avant** l'opération d'index `index`, en
/// rejouant les opérations depuis le début, pile `q`/`Q` comprise : `None` tant qu'aucune
/// couleur n'est posée (le noir par défaut), sinon l'opérateur et ses opérandes.
pub fn couleur_de_remplissage_avant(ops: &[Operation], index: usize) -> Option<String> {
    let mut courante: Option<String> = None;
    let mut pile: Vec<Option<String>> = Vec::new();
    for op in ops.iter().take(index) {
        match op.operator.as_str() {
            "q" => pile.push(courante.clone()),
            "Q" => courante = pile.pop().unwrap_or(None),
            o if est_un_remplissage(o) => {
                courante = Some(format!("{o} {:?}", op.operands));
            }
            _ => {}
        }
    }
    courante
}

/// L'index du premier `Tj` hors de l'étendue donnée (le premier texte du contenu).
pub fn premier_tj_hors(
    ops: &[Operation],
    etendue: &std::ops::RangeInclusive<usize>,
) -> Option<usize> {
    ops.iter()
        .enumerate()
        .find(|(i, op)| op.operator == "Tj" && !etendue.contains(i))
        .map(|(i, _)| i)
}

/// Les opérations privées de l'étendue donnée (le spécimen ramené à la facture), sous leur
/// forme comparable [`en_texte`].
pub fn sans(ops: &[Operation], etendue: &std::ops::RangeInclusive<usize>) -> Vec<String> {
    let gardees: Vec<Operation> = ops
        .iter()
        .enumerate()
        .filter(|(i, _)| !etendue.contains(i))
        .map(|(_, op)| op.clone())
        .collect();
    en_texte(&gardees)
}

/// Les opérations sous une forme comparable : `lopdf::Operation` n'implémente pas
/// `PartialEq`, sa forme `Debug` (opérateur et opérandes) en tient lieu.
pub fn en_texte(ops: &[Operation]) -> Vec<String> {
    ops.iter().map(|op| format!("{op:?}")).collect()
}
