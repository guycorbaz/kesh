//! Le gel de compte — **la décision pure** (Story 88-1b, AC-1).
//!
//! Un compte porte jusqu'à deux bornes (Story 88-1a,
//! `accounts.frozen_full_through`, `accounts.frozen_amounts_through`) :
//!
//! - **gel complet** jusqu'à `full_through` : toute écriture qui touche le
//!   compte, datée au plus la borne, est en **lecture seule** — ni création, ni
//!   modification, ni suppression, ni geste sur ses attributs, ni pièce jointe
//!   ou effacée ;
//! - **gel des montants** jusqu'à `amounts_through` : création, suppression et
//!   toute modification du montant, du compte ou de la date refusées ; les
//!   **attributs** (journal, libellé, codes TVA, comptes analytiques) restent
//!   modifiables, et les pièces se joignent et s'effacent.
//!
//! ⛔ **Le gel se juge au niveau de l'écriture**, non de la ligne : la
//! modification d'une écriture remplace toutes ses lignes, un gel tenu par
//! identifiant de ligne se perdrait au premier `PUT`. Une écriture est gelée dès
//! qu'**une** de ses lignes porte un compte gelé et que la **date de
//! l'écriture** est au plus la borne (seuil **inclusif**, comme le verrou de
//! période).
//!
//! Ce module est **le seul** endroit où se décide qu'un gel de compte refuse un
//! geste ; les dépôts (`kesh-db`) lisent les bornes et appellent ces fonctions,
//! sans dupliquer leur logique. Sans I/O.
//!
//! # Le plus strict l'emporte (Story 88-2)
//!
//! Depuis la Story 88-2, le module décide de **tous** les gels d'une écriture,
//! non du seul gel de compte : exercice clos, exercice postérieur clos,
//! décompte de TVA déposé (deux portées depuis la Story 84-2 : l'écriture
//! comptée, la période déposée), gel complet d'un compte, verrou de période,
//! gel des montants d'un compte. Une seule table, [`verdict_of`], dit
//! pour chaque gel ([`Gel`]) et chaque geste ([`Gesture`]) s'il est permis,
//! permis avec accusé ou refusé ; elle a deux lectrices, et deux seulement :
//!
//! - [`edit_permission`] — l'écran, la réaffectation analytique, le lettrage
//!   manuel : pour chaque geste, le verdict **le plus strict** (`Refused` >
//!   `NeedsAcknowledgement` > `Allowed`) et, à verdict égal, la cause du **rang**
//!   le plus strict ;
//! - [`writer_refusal`] — les écrivains : ceux du journal, et ceux des pièces
//!   d'une écriture (Story 41-2). Ils n'ont aucun canal d'accusé : tout verdict
//!   autre que `Allowed` y est un refus, et la cause est le **premier gel au
//!   rang** dont le verdict n'est pas `Allowed`.
//!
//! **Le rang**, du plus strict au moins strict ([`Gel::rank`]), et son motif :
//!
//! 1. `FiscalYearClosed` — l'exercice de l'écriture est clos ; une pièce s'y
//!    joint, aucune ne s'y efface ; levé par sa réouverture (le plus lourd des
//!    gestes de levée) ;
//! 2. `LaterFiscalYearClosed` — un exercice postérieur est clos, son bilan
//!    cumulatif reprend l'écriture ; mêmes effets, pièces comprises ; levé par
//!    la réouverture des exercices ;
//! 3. `VatReturnFrozen` — l'écriture est comptée par un décompte de TVA déposé
//!    (portée a, quelle que soit sa date) ; levé par la réouverture du décompte
//!    (Story 84-2). Il parle avant la période : il nomme l'écriture. Les
//!    pièces restent libres, ici comme au rang suivant ;
//! 4. `VatPeriodFiled` — la date de l'état est dans la période d'un décompte
//!    déposé (portée b) ; levé par la réouverture du décompte ;
//! 5. `AccountFrozenFull` — refuse tout, pièces comprises ; levé par
//!    l'Administrateur, avec motif ;
//! 6. `PeriodLocked` — attributs de TVA figés, autres attributs avec accusé,
//!    joindre une pièce permis, l'effacer refusé ; levé par l'Administrateur,
//!    avec motif ;
//! 7. `AccountFrozenAmounts` — attributs et pièces permis.
//!
//! C'est l'ordre des refus existants des écrivains (exercice clos, exercice
//! postérieur clos, …, verrou de période), où les gels de compte prennent la
//! place que leur a donnée la Story 88-1b (gel complet juste avant le verrou,
//! gel des montants juste après).
//!
//! Les faits deviennent des gels en **un** endroit, [`gels_from_facts`], un état
//! de l'écriture à la fois ([`EtatEcriture`] : une date, les comptes de ses
//! lignes à cette date, et si l'une d'elles porte un code TVA).

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;

/// Les deux bornes de gel d'un compte (`None` = aucune).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AccountFreeze {
    /// Gel complet, borne incluse.
    pub full_through: Option<NaiveDate>,
    /// Gel des montants, borne incluse.
    pub amounts_through: Option<NaiveDate>,
}

/// Le niveau d'un gel. L'ordre des variantes est celui de la sévérité : `Full`
/// est le plus strict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FreezeLevel {
    /// Gel complet : l'écriture est en lecture seule.
    Full,
    /// Gel des montants : seuls les attributs restent modifiables.
    Amounts,
}

impl FreezeLevel {
    /// La valeur exposée par l'API (`details.level`) : `"full"` ou `"amounts"`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Amounts => "amounts",
        }
    }
}

/// Le niveau de gel d'un compte à une date, et la borne qui s'applique :
/// `Full` si `date ≤ full_through`, sinon `Amounts` si `date ≤ amounts_through`,
/// sinon rien. Seuil **inclusif**.
pub fn level_at(freeze: &AccountFreeze, date: NaiveDate) -> Option<(FreezeLevel, NaiveDate)> {
    if let Some(full) = freeze.full_through
        && date <= full
    {
        return Some((FreezeLevel::Full, full));
    }
    if let Some(amounts) = freeze.amounts_through
        && date <= amounts
    {
        return Some((FreezeLevel::Amounts, amounts));
    }
    None
}

/// Ce qui gèle une écriture : le compte, son numéro, le niveau et la borne.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrozenBy {
    pub account_id: i64,
    pub account_number: String,
    pub level: FreezeLevel,
    pub through: NaiveDate,
}

/// Les gels de compte d'une écriture datée `date` dont les lignes portent les
/// comptes `comptes` (`(identifiant, numéro, bornes)`, doublons admis) : **au
/// plus un par niveau**, du plus strict au moins strict (`Full`, puis
/// `Amounts`) ; à chaque niveau, le compte au plus petit numéro (ordre des
/// chaînes `accounts.number`), puis au plus petit identifiant — un résultat
/// déterministe. Vide si aucun compte n'est gelé à cette date.
///
/// Story 88-2 (AC-1) : un gel par niveau, et non le seul plus strict, pour
/// qu'une écriture sous gel complet d'un compte et gel des montants d'un autre
/// montre les deux (`freezes`, « Aussi : … » à l'écran).
pub fn entry_freeze(date: NaiveDate, comptes: &[(i64, String, AccountFreeze)]) -> Vec<FrozenBy> {
    [FreezeLevel::Full, FreezeLevel::Amounts]
        .into_iter()
        .filter_map(|niveau| {
            comptes
                .iter()
                .filter_map(|(id, number, freeze)| {
                    level_at(freeze, date)
                        .filter(|(level, _)| *level == niveau)
                        .map(|(level, through)| (level, number, *id, through))
                })
                .min_by(|a, b| (a.1, a.2).cmp(&(b.1, b.2)))
                .map(|(level, number, account_id, through)| FrozenBy {
                    account_id,
                    account_number: number.clone(),
                    level,
                    through,
                })
        })
        .collect()
}

/// Un geste sur une écriture, tel que les gels le jugent (Story 88-2, AC-1 —
/// remplace `EntryGesture` de la Story 88-1b : créer, supprimer et changer la
/// date, un compte ou un montant sont `Amounts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gesture {
    /// Créer ou supprimer une écriture ; changer sa date, un compte, un montant
    /// ou la partie en devise d'une ligne, le nombre ou l'ordre des lignes.
    Amounts,
    /// Changer les attributs de TVA d'une ligne (code, rôle, groupe, base) —
    /// geste « attributs de ligne » (Epic 82) et `PUT` dont seules les colonnes
    /// de TVA diffèrent (`update_gesture` de `kesh-db`, Story 84-2).
    VatAttributes,
    /// Changer les autres attributs : journal, libellé, comptes analytiques,
    /// lettrage — ou ne rien changer.
    OtherAttributes,
    /// Joindre une pièce justificative à l'écriture (Story 41-2). Le geste
    /// ajoute une pièce et ne change rien aux livres.
    AttachDocument,
    /// Effacer une pièce justificative de l'écriture (Story 41-2), qu'elle ait
    /// été jointe avant ou après le gel : le moteur ne les distingue pas.
    DeleteDocument,
}

/// Un gel qui pèse sur une écriture — la **cause** d'un verdict (Story 88-2,
/// AC-1). Il ne porte pas la date tentée : elle appartient au geste, que
/// l'écrivain connaît.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gel {
    /// L'exercice de l'écriture est clos. Le nom n'est lu qu'à l'écran
    /// (`Some`) ; les écrivains ne le lisent pas (`None`).
    FiscalYearClosed { fiscal_year_name: Option<String> },
    /// Un exercice **postérieur** est clos : son bilan cumulatif reprend
    /// l'écriture. L'identifiant est celui que porte le refus de l'écrivain.
    LaterFiscalYearClosed {
        fiscal_year_id: i64,
        fiscal_year_name: String,
    },
    /// L'écriture est **comptée** par un décompte de TVA déposé (portée a de la
    /// conception, Story 84-2) : une de ses lignes figure à l'instantané du
    /// décompte, **quelle que soit** la date de l'état. Montants et attributs de
    /// TVA figés ; les autres attributs restent modifiables, et les pièces se
    /// joignent et s'effacent (le décompte ne porte pas sur elles). Code
    /// `VAT_RETURN_FROZEN`, qui est aussi celui du refus HTTP.
    VatReturnFrozen {
        vat_return_id: i64,
        period_start: NaiveDate,
        period_end: NaiveDate,
    },
    /// La date de l'état est dans la **période** d'un décompte de TVA déposé et
    /// non rouvert (portée b, Story 84-2). `lignes_codees` dit si l'état porte
    /// au moins une ligne codée : sans ligne codée, les montants restent permis
    /// (une écriture sans TVA ne change pas le décompte), mais pas les
    /// attributs de TVA (le geste ferait porter un code à une ligne de la
    /// période). Les pièces se joignent et s'effacent. Code `VAT_PERIOD_FILED`,
    /// qui est aussi celui du refus HTTP.
    VatPeriodFiled {
        vat_return_id: i64,
        period_start: NaiveDate,
        period_end: NaiveDate,
        lignes_codees: bool,
    },
    /// Une ligne porte un compte gelé complètement à la date de l'écriture.
    AccountFrozenFull {
        account_id: i64,
        account_number: String,
        through: NaiveDate,
    },
    /// La date de l'écriture est dans la période verrouillée. Montants et
    /// attributs de TVA refusés (le code TVA est figé, même accusé) ; les
    /// autres attributs avec accusé ; une pièce se joint, aucune ne s'efface.
    /// Code `PERIOD_LOCKED`.
    PeriodLocked { through: NaiveDate },
    /// Une ligne porte un compte gelé en montants à la date de l'écriture.
    AccountFrozenAmounts {
        account_id: i64,
        account_number: String,
        through: NaiveDate,
    },
}

impl Gel {
    /// Le rang du gel, du plus strict (0) au moins strict (6) — motif en tête
    /// du module. Les deux gels d'exercice partagent une ligne de la table, non
    /// un rang : l'exercice de l'écriture parle avant l'exercice postérieur.
    pub fn rank(&self) -> u8 {
        match self {
            Self::FiscalYearClosed { .. } => 0,
            Self::LaterFiscalYearClosed { .. } => 1,
            Self::VatReturnFrozen { .. } => 2,
            Self::VatPeriodFiled { .. } => 3,
            Self::AccountFrozenFull { .. } => 4,
            Self::PeriodLocked { .. } => 5,
            Self::AccountFrozenAmounts { .. } => 6,
        }
    }

    /// Le code de la cause, exposé par l'écran (`editPermission`, et
    /// `modificationBlockedBy` pour le gel complet) — ⚠️ une **cause**
    /// d'écran : le refus HTTP d'un gel de compte reste `ACCOUNT_FROZEN` ;
    /// ceux des deux gels de TVA portent le même code que leur cause. Joindre
    /// une pièce et en effacer une rendent `JOURNAL_ENTRY_DOCUMENT_FROZEN` pour
    /// tout gel, cette cause dans `details.cause` (Story 41-4a).
    pub fn code(&self) -> &'static str {
        match self {
            Self::FiscalYearClosed { .. } => "FISCAL_YEAR_CLOSED",
            Self::LaterFiscalYearClosed { .. } => "LATER_FISCAL_YEAR_CLOSED",
            Self::VatReturnFrozen { .. } => "VAT_RETURN_FROZEN",
            Self::VatPeriodFiled { .. } => "VAT_PERIOD_FILED",
            Self::AccountFrozenFull { .. } => "ACCOUNT_FROZEN_FULL",
            Self::PeriodLocked { .. } => "PERIOD_LOCKED",
            Self::AccountFrozenAmounts { .. } => "ACCOUNT_FROZEN_AMOUNTS",
        }
    }

    /// L'étiquette **non traduite** : le nom de l'exercice, la borne du verrou
    /// (`AAAA-MM-JJ`), le numéro du compte ; `None` sinon.
    pub fn label(&self) -> Option<String> {
        match self {
            Self::FiscalYearClosed { fiscal_year_name } => fiscal_year_name.clone(),
            Self::LaterFiscalYearClosed {
                fiscal_year_name, ..
            } => Some(fiscal_year_name.clone()),
            Self::VatReturnFrozen { .. } | Self::VatPeriodFiled { .. } => None,
            Self::AccountFrozenFull { account_number, .. }
            | Self::AccountFrozenAmounts { account_number, .. } => Some(account_number.clone()),
            Self::PeriodLocked { through } => Some(through.to_string()),
        }
    }

    /// Le gel de compte d'un [`FrozenBy`].
    fn of_account(by: &FrozenBy) -> Self {
        match by.level {
            FreezeLevel::Full => Self::AccountFrozenFull {
                account_id: by.account_id,
                account_number: by.account_number.clone(),
                through: by.through,
            },
            FreezeLevel::Amounts => Self::AccountFrozenAmounts {
                account_id: by.account_id,
                account_number: by.account_number.clone(),
                through: by.through,
            },
        }
    }

    /// Le [`FrozenBy`] d'un gel de compte (`None` pour un autre gel) — ce que
    /// le refus `ACCOUNT_FROZEN` des dépôts reçoit.
    pub fn frozen_by(&self) -> Option<FrozenBy> {
        match self {
            Self::AccountFrozenFull {
                account_id,
                account_number,
                through,
            } => Some(FrozenBy {
                account_id: *account_id,
                account_number: account_number.clone(),
                level: FreezeLevel::Full,
                through: *through,
            }),
            Self::AccountFrozenAmounts {
                account_id,
                account_number,
                through,
            } => Some(FrozenBy {
                account_id: *account_id,
                account_number: account_number.clone(),
                level: FreezeLevel::Amounts,
                through: *through,
            }),
            _ => None,
        }
    }
}

/// Le verdict d'un gel, ou d'un ensemble de gels, sur un geste.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Permis.
    Allowed,
    /// Permis avec l'accusé de l'Administrateur — **un refus** pour qui n'a pas
    /// de canal d'accusé (les écrivains du journal, [`writer_refusal`]).
    NeedsAcknowledgement(Gel),
    /// Refusé.
    Refused(Gel),
}

impl Verdict {
    /// La sévérité : `Refused` (2) > `NeedsAcknowledgement` (1) > `Allowed` (0).
    fn severity(&self) -> u8 {
        match self {
            Self::Allowed => 0,
            Self::NeedsAcknowledgement(_) => 1,
            Self::Refused(_) => 2,
        }
    }

    /// La cause (`None` pour `Allowed`).
    pub fn cause(&self) -> Option<&Gel> {
        match self {
            Self::Allowed => None,
            Self::NeedsAcknowledgement(g) | Self::Refused(g) => Some(g),
        }
    }
}

/// **La** table des gels (Story 88-2, AC-1) — celle de la conception, ligne à
/// ligne ; aucune autre table ne décide d'un gel.
///
/// | Gel | `Amounts` | `VatAttributes` | `OtherAttributes` | `AttachDocument` | `DeleteDocument` |
/// |---|---|---|---|---|---|
/// | exercice clos, exercice postérieur clos | refusé | refusé | accusé | permis | refusé |
/// | écriture comptée par un décompte déposé (`VatReturnFrozen`) | refusé | refusé | permis | permis | permis |
/// | période déposée, état avec ligne codée (`VatPeriodFiled`) | refusé | refusé | permis | permis | permis |
/// | période déposée, état sans ligne codée | **permis** | refusé | permis | permis | permis |
/// | gel complet | refusé | refusé | refusé | refusé | refusé |
/// | verrou de période | refusé | **refusé** | accusé | permis | refusé |
/// | gel des montants | refusé | permis | permis | permis | permis |
///
/// Story 84-2 (C-2-2) : la règle « une écriture sans ligne codée reste
/// permise » vit ici, portée par le gel (`lignes_codees`) ; `VatAttributes`
/// reste refusé sans ligne codée, le geste ferait porter un code à une ligne de
/// la période.
///
/// Sous verrou de période, le code TVA d'une ligne est **figé** (décision du
/// mainteneur, Epic 84) : un accusé ne suffit pas à le changer, comme le dit
/// déjà le formulaire d'écriture (« ni les codes TVA »). Le refus porte le
/// code du verrou, `PERIOD_LOCKED`.
///
/// Story 41-2 : aucune case des deux gestes sur une pièce n'est « accusé ».
/// Joindre ne change rien aux livres et reste permis partout, sauf sous gel
/// complet, qui met l'écriture et ses pièces en lecture seule ; effacer est
/// refusé dès que les livres sont arrêtés (exercice clos, exercice postérieur
/// clos, verrou de période, gel complet).
pub fn verdict_of(gel: &Gel, gesture: Gesture) -> Verdict {
    use Gesture::*;
    #[derive(Clone, Copy)]
    enum Case {
        Permis,
        Accuse,
        Refuse,
    }
    use Case::*;
    let case = match (gel, gesture) {
        (
            Gel::VatPeriodFiled {
                lignes_codees: false,
                ..
            },
            Amounts,
        ) => Permis,
        (_, Amounts) => Refuse,
        (Gel::FiscalYearClosed { .. } | Gel::LaterFiscalYearClosed { .. }, VatAttributes) => Refuse,
        (Gel::FiscalYearClosed { .. } | Gel::LaterFiscalYearClosed { .. }, OtherAttributes) => {
            Accuse
        }
        (Gel::FiscalYearClosed { .. } | Gel::LaterFiscalYearClosed { .. }, AttachDocument) => {
            Permis
        }
        (Gel::FiscalYearClosed { .. } | Gel::LaterFiscalYearClosed { .. }, DeleteDocument) => {
            Refuse
        }
        (Gel::VatReturnFrozen { .. } | Gel::VatPeriodFiled { .. }, VatAttributes) => Refuse,
        (Gel::VatReturnFrozen { .. } | Gel::VatPeriodFiled { .. }, OtherAttributes) => Permis,
        (Gel::VatReturnFrozen { .. } | Gel::VatPeriodFiled { .. }, AttachDocument) => Permis,
        (Gel::VatReturnFrozen { .. } | Gel::VatPeriodFiled { .. }, DeleteDocument) => Permis,
        (Gel::AccountFrozenFull { .. }, _) => Refuse,
        (Gel::PeriodLocked { .. }, VatAttributes) => Refuse,
        (Gel::PeriodLocked { .. }, OtherAttributes) => Accuse,
        (Gel::PeriodLocked { .. }, AttachDocument) => Permis,
        (Gel::PeriodLocked { .. }, DeleteDocument) => Refuse,
        (Gel::AccountFrozenAmounts { .. }, _) => Permis,
    };
    match case {
        Permis => Verdict::Allowed,
        Accuse => Verdict::NeedsAcknowledgement(gel.clone()),
        Refuse => Verdict::Refused(gel.clone()),
    }
}

/// Ce qu'un ensemble de gels permet sur une écriture, geste par geste, et les
/// gels actifs (Story 88-2, AC-1, AC-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditPermission {
    pub amounts: Verdict,
    pub vat_attributes: Verdict,
    pub other_attributes: Verdict,
    /// Joindre une pièce (Story 41-2).
    pub attach_document: Verdict,
    /// Effacer une pièce (Story 41-2).
    pub delete_document: Verdict,
    /// Tous les gels actifs, du plus strict au moins strict (rang).
    pub freezes: Vec<Gel>,
}

impl EditPermission {
    /// Le verdict d'un geste.
    pub fn verdict(&self, gesture: Gesture) -> &Verdict {
        match gesture {
            Gesture::Amounts => &self.amounts,
            Gesture::VatAttributes => &self.vat_attributes,
            Gesture::OtherAttributes => &self.other_attributes,
            Gesture::AttachDocument => &self.attach_document,
            Gesture::DeleteDocument => &self.delete_document,
        }
    }
}

/// **Première lectrice** de [`verdict_of`] : pour chaque geste, le verdict le
/// plus strict (`Refused` > `NeedsAcknowledgement` > `Allowed`) et, à verdict
/// égal, la cause du rang le plus strict (puis la première reçue) ; plus la
/// liste des gels, triée au rang.
///
/// Lectrices de production : l'écran (`journal_entries::modification_state`),
/// la réaffectation analytique et le lettrage manuel (qui ne lisent que le
/// refus par gel complet, sur `OtherAttributes`).
///
/// # Où se remplissent les faits de TVA (Story 84-2, AC-5)
///
/// Les faits des décomptes déposés ([`GelFacts::vat_returns_filed`],
/// [`GelFacts::vat_returns_counting`], [`GelFacts::vat_periods_reopened`]) se
/// lisent par **une** fonction de `kesh-db`
/// (`vat_returns::filed_freeze_facts_in_tx`), qu'appellent les écrivains du
/// journal, la lecture des faits du geste « attributs de ligne »
/// (`project_reassignment::entry_gel_facts_in_tx`) et les faits d'écran
/// (`journal_entries::screen_freeze_facts_many`).
pub fn edit_permission(gels: &[Gel]) -> EditPermission {
    let mut freezes = gels.to_vec();
    freezes.sort_by_key(Gel::rank);
    let pour = |gesture: Gesture| {
        let mut meilleur = Verdict::Allowed;
        for gel in &freezes {
            let v = verdict_of(gel, gesture);
            if v.severity() > meilleur.severity() {
                meilleur = v;
            }
        }
        meilleur
    };
    EditPermission {
        amounts: pour(Gesture::Amounts),
        vat_attributes: pour(Gesture::VatAttributes),
        other_attributes: pour(Gesture::OtherAttributes),
        attach_document: pour(Gesture::AttachDocument),
        delete_document: pour(Gesture::DeleteDocument),
        freezes,
    }
}

/// **Seconde lectrice** de [`verdict_of`] : le refus d'un **écrivain** — du
/// journal (création, modification, suppression) ou des pièces d'une écriture
/// (joindre, effacer : Story 41-2) —, qui n'a aucun canal d'accusé : tout
/// verdict autre que `Allowed` y est un refus (AC-1 bis).
///
/// Rend l'**indice**, dans la tranche reçue, du gel retenu : le minimum de
/// (rang, indice) parmi les gels dont le verdict n'est pas `Allowed` ; `None` si
/// le geste passe. L'indice désigne le gel **et** l'état qui le porte : au
/// `PUT`, l'écrivain concatène les gels de l'état « avant » puis ceux de l'état
/// « après », si bien qu'à rang égal l'état « avant » parle d'abord.
///
/// ⚠️ La cause **diffère** de celle d'[`edit_permission`] quand les verdicts
/// diffèrent : sous exercice clos et gel complet, `OtherAttributes` est refusé
/// ici par l'exercice (rang), là par le gel complet (verdict le plus strict).
/// Pour `Amounts`, aucune case n'est « accusé » : les deux causes coïncident.
/// De même pour `AttachDocument` et `DeleteDocument` (Story 41-2) : la cause du
/// refus est **toujours** celle que montre l'écran.
pub fn writer_refusal(gels: &[Gel], gesture: Gesture) -> Option<usize> {
    gels.iter()
        .enumerate()
        .filter(|(_, g)| verdict_of(g, gesture) != Verdict::Allowed)
        .min_by_key(|(i, g)| (g.rank(), *i))
        .map(|(i, _)| i)
}

/// Le statut de l'exercice de l'écriture, tel que les gels le lisent.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FiscalYearFact {
    pub closed: bool,
    /// Le nom, lu à l'écran seul (`None` chez les écrivains).
    pub name: Option<String>,
}

/// Les faits dont naissent les gels d'une écriture (Story 88-2, AC-2). Tous
/// facultatifs : l'appel précoce des écrivains ne fournit que l'exercice, la
/// réaffectation et le lettrage manuel que les bornes de compte.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GelFacts {
    /// L'exercice de l'écriture.
    pub fiscal_year: Option<FiscalYearFact>,
    /// Un exercice postérieur clos : `(identifiant, nom)`.
    pub later_closed: Option<(i64, String)>,
    /// La borne du verrou de période (`companies.books_locked_through`).
    pub books_locked_through: Option<NaiveDate>,
    /// Les bornes des comptes concernés : `(identifiant, numéro, bornes)`.
    pub accounts: Vec<(i64, String, AccountFreeze)>,
    /// Les décomptes de TVA **déposés** (statut `filed`) dont la période peut
    /// couvrir la date des états jugés — portée b, gel [`Gel::VatPeriodFiled`]
    /// (Story 84-2). Vide par défaut.
    pub vat_returns_filed: Vec<FiledVatReturn>,
    /// Les décomptes de TVA **déposés** qui comptent l'écriture (une de ses
    /// lignes figure à leur instantané) — portée a, gel [`Gel::VatReturnFrozen`]
    /// (Story 84-2). Vide par défaut, et toujours à la création.
    pub vat_returns_counting: Vec<FiledVatReturn>,
    /// Les versions de période **rouvertes** (statut `reopened`) qui couvrent
    /// les dates jugées : elles ne gèlent rien, elles servent l'exception de
    /// la concordance annuelle (Q-2-5). Vide par défaut.
    pub vat_periods_reopened: Vec<ReopenedVatPeriod>,
}

/// Un décompte de TVA déposé, tel que les gels le lisent (Story 84-2, AC-3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FiledVatReturn {
    pub id: i64,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    /// Genre `annual` : la concordance annuelle.
    pub annual: bool,
    /// L'instant du dépôt, lu par l'exception de la concordance.
    pub filed_at: NaiveDateTime,
}

/// Une version de période rouverte (Story 84-2, AC-3, Q-2-5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReopenedVatPeriod {
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub reopened_at: NaiveDateTime,
}

/// L'ordre des gels de TVA de même rang (Story 84-2, AC-3, C-2-18) : les
/// décomptes de période d'abord, par `period_start` puis `id` croissants, la
/// concordance en dernier — la réouverture d'un décompte de période est un
/// remède, celle d'une concordance n'existe pas. **Une** clé, lue par
/// [`gels_from_facts`] et par la lecture des faits de `kesh-db`.
pub fn ordre_des_decomptes(d: &FiledVatReturn) -> (bool, NaiveDate, i64) {
    (d.annual, d.period_start, d.id)
}

/// **Un** état d'une écriture : une date, les comptes de ses lignes à cette
/// date et si l'une d'elles porte un code TVA — l'écriture existante,
/// l'écriture proposée à la création, ou l'état « avant » ou « après » d'un
/// `PUT`.
#[derive(Debug, Clone, Copy)]
pub struct EtatEcriture<'a> {
    pub date: NaiveDate,
    pub account_ids: &'a [i64],
    /// Au moins une ligne de l'état porte un code TVA (`vat_code_id` présent en
    /// base, `vat` présent dans un corps — C-2-7). Lu par
    /// [`Gel::VatPeriodFiled`] seul.
    pub coded: bool,
}

/// **Le seul** endroit où des faits deviennent des [`Gel`] (Story 88-2, AC-2),
/// dans l'ordre du rang. Les gels de compte se calculent compte par compte à la
/// date de **cet** état ([`entry_freeze`]), sur les seuls comptes de l'état —
/// jamais sur le produit des dates et des comptes de deux états.
///
/// Story 84-2 (AC-3) — après les gels d'exercice : un [`Gel::VatReturnFrozen`]
/// par décompte qui compte l'écriture (**sans** condition de date), puis un
/// [`Gel::VatPeriodFiled`] par décompte déposé dont la période contient la date
/// de l'état (bornes **incluses**), chacun dans l'ordre de
/// [`ordre_des_decomptes`]. **Exception** (Q-2-5) : une concordance annuelle
/// n'émet aucun gel pour un état daté d'une période rouverte **après** son
/// dépôt (`reopened_at > filed_at`, strict).
pub fn gels_from_facts(facts: &GelFacts, etat: EtatEcriture<'_>) -> Vec<Gel> {
    let mut gels = Vec::new();
    if let Some(fy) = &facts.fiscal_year
        && fy.closed
    {
        gels.push(Gel::FiscalYearClosed {
            fiscal_year_name: fy.name.clone(),
        });
    }
    if let Some((id, name)) = &facts.later_closed {
        gels.push(Gel::LaterFiscalYearClosed {
            fiscal_year_id: *id,
            fiscal_year_name: name.clone(),
        });
    }
    // L'exception de la concordance (Q-2-5) : la date de l'état est couverte
    // par une période rouverte après le dépôt de cette concordance.
    let rouverte_apres = |d: &FiledVatReturn| {
        d.annual
            && facts.vat_periods_reopened.iter().any(|r| {
                r.period_start <= etat.date
                    && etat.date <= r.period_end
                    && r.reopened_at > d.filed_at
            })
    };
    let tries = |liste: &[FiledVatReturn]| {
        let mut v: Vec<FiledVatReturn> = liste
            .iter()
            .filter(|d| !rouverte_apres(d))
            .cloned()
            .collect();
        v.sort_by_key(ordre_des_decomptes);
        v
    };
    for d in tries(&facts.vat_returns_counting) {
        gels.push(Gel::VatReturnFrozen {
            vat_return_id: d.id,
            period_start: d.period_start,
            period_end: d.period_end,
        });
    }
    for d in tries(&facts.vat_returns_filed) {
        if d.period_start <= etat.date && etat.date <= d.period_end {
            gels.push(Gel::VatPeriodFiled {
                vat_return_id: d.id,
                period_start: d.period_start,
                period_end: d.period_end,
                lignes_codees: etat.coded,
            });
        }
    }
    let comptes: Vec<(i64, String, AccountFreeze)> = facts
        .accounts
        .iter()
        .filter(|(id, _, _)| etat.account_ids.contains(id))
        .cloned()
        .collect();
    let mut gels_de_compte = entry_freeze(etat.date, &comptes)
        .iter()
        .map(Gel::of_account)
        .collect::<Vec<_>>();
    // Le gel complet avant le verrou, le gel des montants après (rang).
    let montants = gels_de_compte
        .iter()
        .position(|g| matches!(g, Gel::AccountFrozenAmounts { .. }))
        .map(|i| gels_de_compte.remove(i));
    gels.append(&mut gels_de_compte);
    if let Some(through) = facts.books_locked_through
        && etat.date <= through
    {
        gels.push(Gel::PeriodLocked { through });
    }
    gels.extend(montants);
    gels
}

/// La partie « montants » d'une ligne, telle que le gel la compare : compte,
/// débit, crédit et partie en devise (montant, cours, provenance). Les montants
/// se comparent **en valeur** (`1.0 == 1.00`). Le compte analytique n'en fait
/// pas partie : c'est un attribut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineAmounts<'a> {
    pub account_id: i64,
    pub debit: Decimal,
    pub credit: Decimal,
    /// `(montant en devise, cours, provenance)` ; `None` pour une ligne en
    /// devise principale.
    pub foreign: Option<(Decimal, Option<Decimal>, Option<&'a str>)>,
}

/// Classe la modification d'une écriture : `OtherAttributes` si la date, le
/// nombre de lignes et, ligne à ligne **dans l'ordre**, le compte, le débit, le
/// crédit et la partie en devise sont identiques ; sinon `Amounts` (Story 88-2 :
/// un [`Gesture`]). Il ne voit que les montants : `VatAttributes` est rendu par
/// `update_gesture` de `kesh-db`, qui y ajoute la comparaison des colonnes de
/// TVA (Story 84-2, AC-4, C-2-4).
///
/// ⚠️ **Choix conservateur** : des lignes identiques dans un autre ordre
/// comptent comme `Amounts` — l'ordre fait partie de l'écriture telle
/// qu'elle se lit, et une comparaison en multiensemble ouvrirait une porte que
/// rien n'exige.
///
/// Le **journal**, le libellé et les comptes analytiques n'entrent pas dans la
/// comparaison : ce sont des attributs (registre, C-1b-8).
pub fn classify_update(
    before_date: NaiveDate,
    before: &[LineAmounts<'_>],
    after_date: NaiveDate,
    after: &[LineAmounts<'_>],
) -> Gesture {
    if before_date == after_date && before == after {
        Gesture::OtherAttributes
    } else {
        Gesture::Amounts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    const BORNE: (i32, u32, u32) = (2026, 3, 31);

    fn borne() -> NaiveDate {
        d(BORNE.0, BORNE.1, BORNE.2)
    }

    fn complet() -> AccountFreeze {
        AccountFreeze {
            full_through: Some(borne()),
            amounts_through: None,
        }
    }

    fn montants() -> AccountFreeze {
        AccountFreeze {
            full_through: None,
            amounts_through: Some(borne()),
        }
    }

    /// Le seuil est inclusif, et la borne rendue est celle qui s'applique.
    #[test]
    fn level_at_is_inclusive_on_both_levels() {
        let veille = d(2026, 3, 30);
        let lendemain = d(2026, 4, 1);
        assert_eq!(
            level_at(&complet(), veille),
            Some((FreezeLevel::Full, borne()))
        );
        assert_eq!(
            level_at(&complet(), borne()),
            Some((FreezeLevel::Full, borne()))
        );
        assert_eq!(level_at(&complet(), lendemain), None);
        assert_eq!(
            level_at(&montants(), borne()),
            Some((FreezeLevel::Amounts, borne()))
        );
        assert_eq!(level_at(&montants(), lendemain), None);
        assert_eq!(level_at(&AccountFreeze::default(), veille), None);
    }

    /// Les deux bornes posées : le complet jusqu'à sa borne, les montants
    /// au-delà jusqu'à la leur.
    #[test]
    fn level_at_with_both_bounds() {
        let f = AccountFreeze {
            full_through: Some(d(2025, 12, 31)),
            amounts_through: Some(d(2026, 3, 31)),
        };
        assert_eq!(
            level_at(&f, d(2025, 12, 31)),
            Some((FreezeLevel::Full, d(2025, 12, 31)))
        );
        assert_eq!(
            level_at(&f, d(2026, 1, 1)),
            Some((FreezeLevel::Amounts, d(2026, 3, 31)))
        );
        assert_eq!(level_at(&f, d(2026, 4, 1)), None);
    }

    /// Les gels de compte d'un état : deux niveaux × date avant, à et après la
    /// borne, jugés par la table (`writer_refusal`, construite sur
    /// `verdict_of`) sur les cinq gestes (Story 88-2 : repris du test de
    /// `refuses`, supprimée).
    #[test]
    fn the_full_table_of_levels_gestures_and_dates() {
        for (freeze, niveau) in [
            (complet(), FreezeLevel::Full),
            (montants(), FreezeLevel::Amounts),
        ] {
            for date in [d(2026, 3, 30), borne(), d(2026, 4, 1)] {
                let faits = GelFacts {
                    accounts: vec![(7, "1000".to_string(), freeze)],
                    ..GelFacts::default()
                };
                let gels = gels_from_facts(
                    &faits,
                    EtatEcriture {
                        date,
                        account_ids: &[7],
                        coded: false,
                    },
                );
                for geste in GESTES {
                    let refuse = writer_refusal(&gels, geste).is_some();
                    let attendu = date <= borne()
                        && (niveau == FreezeLevel::Full || geste == Gesture::Amounts);
                    assert_eq!(refuse, attendu, "{niveau:?} {date} {geste:?}");
                }
            }
        }
    }

    /// Story 88-2 (AC-1) — `entry_freeze` rend au plus un gel par niveau, du
    /// plus strict au moins strict ; à niveau égal, le plus petit numéro, puis
    /// le plus petit identifiant.
    #[test]
    fn entry_freeze_gives_one_freeze_per_level() {
        let comptes = vec![
            (1, "1020".to_string(), montants()),
            (2, "3000".to_string(), complet()),
            (3, "6000".to_string(), AccountFreeze::default()),
            (8, "1010".to_string(), montants()),
        ];
        let gels = entry_freeze(borne(), &comptes);
        assert_eq!(gels.len(), 2, "{gels:?}");
        assert_eq!(
            (gels[0].account_id, gels[0].account_number.as_str()),
            (2, "3000")
        );
        assert_eq!(gels[0].level, FreezeLevel::Full);
        assert_eq!(gels[0].through, borne());
        assert_eq!(
            (gels[1].account_id, gels[1].level),
            (8, FreezeLevel::Amounts),
            "le plus petit numéro des comptes gelés en montants"
        );

        let egaux = vec![
            (9, "2000".to_string(), montants()),
            (4, "1100".to_string(), montants()),
            (5, "1100".to_string(), montants()),
        ];
        let gels = entry_freeze(borne(), &egaux);
        assert_eq!(gels.len(), 1);
        assert_eq!(
            (gels[0].account_id, gels[0].level),
            (4, FreezeLevel::Amounts)
        );
        assert!(entry_freeze(d(2026, 4, 1), &comptes).is_empty());
        assert!(entry_freeze(borne(), &[]).is_empty());
    }

    fn ligne(account_id: i64, debit: Decimal, credit: Decimal) -> LineAmounts<'static> {
        LineAmounts {
            account_id,
            debit,
            credit,
            foreign: None,
        }
    }

    /// Chaque champ qui change rend `ChangeAmounts` ; rien de ce qu'on compare
    /// ne change → `ChangeAttributes` (le journal, le libellé et les projets
    /// n'entrent pas dans la comparaison).
    #[test]
    fn classify_update_each_field() {
        let date = borne();
        let base = vec![ligne(1, dec!(100), dec!(0)), ligne(2, dec!(0), dec!(100))];
        assert_eq!(
            classify_update(date, &base, date, &base),
            Gesture::OtherAttributes
        );
        // Montants en valeur : 100 == 100.00.
        let echelle = vec![
            ligne(1, dec!(100.00), dec!(0)),
            ligne(2, dec!(0), dec!(100.00)),
        ];
        assert_eq!(
            classify_update(date, &base, date, &echelle),
            Gesture::OtherAttributes
        );
        // La date.
        assert_eq!(
            classify_update(date, &base, d(2026, 3, 30), &base),
            Gesture::Amounts
        );
        // Le compte.
        let compte = vec![ligne(3, dec!(100), dec!(0)), ligne(2, dec!(0), dec!(100))];
        assert_eq!(
            classify_update(date, &base, date, &compte),
            Gesture::Amounts
        );
        // Le débit et le crédit.
        let montant = vec![ligne(1, dec!(90), dec!(0)), ligne(2, dec!(0), dec!(90))];
        assert_eq!(
            classify_update(date, &base, date, &montant),
            Gesture::Amounts
        );
        // Une ligne de plus.
        let mut plus = base.clone();
        plus.push(ligne(4, dec!(0), dec!(0)));
        assert_eq!(classify_update(date, &base, date, &plus), Gesture::Amounts);
        // Le même multiensemble dans un autre ordre : choix conservateur.
        let inverse = vec![base[1], base[0]];
        assert_eq!(
            classify_update(date, &base, date, &inverse),
            Gesture::Amounts
        );
        // La partie en devise : montant, cours, provenance.
        let devise = |m: Decimal, c: Decimal, s: &'static str| {
            vec![
                LineAmounts {
                    foreign: Some((m, Some(c), Some(s))),
                    ..base[0]
                },
                base[1],
            ]
        };
        let ref_devise = devise(dec!(95), dec!(1.05), "afc");
        assert_eq!(
            classify_update(
                date,
                &ref_devise,
                date,
                &devise(dec!(95), dec!(1.05), "afc")
            ),
            Gesture::OtherAttributes
        );
        for autre in [
            devise(dec!(96), dec!(1.05), "afc"),
            devise(dec!(95), dec!(1.06), "afc"),
            devise(dec!(95), dec!(1.05), "manual"),
            base.clone(),
        ] {
            assert_eq!(
                classify_update(date, &ref_devise, date, &autre),
                Gesture::Amounts
            );
        }
    }

    // -----------------------------------------------------------------------
    // Story 88-2 — la table, le rang, la combinaison, les deux lectrices
    // -----------------------------------------------------------------------

    /// Les trois gestes des écrivains du journal, sur l'écriture elle-même.
    const GESTES_D_ECRITURE: [Gesture; 3] = [
        Gesture::Amounts,
        Gesture::VatAttributes,
        Gesture::OtherAttributes,
    ];

    /// Tous les gestes, dans l'ordre des colonnes de la table (Story 41-2 : les
    /// deux gestes sur une pièce).
    const GESTES: [Gesture; 5] = [
        Gesture::Amounts,
        Gesture::VatAttributes,
        Gesture::OtherAttributes,
        Gesture::AttachDocument,
        Gesture::DeleteDocument,
    ];

    fn lendemain() -> NaiveDate {
        d(2026, 4, 1)
    }

    fn exercice_clos() -> Gel {
        Gel::FiscalYearClosed {
            fiscal_year_name: None,
        }
    }

    fn exercice_posterieur() -> Gel {
        Gel::LaterFiscalYearClosed {
            fiscal_year_id: 42,
            fiscal_year_name: "2027".into(),
        }
    }

    /// L'écriture comptée par le décompte 11 (T1 2026).
    fn decompte() -> Gel {
        Gel::VatReturnFrozen {
            vat_return_id: 11,
            period_start: d(2026, 1, 1),
            period_end: d(2026, 3, 31),
        }
    }

    /// La période du décompte 11, état avec ou sans ligne codée.
    fn periode(lignes_codees: bool) -> Gel {
        Gel::VatPeriodFiled {
            vat_return_id: 11,
            period_start: d(2026, 1, 1),
            period_end: d(2026, 3, 31),
            lignes_codees,
        }
    }

    fn instant(y: i32, m: u32, j: u32, h: u32, mi: u32, s: u32, ms: u32) -> NaiveDateTime {
        d(y, m, j).and_hms_milli_opt(h, mi, s, ms).unwrap()
    }

    /// Un décompte déposé de période (`annual: false`).
    fn depose(id: i64, debut: NaiveDate, fin: NaiveDate) -> FiledVatReturn {
        FiledVatReturn {
            id,
            period_start: debut,
            period_end: fin,
            annual: false,
            filed_at: instant(2026, 4, 10, 9, 0, 0, 0),
        }
    }

    /// La concordance 2026, déposée le 2027-02-15 à 10:00.
    fn concordance() -> FiledVatReturn {
        FiledVatReturn {
            id: 90,
            period_start: d(2026, 1, 1),
            period_end: d(2026, 12, 31),
            annual: true,
            filed_at: instant(2027, 2, 15, 10, 0, 0, 0),
        }
    }

    fn gel_complet_de(account_id: i64, numero: &str) -> Gel {
        Gel::AccountFrozenFull {
            account_id,
            account_number: numero.into(),
            through: borne(),
        }
    }

    fn gel_montants_de(account_id: i64, numero: &str) -> Gel {
        Gel::AccountFrozenAmounts {
            account_id,
            account_number: numero.into(),
            through: borne(),
        }
    }

    fn gel_complet(numero: &str) -> Gel {
        gel_complet_de(1, numero)
    }

    fn gel_montants(numero: &str) -> Gel {
        gel_montants_de(2, numero)
    }

    fn verrou() -> Gel {
        Gel::PeriodLocked { through: borne() }
    }

    /// Les sept gels, dans l'ordre du rang.
    fn six_gels() -> Vec<Gel> {
        vec![
            exercice_clos(),
            exercice_posterieur(),
            decompte(),
            periode(true),
            gel_complet("1000"),
            verrou(),
            gel_montants("1100"),
        ]
    }

    /// AC-1 (88-2), AC-2 (84-2), AC1 et AC2 (41-2) — la table de la conception,
    /// ligne à ligne : huit lignes (les deux états de la période déposée) × cinq
    /// gestes, quarante cases.
    #[test]
    fn verdict_of_the_forty_cells() {
        #[derive(Clone, Copy)]
        enum A {
            Permis,
            Accuse,
            Refuse,
        }
        use A::*;
        let table = [
            (exercice_clos(), [Refuse, Refuse, Accuse, Permis, Refuse]),
            (
                exercice_posterieur(),
                [Refuse, Refuse, Accuse, Permis, Refuse],
            ),
            (decompte(), [Refuse, Refuse, Permis, Permis, Permis]),
            (periode(true), [Refuse, Refuse, Permis, Permis, Permis]),
            (periode(false), [Permis, Refuse, Permis, Permis, Permis]),
            (
                gel_complet("1000"),
                [Refuse, Refuse, Refuse, Refuse, Refuse],
            ),
            (verrou(), [Refuse, Refuse, Accuse, Permis, Refuse]),
            (
                gel_montants("1100"),
                [Refuse, Permis, Permis, Permis, Permis],
            ),
        ];
        let mut cases = 0;
        for (gel, attendus) in &table {
            for (geste, attendu) in GESTES.iter().zip(attendus) {
                let attendu = match attendu {
                    Permis => Verdict::Allowed,
                    Accuse => Verdict::NeedsAcknowledgement(gel.clone()),
                    Refuse => Verdict::Refused(gel.clone()),
                };
                assert_eq!(verdict_of(gel, *geste), attendu, "{gel:?} {geste:?}");
                cases += 1;
            }
        }
        assert_eq!(cases, 40);
    }

    /// AC-1 (84-2) — le rang complet, 0 à 6.
    #[test]
    fn the_full_rank_from_zero_to_six() {
        let rangs: Vec<u8> = six_gels().iter().map(Gel::rank).collect();
        assert_eq!(rangs, vec![0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(periode(false).rank(), 3);
    }

    /// AC-1 — le rang, du plus strict au moins strict, est l'ordre de
    /// `six_gels` ; `edit_permission` rend `freezes` dans cet ordre, quel que
    /// soit l'ordre reçu.
    #[test]
    fn the_rank_orders_the_freezes() {
        let gels = six_gels();
        for w in gels.windows(2) {
            assert!(w[0].rank() < w[1].rank(), "{:?} avant {:?}", w[0], w[1]);
        }
        let mut melange = gels.clone();
        melange.reverse();
        assert_eq!(edit_permission(&melange).freezes, gels);
    }

    /// AC-1 — deux gels : le verdict le plus strict ; à verdict égal, la cause
    /// du rang le plus strict.
    #[test]
    fn edit_permission_combines_two_freezes() {
        // Verrou de période et gel des montants : montants et attributs de TVA
        // refusés par le verrou, autres attributs avec accusé (verrou).
        let p = edit_permission(&[gel_montants("1100"), verrou()]);
        assert_eq!(p.amounts, Verdict::Refused(verrou()));
        assert_eq!(p.vat_attributes, Verdict::Refused(verrou()));
        assert_eq!(p.other_attributes, Verdict::NeedsAcknowledgement(verrou()));
        assert_eq!(p.freezes, vec![verrou(), gel_montants("1100")]);

        // Exercice clos et gel complet : autres attributs refusés par le gel
        // complet (verdict le plus strict), non par l'exercice (accusé).
        let p = edit_permission(&[exercice_clos(), gel_complet("1000")]);
        assert_eq!(p.amounts, Verdict::Refused(exercice_clos()));
        assert_eq!(p.vat_attributes, Verdict::Refused(exercice_clos()));
        assert_eq!(p.other_attributes, Verdict::Refused(gel_complet("1000")));

        // Aucun gel : tout est permis.
        let p = edit_permission(&[]);
        for geste in GESTES {
            assert_eq!(*p.verdict(geste), Verdict::Allowed);
        }
        assert!(p.freezes.is_empty());
    }

    /// AC5 (41-2) — les deux gestes sur une pièce, exercice clos et gel complet :
    /// effacer cite l'exercice (le rang le plus strict des deux refus), joindre le
    /// gel complet (le seul qui refuse). Les deux causes diffèrent, si bien qu'un
    /// champ pris pour l'autre se voit, dans la structure comme dans `verdict`.
    #[test]
    fn document_gestures_combine_two_freezes() {
        for gels in [
            [exercice_clos(), gel_complet("1000")],
            [gel_complet("1000"), exercice_clos()],
        ] {
            let p = edit_permission(&gels);
            assert_eq!(p.attach_document, Verdict::Refused(gel_complet("1000")));
            assert_eq!(p.delete_document, Verdict::Refused(exercice_clos()));
            assert_eq!(*p.verdict(Gesture::AttachDocument), p.attach_document);
            assert_eq!(*p.verdict(Gesture::DeleteDocument), p.delete_document);
        }
    }

    /// AC-1 — trois gels à la fois.
    #[test]
    fn edit_permission_combines_three_freezes() {
        let p = edit_permission(&[gel_montants("1100"), verrou(), gel_complet("1000")]);
        assert_eq!(p.amounts, Verdict::Refused(gel_complet("1000")));
        assert_eq!(p.vat_attributes, Verdict::Refused(gel_complet("1000")));
        assert_eq!(p.other_attributes, Verdict::Refused(gel_complet("1000")));
        assert_eq!(
            p.freezes,
            vec![gel_complet("1000"), verrou(), gel_montants("1100")]
        );
        let p = edit_permission(&[gel_montants("1100"), decompte(), verrou()]);
        assert_eq!(p.amounts, Verdict::Refused(decompte()));
        assert_eq!(p.vat_attributes, Verdict::Refused(decompte()));
        assert_eq!(p.other_attributes, Verdict::NeedsAcknowledgement(verrou()));
    }

    /// AC-1 bis — pour un écrivain, tout verdict autre que `Allowed` est un
    /// refus, et la cause se choisit au rang, puis à l'indice.
    #[test]
    fn writer_refusal_takes_the_first_by_rank_then_index() {
        assert_eq!(writer_refusal(&[], Gesture::Amounts), None);
        assert_eq!(
            writer_refusal(&[gel_montants("1100")], Gesture::OtherAttributes),
            None
        );
        assert_eq!(
            writer_refusal(&[verrou()], Gesture::OtherAttributes),
            Some(0),
            "un accusé vaut refus pour l'écrivain"
        );
        // Tranche « avant » puis « après » d'un `PUT` : l'ancienne date sous
        // le verrou, l'état « après » sous gel complet → le gel complet (rang).
        let tranche = [verrou(), gel_complet("1100")];
        assert_eq!(writer_refusal(&tranche, Gesture::Amounts), Some(1));
        // À rang égal, l'état « avant » d'abord.
        let tranche = [gel_complet("1000"), gel_complet("1100")];
        assert_eq!(writer_refusal(&tranche, Gesture::Amounts), Some(0));
        // Sous gel des montants seul, un attribut passe.
        let tranche = [gel_montants("1000"), gel_montants("1100")];
        assert_eq!(writer_refusal(&tranche, Gesture::OtherAttributes), None);
        assert_eq!(writer_refusal(&tranche, Gesture::Amounts), Some(0));
    }

    /// AC-1 bis, AC-9 — l'écart assumé : exercice clos et gel complet, geste
    /// `OtherAttributes` : `FiscalYearClosed` pour l'écrivain (rang),
    /// `AccountFrozenFull` pour l'écran (verdict le plus strict). Pour
    /// `Amounts`, les deux causes coïncident toujours.
    #[test]
    fn writer_refusal_and_edit_permission_differ_only_where_assumed() {
        let gels = [gel_complet("1000"), exercice_clos()];
        let i = writer_refusal(&gels, Gesture::OtherAttributes).unwrap();
        assert_eq!(gels[i], exercice_clos());
        assert_eq!(
            edit_permission(&gels).other_attributes,
            Verdict::Refused(gel_complet("1000"))
        );
        for a in six_gels() {
            for b in six_gels() {
                let gels = [a.clone(), b.clone()];
                let i = writer_refusal(&gels, Gesture::Amounts).unwrap();
                assert_eq!(
                    edit_permission(&gels).amounts,
                    Verdict::Refused(gels[i].clone()),
                    "{a:?} {b:?}"
                );
            }
        }
    }

    /// AC6 (41-2) — pour les deux gestes sur une pièce, l'écrivain et l'écran
    /// donnent toujours la même réponse et la même cause, sur toutes les paires
    /// de gels, dans les deux ordres (la période déposée sans ligne codée et un
    /// second gel complet, de même rang que le premier, compris).
    #[test]
    fn document_gestures_have_the_same_cause_for_both_readers() {
        let mut tous = six_gels();
        tous.push(periode(false));
        tous.push(gel_complet_de(9, "9999"));
        for a in &tous {
            for b in &tous {
                let gels = [a.clone(), b.clone()];
                let ecran = edit_permission(&gels);
                for geste in [Gesture::AttachDocument, Gesture::DeleteDocument] {
                    let ecrivain = match writer_refusal(&gels, geste) {
                        None => Verdict::Allowed,
                        Some(i) => Verdict::Refused(gels[i].clone()),
                    };
                    assert_eq!(*ecran.verdict(geste), ecrivain, "{a:?} {b:?} {geste:?}");
                }
            }
        }
    }

    /// AC-3 — l'appel précoce, sur les seuls gels d'exercice, rend la même
    /// cause que l'appel complet, pour les trois gestes d'écriture (les gestes
    /// sur une pièce sont étrangers aux écrivains du journal, et joindre est
    /// permis sous un gel d'exercice : Story 41-2) ; et l'appel précoce
    /// sur `OtherAttributes` (le `PUT`, dont le vrai geste n'est pas encore
    /// connu) rend la cause de l'appel complet sur chacun des trois gestes.
    #[test]
    fn the_early_call_gives_the_same_cause_as_the_full_call() {
        let autres = [
            decompte(),
            gel_complet("1000"),
            verrou(),
            gel_montants("1100"),
        ];
        for exercice in [vec![exercice_clos()], vec![exercice_posterieur()]] {
            let mut complet = autres.to_vec();
            complet.extend(exercice.iter().cloned());
            for geste in GESTES_D_ECRITURE {
                let precoce = writer_refusal(&exercice, geste).map(|i| exercice[i].clone());
                let tout = writer_refusal(&complet, geste).map(|i| complet[i].clone());
                assert!(
                    precoce.is_some(),
                    "un gel d'exercice ne permet aucun geste d'écriture"
                );
                assert_eq!(precoce, tout, "{geste:?}");
                let precoce_put = writer_refusal(&exercice, Gesture::OtherAttributes)
                    .map(|i| exercice[i].clone());
                assert_eq!(precoce_put, tout, "PUT {geste:?}");
            }
        }
    }

    /// AC-2 — `gels_from_facts` juge chaque état à sa date et sur ses comptes,
    /// jamais sur le produit des deux : le compte non gelé daté avant la borne
    /// (avant), le compte gelé daté après elle (après) — aucun gel.
    #[test]
    fn gels_from_facts_judges_each_state_without_cross_product() {
        let faits = GelFacts {
            accounts: vec![
                (1, "1000".to_string(), AccountFreeze::default()),
                (2, "1100".to_string(), complet()),
            ],
            ..GelFacts::default()
        };
        let avant = gels_from_facts(
            &faits,
            EtatEcriture {
                date: d(2026, 3, 1),
                account_ids: &[1],
                coded: false,
            },
        );
        let apres = gels_from_facts(
            &faits,
            EtatEcriture {
                date: lendemain(),
                account_ids: &[2],
                coded: false,
            },
        );
        assert!(avant.is_empty() && apres.is_empty(), "{avant:?} {apres:?}");
        // L'état « avant » gelé seul.
        let avant = gels_from_facts(
            &faits,
            EtatEcriture {
                date: d(2026, 3, 1),
                account_ids: &[2],
                coded: false,
            },
        );
        assert_eq!(avant, vec![gel_complet_de(2, "1100")]);
    }

    /// AC-2 — tous les faits : exercice clos (nom facultatif), exercice
    /// postérieur clos, décompte déposé (inerte), comptes, verrou ; le verrou
    /// et les gels de compte seulement si la date est au plus leur borne ; les
    /// comptes hors de l'état n'y comptent pas.
    #[test]
    fn gels_from_facts_builds_every_freeze() {
        let faits = GelFacts {
            fiscal_year: Some(FiscalYearFact {
                closed: true,
                name: Some("2026".into()),
            }),
            later_closed: Some((42, "2027".into())),
            books_locked_through: Some(borne()),
            accounts: vec![
                (1, "1000".to_string(), complet()),
                (2, "1100".to_string(), montants()),
                (3, "9999".to_string(), complet()),
            ],
            vat_returns_filed: vec![depose(11, d(2026, 1, 1), d(2026, 3, 31))],
            vat_returns_counting: vec![depose(11, d(2026, 1, 1), d(2026, 3, 31))],
            vat_periods_reopened: Vec::new(),
        };
        let gels = gels_from_facts(
            &faits,
            EtatEcriture {
                date: borne(),
                account_ids: &[1, 2],
                coded: true,
            },
        );
        assert_eq!(
            gels,
            vec![
                Gel::FiscalYearClosed {
                    fiscal_year_name: Some("2026".into())
                },
                exercice_posterieur(),
                decompte(),
                periode(true),
                gel_complet_de(1, "1000"),
                verrou(),
                gel_montants_de(2, "1100"),
            ]
        );
        let ouvert = GelFacts {
            fiscal_year: Some(FiscalYearFact {
                closed: false,
                name: None,
            }),
            later_closed: None,
            // L'écriture comptée gèle quelle que soit la date : hors de ce cas.
            vat_returns_counting: Vec::new(),
            ..faits
        };
        let gels = gels_from_facts(
            &ouvert,
            EtatEcriture {
                date: lendemain(),
                account_ids: &[1, 2],
                coded: true,
            },
        );
        assert!(gels.is_empty(), "{gels:?}");
    }

    /// AC-6 — le code et l'étiquette de chaque cause, écrits une fois.
    #[test]
    fn codes_and_labels_of_the_causes() {
        let attendus = [
            (exercice_clos(), "FISCAL_YEAR_CLOSED", None),
            (
                Gel::FiscalYearClosed {
                    fiscal_year_name: Some("2025".into()),
                },
                "FISCAL_YEAR_CLOSED",
                Some("2025"),
            ),
            (
                exercice_posterieur(),
                "LATER_FISCAL_YEAR_CLOSED",
                Some("2027"),
            ),
            (decompte(), "VAT_RETURN_FROZEN", None),
            (periode(true), "VAT_PERIOD_FILED", None),
            (periode(false), "VAT_PERIOD_FILED", None),
            (gel_complet("1000"), "ACCOUNT_FROZEN_FULL", Some("1000")),
            (verrou(), "PERIOD_LOCKED", Some("2026-03-31")),
            (gel_montants("1100"), "ACCOUNT_FROZEN_AMOUNTS", Some("1100")),
        ];
        for (gel, code, label) in attendus {
            assert_eq!(gel.code(), code);
            assert_eq!(gel.label().as_deref(), label, "{gel:?}");
        }
    }

    // --- Story 84-2 : les décomptes de TVA déposés ---------------------------

    fn etat(date: NaiveDate, coded: bool) -> EtatEcriture<'static> {
        EtatEcriture {
            date,
            account_ids: &[],
            coded,
        }
    }

    fn faits_tva(
        filed: Vec<FiledVatReturn>,
        counting: Vec<FiledVatReturn>,
        reopened: Vec<ReopenedVatPeriod>,
    ) -> GelFacts {
        GelFacts {
            vat_returns_filed: filed,
            vat_returns_counting: counting,
            vat_periods_reopened: reopened,
            ..GelFacts::default()
        }
    }

    /// AC-3 — portée b : bornes incluses (début, fin), veille et lendemain
    /// hors ; `lignes_codees` est l'état `coded`.
    #[test]
    fn the_filed_period_is_inclusive_and_carries_the_coded_state() {
        let faits = faits_tva(
            vec![depose(11, d(2026, 1, 1), d(2026, 3, 31))],
            Vec::new(),
            Vec::new(),
        );
        for (date, gele) in [
            (d(2025, 12, 31), false),
            (d(2026, 1, 1), true),
            (d(2026, 3, 31), true),
            (d(2026, 4, 1), false),
        ] {
            for coded in [true, false] {
                let gels = gels_from_facts(&faits, etat(date, coded));
                let attendu = if gele { vec![periode(coded)] } else { vec![] };
                assert_eq!(gels, attendu, "{date} codée={coded}");
            }
        }
    }

    /// AC-3 — portée a : l'écriture comptée gèle quelle que soit la date de
    /// l'état (une date hors de la période, l'état « après » d'un `PUT` qui la
    /// déplace), avant le gel de la période (rang).
    #[test]
    fn the_counting_return_freezes_whatever_the_date() {
        let t1 = depose(11, d(2026, 1, 1), d(2026, 3, 31));
        let faits = faits_tva(vec![t1.clone()], vec![t1], Vec::new());
        assert_eq!(
            gels_from_facts(&faits, etat(d(2026, 7, 1), true)),
            vec![decompte()]
        );
        assert_eq!(
            gels_from_facts(&faits, etat(d(2026, 2, 1), false)),
            vec![decompte(), periode(false)]
        );
    }

    /// AC-2, AC-3 — la table pour un écrivain : une écriture sans ligne codée
    /// de la période se crée et se supprime ; avec une ligne codée, non ; un
    /// code posé sur une écriture sans code de la période, non plus.
    #[test]
    fn a_writer_creates_an_uncoded_entry_in_a_filed_period() {
        let faits = faits_tva(
            vec![depose(11, d(2026, 1, 1), d(2026, 3, 31))],
            Vec::new(),
            Vec::new(),
        );
        let sans = gels_from_facts(&faits, etat(d(2026, 2, 1), false));
        assert_eq!(writer_refusal(&sans, Gesture::Amounts), None);
        assert_eq!(writer_refusal(&sans, Gesture::OtherAttributes), None);
        assert_eq!(writer_refusal(&sans, Gesture::VatAttributes), Some(0));
        let avec = gels_from_facts(&faits, etat(d(2026, 2, 1), true));
        assert_eq!(writer_refusal(&avec, Gesture::Amounts), Some(0));
    }

    /// AC-1 — précédences de l'écrivain : le décompte avant le gel complet ;
    /// la période avant le verrou ; l'exercice avant le décompte.
    #[test]
    fn writer_precedences_of_the_vat_freezes() {
        let tranche = [gel_complet("1000"), decompte()];
        assert_eq!(writer_refusal(&tranche, Gesture::Amounts), Some(1));
        let tranche = [verrou(), periode(true)];
        assert_eq!(writer_refusal(&tranche, Gesture::Amounts), Some(1));
        let tranche = [decompte(), exercice_clos()];
        assert_eq!(writer_refusal(&tranche, Gesture::Amounts), Some(1));
        // Sans ligne codée, la période laisse passer les montants : le verrou
        // parle.
        let tranche = [periode(false), verrou()];
        assert_eq!(writer_refusal(&tranche, Gesture::Amounts), Some(1));
    }

    /// AC-1 — l'écran sous un décompte qui compte l'écriture et un gel des
    /// montants : les autres attributs permis, la TVA refusée par le décompte.
    #[test]
    fn edit_permission_under_a_counting_return_and_an_amounts_freeze() {
        let p = edit_permission(&[gel_montants("1100"), decompte()]);
        assert_eq!(p.other_attributes, Verdict::Allowed);
        assert_eq!(p.vat_attributes, Verdict::Refused(decompte()));
        assert_eq!(p.amounts, Verdict::Refused(decompte()));
    }

    /// AC-3, Q-2-5 — la concordance déposée, puis une période rouverte
    /// **après** son dépôt : aucun gel de la concordance sur cette période ;
    /// un décompte de période déposé sur la même date gèle toujours ; hors de
    /// la période rouverte, la concordance gèle.
    #[test]
    fn the_annual_return_spares_a_period_reopened_after_it() {
        let rouverte = ReopenedVatPeriod {
            period_start: d(2026, 1, 1),
            period_end: d(2026, 3, 31),
            reopened_at: instant(2027, 2, 15, 10, 0, 0, 1),
        };
        let annuelle = concordance();
        let faits = faits_tva(
            vec![annuelle.clone()],
            vec![annuelle.clone()],
            vec![rouverte.clone()],
        );
        assert!(gels_from_facts(&faits, etat(d(2026, 2, 1), true)).is_empty());
        // Hors de la période rouverte : la concordance gèle (comptée, période).
        let gels = gels_from_facts(&faits, etat(d(2026, 5, 1), true));
        assert_eq!(gels.len(), 2, "{gels:?}");
        assert!(matches!(
            gels[0],
            Gel::VatReturnFrozen {
                vat_return_id: 90,
                ..
            }
        ));
        assert!(matches!(
            gels[1],
            Gel::VatPeriodFiled {
                vat_return_id: 90,
                ..
            }
        ));
        // Un décompte de période déposé sur la même date gèle toujours.
        let t2 = depose(12, d(2026, 1, 1), d(2026, 3, 31));
        let faits = faits_tva(vec![t2, annuelle], Vec::new(), vec![rouverte]);
        let gels = gels_from_facts(&faits, etat(d(2026, 2, 1), true));
        assert_eq!(gels.len(), 1, "{gels:?}");
        assert!(matches!(
            gels[0],
            Gel::VatPeriodFiled {
                vat_return_id: 12,
                ..
            }
        ));
    }

    /// AC-3, Q-2-5 (défense, inatteignable par les routes depuis C-0-16) —
    /// une période rouverte **avant** le dépôt de la concordance, ou au même
    /// instant, et restée rouverte : la concordance gèle.
    #[test]
    fn the_annual_return_freezes_a_period_reopened_before_or_at_its_filing() {
        let annuelle = concordance();
        for reopened_at in [instant(2027, 2, 15, 9, 59, 59, 999), annuelle.filed_at] {
            let faits = faits_tva(
                vec![annuelle.clone()],
                vec![annuelle.clone()],
                vec![ReopenedVatPeriod {
                    period_start: d(2026, 1, 1),
                    period_end: d(2026, 3, 31),
                    reopened_at,
                }],
            );
            let gels = gels_from_facts(&faits, etat(d(2026, 2, 1), true));
            assert_eq!(gels.len(), 2, "{reopened_at} {gels:?}");
        }
    }

    /// AC-3, C-2-18 — une période regelée par la concordance (sa version au
    /// statut `filed`, plus aucune période rouverte) : gelée par sa propre
    /// version **et** par la concordance ; à rang égal, les décomptes de
    /// période d'abord (`period_start`, puis `id`), la concordance en dernier,
    /// si bien que la cause rendue est celle du décompte de période.
    #[test]
    fn same_rank_order_puts_period_returns_first_and_the_annual_return_last() {
        let annuelle = concordance();
        let t1b = depose(15, d(2026, 1, 1), d(2026, 3, 31));
        let t1a = depose(14, d(2026, 1, 1), d(2026, 3, 31));
        let faits = faits_tva(
            vec![annuelle.clone(), t1b.clone(), t1a.clone()],
            vec![annuelle, t1b, t1a],
            Vec::new(),
        );
        let gels = gels_from_facts(&faits, etat(d(2026, 2, 1), true));
        let ids: Vec<(u8, i64)> = gels
            .iter()
            .map(|g| match g {
                Gel::VatReturnFrozen { vat_return_id, .. }
                | Gel::VatPeriodFiled { vat_return_id, .. } => (g.rank(), *vat_return_id),
                _ => unreachable!("seuls des gels de TVA"),
            })
            .collect();
        assert_eq!(
            ids,
            vec![(2, 14), (2, 15), (2, 90), (3, 14), (3, 15), (3, 90)]
        );
        let p = edit_permission(&gels);
        assert!(
            matches!(
                p.amounts.cause(),
                Some(Gel::VatReturnFrozen {
                    vat_return_id: 14,
                    ..
                })
            ),
            "{p:?}"
        );
        // Deux périodes : par `period_start`, avant l'identifiant.
        let mut a = depose(30, d(2026, 4, 1), d(2026, 6, 30));
        let b = depose(31, d(2026, 1, 1), d(2026, 12, 31));
        a.period_start = d(2026, 2, 1);
        let faits = faits_tva(vec![a, b], Vec::new(), Vec::new());
        let gels = gels_from_facts(&faits, etat(d(2026, 6, 1), true));
        assert!(matches!(
            gels[0],
            Gel::VatPeriodFiled {
                vat_return_id: 31,
                ..
            }
        ));
        assert!(matches!(
            gels[1],
            Gel::VatPeriodFiled {
                vat_return_id: 30,
                ..
            }
        ));
    }

    #[test]
    fn the_vat_freezes_have_no_account() {
        assert_eq!(decompte().frozen_by(), None);
        assert_eq!(periode(true).frozen_by(), None);
    }

    #[test]
    fn level_names_are_those_of_the_api() {
        assert_eq!(FreezeLevel::Full.as_str(), "full");
        assert_eq!(FreezeLevel::Amounts.as_str(), "amounts");
    }
}
