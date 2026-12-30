//! Les décomptes de TVA déposés — Story 84-3a (Epic 84, TVA-4 de la
//! conception, § 6.1) : le brouillon figé, son XML, le brouillon périmé.
//!
//! **Lectures** (règles R1 à R7) : la liste d'une année et le statut de dépôt
//! de chaque période ([`depots_de_l_annee`]), le détail
//! ([`detail_du_depot`]), les lignes de l'instantané ([`lignes_du_depot`]) et
//! le XML de l'instantané ([`xml_du_depot`], tracé `report.exported`) ;
//! depuis la Story 84-6a, les pièces du dépôt ([`pieces_du_depot`],
//! [`piece_a_servir`], [`piece_de_l_enregistrement`]). Toutes exigent
//! [`EXIGENCE_LIRE_DEPOT`] avant toute lecture.
//!
//! **Construction d'un brouillon et recalcul du dépôt** : des fonctions qui
//! reçoivent la **transaction d'écriture du handler** (`*_in_tx`) et n'y font
//! que des lectures, puis — pour [`enregistrer_brouillon_in_tx`] — l'insertion
//! par le dépôt `kesh-db` de 84-1. *Dérogation écrite à R4* : ces fonctions
//! n'ouvrent aucune connexion et n'écrivent ni trace ni commit ; l'audit et le
//! commit restent au handler (`routes/vat_returns.rs`, C-3a-12, C-3a-19). Elles
//! exigent [`EXIGENCE_DEPOSER`].
//!
//! **Un seul chemin du XML d'un dépôt** : [`xml_de_l_instantane`], appelé par
//! le téléchargement, par l'essai de la création et par le dépôt ; il lit
//! l'instantané par `formulaire_de_l_instantane` (84-1) et produit le fichier
//! par `vat_xml::produire_xml` (83-5b) — jamais depuis le grand livre courant.
//!
//! **Fonctions pures** : [`avec_arrondi`], [`montant_calcule`],
//! [`type_de_depot`], [`reference_metier`], [`statut_de_la_periode`],
//! [`ecarts`]. Aucun nom de code du jeu suisse ; les chiffres se nomment par
//! les constantes de `vat_form`.

use std::collections::BTreeMap;

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::vat_annual::{BaseDeLaConcordance, delta_declare_de_la_periode};
use kesh_core::accounting::vat_form::{
    FormulaireTva, MotifFormulaireIndisponible, OmissionDuChiffreDAffaires, arrondir_solde,
    est_provisoire,
};
use kesh_core::accounting::vat_returns::{
    AvertissementInstantane, DeltaDecompte, DemandeCreation, EnteteFige, InstantaneDecompte,
    LigneInstantanee, RefusDecompte, VatReturnKind, VatReturnStatus, VersionExistante,
    VersionRemplacee, controler_creation, delta_entre_instantanes, formulaire_de_l_instantane,
    instantane_du_formulaire,
};
use kesh_core::horloge::Horloge;
use kesh_db::entities::Role;
use kesh_db::entities::vat_return::{VatReturnDocumentRecord, VatReturnRecord};
use kesh_db::errors::{DbError, map_db_error};
use kesh_db::repositories::{
    bank_accounts, users, vat_instalments, vat_return_documents, vat_returns, vat_settings,
};
use kesh_vat::{SubmissionType, Timestamp};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::{MySql, Transaction};

use crate::errors::AppError;
use crate::services::acces::{ContexteAcces, Exigence};
use crate::services::formulaire_tva::{
    PeriodeDeLaListe, formulaire_tva_et_entree_sur, numero_tva_a_la_date, periodes_de_l_annee_tva,
};
use crate::services::paiement_tva;
use crate::services::poignees::{Lecture, Trace};
use crate::services::rapports::{
    DetailsExportXmlDepot, identite_societe, tracer_export_xml_depot_tva,
};
use crate::services::vat_xml::{
    self, Arrondi, Entete, Traduire, VERSION_DU_PRODUIT, XmlProduit, XmlTva, date_de_la_crate,
    produire_xml, reference_du_depot, texte_du_280, traduire_par_l_installation,
};

// ---------------------------------------------------------------------------
// Exigences (règle R3)
// ---------------------------------------------------------------------------

/// Lire les décomptes, leurs lignes et leur XML : tous rôles (comme le
/// formulaire) ; jamais servi au MCP.
pub const EXIGENCE_LIRE_DEPOT: Exigence = Exigence {
    role_api: Role::Consultation,
    portee_mcp: None,
};

/// Créer un brouillon, le déposer, le supprimer : Comptable et Administrateur
/// (RBAC de `comptable_routes`) ; jamais servi au MCP.
pub const EXIGENCE_DEPOSER: Exigence = Exigence {
    role_api: Role::Comptable,
    portee_mcp: None,
};

/// Nombre maximal d'identifiants de ligne rendus par nature d'écart (AC-10).
pub const IDENTIFIANTS_MAX: usize = 20;

// ---------------------------------------------------------------------------
// Fonctions pures
// ---------------------------------------------------------------------------

/// Le formulaire à l'arrondi `cinq_centimes` (C-3a-9) : `round_payable_to_5ct`
/// remplacé et `totals.payable_rounded` recalculé par `arrondir_solde` (la
/// seule écriture de la règle). Les chiffres 500 et 510 de `figures` sont le
/// solde **exact** et ne changent pas. Hors de portée, le solde exact est gardé
/// (l'avertissement `BoxUnresolved` posé par le calcul refuse déjà le XML).
pub fn avec_arrondi(mut form: FormulaireTva, cinq_centimes: bool) -> FormulaireTva {
    form.round_payable_to_5ct = cinq_centimes;
    form.totals.payable_rounded =
        arrondir_solde(form.totals.payable, cinq_centimes).unwrap_or(form.totals.payable);
    form
}

/// Le montant calculé par Kesh (C-3a-18) : `totals.payableRounded` de
/// l'instantané (500 positif, 510 négatif, à l'arrondi de l'instantané).
pub fn montant_calcule(i: &InstantaneDecompte) -> Decimal {
    i.totals.payable_rounded
}

/// `typeOfSubmission` d'un décompte par son genre (C-3a-10) : `match`
/// exhaustif, sans joker. Le type 3 (concordance annuelle) est servi depuis la
/// Story 84-5 : le XML d'une concordance est celui de son instantané, le delta.
pub fn type_de_depot(kind: VatReturnKind) -> Result<SubmissionType, AppError> {
    match kind {
        VatReturnKind::Initial => Ok(SubmissionType::FirstFiling),
        VatReturnKind::Correction => Ok(SubmissionType::Corrective),
        VatReturnKind::Annual => Ok(SubmissionType::AnnualReconciliation),
    }
}

/// `businessReferenceId` du XML d'un dépôt (C-3a-10) : le patron de 83-5b,
/// `kesh-<du>_<au>-<type>`, suivi de `-<id>` ; sans identifiant (XML d'essai de
/// la création, avant l'insertion), le patron seul. Au plus 48 caractères.
pub fn reference_metier(
    du: NaiveDate,
    au: NaiveDate,
    type_de_depot: SubmissionType,
    id: Option<i64>,
) -> String {
    let base = reference_du_depot(du, au, type_de_depot);
    match id {
        Some(id) => format!("{base}-{id}"),
        None => base,
    }
}

/// Une version d'une période, ce que la règle du statut en lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VatReturnResume {
    pub id: i64,
    pub status: VatReturnStatus,
    pub revision: i32,
    pub filed_at: Option<NaiveDateTime>,
}

/// Le statut de dépôt d'une période (`GET /?year=`, AC-7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatutDepot {
    /// `none`, `draft`, `filed` ou `reopened`.
    pub status: &'static str,
    pub current_return_id: Option<i64>,
    pub revision: Option<i32>,
    pub filed_at: Option<NaiveDateTime>,
    pub draft_id: Option<i64>,
}

/// La règle du statut d'une période (AC-7), pure : `filed`/`reopened` d'après
/// la version la plus haute non `superseded` ; `draft` si seul un brouillon
/// existe ; `none` sinon. `draftId` dès qu'un brouillon existe (un rectificatif
/// en préparation d'une période rouverte donne `reopened` et `draftId`).
pub fn statut_de_la_periode(versions: &[VatReturnResume]) -> StatutDepot {
    let courante = versions
        .iter()
        .filter(|v| matches!(v.status, VatReturnStatus::Filed | VatReturnStatus::Reopened))
        .max_by_key(|v| (v.revision, v.id));
    let brouillon = versions
        .iter()
        .find(|v| v.status == VatReturnStatus::Draft)
        .map(|v| v.id);
    match courante {
        Some(v) => StatutDepot {
            status: v.status.as_str(),
            current_return_id: Some(v.id),
            revision: Some(v.revision),
            filed_at: v.filed_at,
            draft_id: brouillon,
        },
        None => StatutDepot {
            status: if brouillon.is_some() { "draft" } else { "none" },
            current_return_id: None,
            revision: None,
            filed_at: None,
            draft_id: brouillon,
        },
    }
}

// ---------------------------------------------------------------------------
// Le brouillon périmé (AC-10)
// ---------------------------------------------------------------------------

/// L'en-tête du XML tel qu'il serait aujourd'hui (AC-10, C-3a-22) : l'UID de
/// l'inscription qui couvre la fin assujettie du formulaire recalculé (`None`
/// si aucune), le nom de la société.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnteteActuel {
    pub uid: Option<String>,
    pub organisation_name: String,
}

/// Un chiffre qui diffère.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EcartDuChiffre {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub snapshot: Decimal,
    pub ledger: Decimal,
}

/// Une ligne par taux qui diffère (`list` : `suppliesPerRate`, `acquisitions`
/// ou, Story 86-5a2 (AC-7), `suppliesPerActivity`). Les champs d'activité sont
/// omis hors de la liste des activités, `category` dans celle-ci ; `rate` et
/// les impôts sont `null` quand le taux net d'une activité manque (C-5a-26),
/// toujours présents pour les deux listes par taux : leur JSON ne change pas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EcartParTaux {
    pub list: &'static str,
    #[serde(rename = "box")]
    pub chiffre: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    pub rate: Option<Decimal>,
    pub snapshot_base: Decimal,
    pub ledger_base: Decimal,
    pub snapshot_tax: Option<Decimal>,
    pub ledger_tax: Option<Decimal>,
}

impl EcartParTaux {
    /// L'écart en snake_case pour l'audit (AC-15 de 84-3a) : montants en
    /// chaînes, `rate` et impôts `null` quand ils manquent, champs d'activité et
    /// `category` omis quand `None` (l'audit d'un écart par taux ne change pas).
    fn pour_audit(&self) -> serde_json::Value {
        let texte = |d: Option<Decimal>| serde_json::json!(d.map(|x| x.to_string()));
        let mut v = serde_json::Map::new();
        let mut poser = |k: &str, x: serde_json::Value| {
            v.insert(k.to_string(), x);
        };
        poser("list", serde_json::json!(self.list));
        poser("box", serde_json::json!(self.chiffre));
        if let Some(id) = self.activity_id {
            poser("activity_id", serde_json::json!(id));
        }
        if let Some(n) = &self.activity_number {
            poser("activity_number", serde_json::json!(n));
        }
        if let Some(l) = &self.label {
            poser("label", serde_json::json!(l));
        }
        if let Some(c) = &self.category {
            poser("category", serde_json::json!(c));
        }
        poser("rate", texte(self.rate));
        poser(
            "snapshot_base",
            serde_json::json!(self.snapshot_base.to_string()),
        );
        poser(
            "ledger_base",
            serde_json::json!(self.ledger_base.to_string()),
        );
        poser("snapshot_tax", texte(self.snapshot_tax));
        poser("ledger_tax", texte(self.ledger_tax));
        serde_json::Value::Object(v)
    }
}

/// Les identifiants des lignes d'écriture qui diffèrent, au plus
/// [`IDENTIFIANTS_MAX`] par nature (C-3a-24).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct IdentifiantsDesLignes {
    pub added: Vec<i64>,
    pub removed: Vec<i64>,
    pub changed: Vec<i64>,
}

/// L'en-tête : vrai pour chaque champ qui a changé.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EcartsDeLEnTete {
    pub uid: bool,
    pub organisation_name: bool,
}

/// Les écarts entre le brouillon et le grand livre (`details` de `409
/// VAT_RETURN_STALE`, AC-10 ; `acknowledgeable` est ajouté par la réponse, par
/// [`Ecarts::acknowledgeable`] : faux quand le réglage de l'année a changé,
/// C-0-20 amendant C-0-15).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ecarts {
    pub figures: Vec<EcartDuChiffre>,
    pub rates: Vec<EcartParTaux>,
    pub lines_added: usize,
    pub lines_removed: usize,
    pub lines_changed: usize,
    pub line_ids: IdentifiantsDesLignes,
    pub header: EcartsDeLEnTete,
    pub settings_changed: bool,
    /// La raison d'un écart sans recalcul (`{ code, reason? }`) : le refus du
    /// recalcul (`VAT_FORM_UNAVAILABLE`, `VAT_PERIOD_NOT_FOUND`), informatif et
    /// accusable ; ou `settings_changed`, le réglage de l'année changé ou disparu,
    /// qui rend le brouillon **non accusable** (C-0-20, [`Ecarts::acknowledgeable`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<serde_json::Value>,
    /// Story 84-5 (AC-12.4) — concordance annuelle seulement : l'ensemble
    /// `(période, version, révision)` des bases comptées a changé depuis le
    /// brouillon (un rectificatif déposé entre-temps). Absent hors concordance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basis_changed: Option<bool>,
    /// Story 84-5 (AC-12.4) — concordance annuelle seulement : ce qui empêche
    /// désormais de la préparer (`period_not_filed`, `period_draft_pending`),
    /// `[{ code, params }]`. Absent hors concordance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocking: Option<Vec<serde_json::Value>>,
}

impl Ecarts {
    /// `true` si le brouillon décrit encore la période (aucun écart).
    pub fn est_vide(&self) -> bool {
        self.figures.is_empty()
            && self.rates.is_empty()
            && self.lines_added == 0
            && self.lines_removed == 0
            && self.lines_changed == 0
            && !self.header.uid
            && !self.header.organisation_name
            && !self.settings_changed
            && self.reason.is_none()
            && self.basis_changed != Some(true)
            && self.blocking.as_ref().is_none_or(Vec::is_empty)
    }

    /// Les écarts sans recalcul (réglage changé ou disparu, recalcul refusé) :
    /// seul le nom de la société se compare (C-3a-22).
    pub fn sans_recalcul(
        instantane: &InstantaneDecompte,
        organisation_name: &str,
        settings_changed: bool,
        reason: Option<serde_json::Value>,
    ) -> Self {
        Self {
            header: EcartsDeLEnTete {
                uid: false,
                organisation_name: instantane.header.organisation_name != organisation_name,
            },
            settings_changed,
            reason,
            ..Self::default()
        }
    }

    /// Le brouillon périmé peut-il se déposer avec l'accusé ? Oui quand seul le
    /// grand livre (ou l'en-tête) a changé ; **non** quand le réglage de l'année a
    /// changé ou disparu depuis le brouillon (C-0-20, amende C-0-15) : le dépôt
    /// rendrait l'année « déposée » sur un réglage qu'on ne pourrait plus rétablir.
    pub fn acknowledgeable(&self) -> bool {
        !self.settings_changed
    }

    /// Les écarts tels que l'audit les écrit (`stale` de `vat_return.filed`) :
    /// **snake_case**, comme tout `details` d'audit (AC-15).
    pub fn pour_audit(&self) -> serde_json::Value {
        let mut v = self.pour_audit_commun();
        // Story 84-5 : les deux causes propres à la concordance, si présentes.
        if let Some(b) = self.basis_changed {
            v["basis_changed"] = serde_json::json!(b);
        }
        if let Some(b) = &self.blocking {
            v["blocking"] = serde_json::json!(b);
        }
        v
    }

    fn pour_audit_commun(&self) -> serde_json::Value {
        serde_json::json!({
            "figures": self.figures.iter().map(|f| serde_json::json!({
                "box": f.chiffre,
                "snapshot": f.snapshot.to_string(),
                "ledger": f.ledger.to_string(),
            })).collect::<Vec<_>>(),
            "rates": self.rates.iter().map(EcartParTaux::pour_audit).collect::<Vec<_>>(),
            "lines_added": self.lines_added,
            "lines_removed": self.lines_removed,
            "lines_changed": self.lines_changed,
            "line_ids": {
                "added": self.line_ids.added,
                "removed": self.line_ids.removed,
                "changed": self.line_ids.changed,
            },
            "header": {
                "uid": self.header.uid,
                "organisation_name": self.header.organisation_name,
            },
            "settings_changed": self.settings_changed,
            "reason": self.reason,
        })
    }
}

/// Une ligne d'écriture comptée : `(écriture, identifiant de ligne)`.
type CleDeLigne = (i64, i64);

/// Les lignes d'instantané par ligne d'écriture, **sans** leur identifiant de
/// ligne (informatif, 84-1), triées.
fn par_ligne(lignes: &[LigneInstantanee]) -> BTreeMap<CleDeLigne, Vec<LigneInstantanee>> {
    let mut par_id: BTreeMap<CleDeLigne, Vec<LigneInstantanee>> = BTreeMap::new();
    for l in lignes {
        let mut sans_id = l.clone();
        sans_id.journal_entry_line_id = 0;
        par_id
            .entry((l.journal_entry_id, l.journal_entry_line_id))
            .or_default()
            .push(sans_id);
    }
    for v in par_id.values_mut() {
        v.sort_by(|a, b| {
            (a.form_box, a.rate, a.amount, a.base_amount).cmp(&(
                b.form_box,
                b.rate,
                b.amount,
                b.base_amount,
            ))
        });
    }
    par_id
}

/// L'appariement des lignes du brouillon et du grand livre (C-3a-24, revue P1
/// L1) : d'abord par identifiant de ligne resté le même ; puis, dans chaque
/// écriture, les lignes restantes par **rang** (un `PUT` réécrit les lignes sous
/// des identifiants neufs, dans le même ordre). ⚠️ Approximatif quand un `PUT`
/// réécrit une écriture **en retirant** une de ses lignes : sans identité stable,
/// la ligne retirée n'est pas identifiable et l'écart se lit « modifiée » et
/// « retirée » sur les identifiants de rang ; les comptes signalent toujours
/// l'écart (revue P2, L-4). Rend les identifiants ajoutés
/// (grand livre), retirés (brouillon) et modifiés (grand livre).
fn apparier(
    figees: &BTreeMap<CleDeLigne, Vec<LigneInstantanee>>,
    courantes: &BTreeMap<CleDeLigne, Vec<LigneInstantanee>>,
) -> (Vec<i64>, Vec<i64>, Vec<i64>) {
    let (mut added, mut removed, mut changed) = (Vec::new(), Vec::new(), Vec::new());
    // Les lignes restées sous le même identifiant.
    for (cle, v) in courantes {
        if let Some(w) = figees.get(cle)
            && w != v
        {
            changed.push(cle.1);
        }
    }
    // Les autres, écriture par écriture, par rang.
    let mut restes: BTreeMap<i64, (Vec<CleDeLigne>, Vec<CleDeLigne>)> = BTreeMap::new();
    for cle in figees.keys().filter(|c| !courantes.contains_key(c)) {
        restes.entry(cle.0).or_default().0.push(*cle);
    }
    for cle in courantes.keys().filter(|c| !figees.contains_key(c)) {
        restes.entry(cle.0).or_default().1.push(*cle);
    }
    for (anciennes, neuves) in restes.values() {
        for k in 0..anciennes.len().max(neuves.len()) {
            match (anciennes.get(k), neuves.get(k)) {
                (Some(a), Some(n)) => {
                    if figees[a] != courantes[n] {
                        changed.push(n.1);
                    }
                }
                (Some(a), None) => removed.push(a.1),
                (None, Some(n)) => added.push(n.1),
                (None, None) => {}
            }
        }
    }
    for v in [&mut added, &mut removed, &mut changed] {
        v.sort_unstable();
    }
    (added, removed, changed)
}

/// La comparaison du brouillon et du grand livre recalculé (AC-10), **pure** :
/// `recalcule` et `lignes_recalculees` sont le formulaire recalculé converti
/// par `instantane_du_formulaire` (84-1) ; le delta par chiffre est celui de
/// `delta_entre_instantanes` (seule fonction de delta de l'epic), ses éléments
/// nuls écartés. Les lignes s'apparient par [`apparier`], toutes leurs
/// valeurs comprises sauf l'identifiant de ligne ; au plus [`IDENTIFIANTS_MAX`]
/// identifiants par nature, les comptes exacts.
pub fn ecarts(
    instantane: &InstantaneDecompte,
    lignes_figees: &[LigneInstantanee],
    recalcule: &InstantaneDecompte,
    lignes_recalculees: &[LigneInstantanee],
    actuel: &EnteteActuel,
) -> Ecarts {
    let delta = delta_entre_instantanes(instantane, recalcule);
    let figures = delta
        .figures
        .iter()
        .filter(|c| !c.delta.is_zero())
        .map(|c| EcartDuChiffre {
            chiffre: c.chiffre,
            snapshot: c.previous,
            ledger: c.current,
        })
        .collect();
    let mut rates = Vec::new();
    for (list, v) in [
        ("suppliesPerRate", &delta.supplies_per_rate),
        ("acquisitions", &delta.acquisitions),
    ] {
        rates.extend(
            v.iter()
                .filter(|p| !p.delta_base.is_zero() || !p.delta_tax.is_zero())
                .map(|p| EcartParTaux {
                    list,
                    chiffre: p.chiffre,
                    activity_id: None,
                    activity_number: None,
                    label: None,
                    category: Some(p.category.clone()),
                    rate: Some(p.rate),
                    snapshot_base: p.previous_base,
                    ledger_base: p.current_base,
                    snapshot_tax: Some(p.previous_tax),
                    ledger_tax: Some(p.current_tax),
                }),
        );
    }
    // Story 86-5a2 (AC-7) : les écarts par activité d'un décompte TDFN.
    rates.extend(
        delta
            .supplies_per_activity
            .iter()
            .filter(|a| !a.est_nulle())
            .map(|a| EcartParTaux {
                list: "suppliesPerActivity",
                chiffre: a.chiffre,
                activity_id: Some(a.activity_id),
                activity_number: Some(a.activity_number.clone()),
                label: Some(a.label.clone()),
                category: None,
                rate: a.rate,
                snapshot_base: a.previous_base,
                ledger_base: a.current_base,
                snapshot_tax: a.previous_tax,
                ledger_tax: a.current_tax,
            }),
    );
    let (mut added, mut removed, mut changed) =
        apparier(&par_ligne(lignes_figees), &par_ligne(lignes_recalculees));
    let (lines_added, lines_removed, lines_changed) = (added.len(), removed.len(), changed.len());
    for v in [&mut added, &mut removed, &mut changed] {
        v.truncate(IDENTIFIANTS_MAX);
    }
    Ecarts {
        figures,
        rates,
        lines_added,
        lines_removed,
        lines_changed,
        line_ids: IdentifiantsDesLignes {
            added,
            removed,
            changed,
        },
        header: EcartsDeLEnTete {
            uid: actuel.uid.as_deref() != Some(instantane.header.uid.as_str()),
            organisation_name: actuel.organisation_name != instantane.header.organisation_name,
        },
        settings_changed: false,
        reason: None,
        basis_changed: None,
        blocking: None,
    }
}

// ---------------------------------------------------------------------------
// Le XML de l'instantané (AC-8)
// ---------------------------------------------------------------------------

/// Le XML d'un instantané, **pur** : le formulaire reconstruit par
/// `formulaire_de_l_instantane` (84-1), l'en-tête depuis l'en-tête figé
/// (C-3a-20), le type par le genre (C-3a-10), la référence métier avec
/// l'identifiant s'il existe, l'arrondi de l'instantané ; puis la production
/// de 83-5b (`produire_xml`). Seul chemin du XML d'un dépôt (téléchargement,
/// essai de la création, dépôt).
pub fn xml_de_l_instantane(
    id: Option<i64>,
    kind: VatReturnKind,
    instantane: &InstantaneDecompte,
    traduire: Traduire<'_>,
) -> Result<XmlProduit, AppError> {
    let type_de_depot = type_de_depot(kind)?;
    let form = formulaire_de_l_instantane(instantane);
    let (Some(du), Some(au)) = (form.period.from, form.period.till) else {
        return Err(AppError::Internal(
            "instantané sans bornes assujetties".to_string(),
        ));
    };
    let h = &instantane.header;
    let entete = Entete {
        uid: h.uid.clone(),
        organisation_name: h.organisation_name.clone(),
        generation_time: Timestamp::from_unix_seconds(h.generation_time)
            .map_err(|e| AppError::Internal(format!("horodatage figé : {}", e.0)))?,
        du: date_de_la_crate(du)?,
        au: date_de_la_crate(au)?,
        type_de_depot,
        business_reference_id: reference_metier(du, au, type_de_depot, id),
        texte_280: h.text280.clone().unwrap_or_default(),
        product_version: h.product_version.clone(),
    };
    produire_xml(
        &form,
        &entete,
        Arrondi::de_l_annee(instantane.round_payable_to_5ct),
        traduire,
    )
}

// ---------------------------------------------------------------------------
// Lectures (AC-5 à AC-8)
// ---------------------------------------------------------------------------

/// Une période de l'année et son statut de dépôt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodeEtDepot {
    #[serde(flatten)]
    pub periode: PeriodeDeLaListe,
    pub filing: StatutDepot,
}

/// Un décompte, forme courte (liste).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeDuDepot {
    pub id: i64,
    pub period: i16,
    pub kind: String,
    pub revision: i32,
    pub status: String,
    pub computed_amount_due: Decimal,
    pub amount_due: Option<Decimal>,
    pub filed_at: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
    pub version: i32,
    // Story 84-4a (AC-16) : l'historique d'une période — champs ajoutés.
    pub filed_by: Option<i64>,
    pub filed_by_label: Option<String>,
    pub supersedes_id: Option<i64>,
    /// La version **déposée** dont `supersedes_id` vaut celle-ci (dérivé ; un
    /// brouillon rectificatif n'y figure pas), `None` sinon.
    pub superseded_by_id: Option<i64>,
    pub reopened_at: Option<NaiveDateTime>,
    pub reopened_by: Option<i64>,
    pub reopened_by_label: Option<String>,
    pub reopen_reason: Option<String>,
}

/// `GET /api/v1/vat-returns?year=` (AC-7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DepotsDeLAnnee {
    pub year: i32,
    /// La périodicité du réglage de l'année ; `None` pour une année non réglée.
    pub periodicity: Option<&'static str>,
    pub periods: Vec<PeriodeEtDepot>,
    pub returns: Vec<ResumeDuDepot>,
}

fn instantane_de(v: &VatReturnRecord) -> Result<InstantaneDecompte, AppError> {
    v.instantane().map_err(AppError::Database)
}

/// La forme courte d'une version ; `versions` sont celles de l'année (pour
/// `supersededById`), les libellés d'auteur lus une fois par utilisateur ;
/// `acomptes_payes` : le total des acomptes payés de l'année, lu une fois par
/// requête (Story 87-5a, `computedAmountDue` de la version initiale retenue).
async fn resume(
    lecture: &Lecture,
    company_id: i64,
    v: &VatReturnRecord,
    versions: &[VatReturnRecord],
    acomptes_payes: Decimal,
    libelles: &mut BTreeMap<i64, Option<String>>,
) -> Result<ResumeDuDepot, AppError> {
    let filed_by_label = libelle_en_cache(lecture, company_id, v.filed_by, libelles).await?;
    let reopened_by_label = libelle_en_cache(lecture, company_id, v.reopened_by, libelles).await?;
    let remplacee = v
        .supersedes_id
        .and_then(|sid| versions.iter().find(|w| w.id == sid));
    Ok(ResumeDuDepot {
        id: v.id,
        period: v.period,
        kind: v.kind.clone(),
        revision: v.revision,
        status: v.status.clone(),
        computed_amount_due: paiement_tva::montant_calcule_servi(v, remplacee, acomptes_payes)?,
        amount_due: v.amount_due,
        filed_at: v.filed_at,
        created_at: v.created_at,
        version: v.version,
        filed_by: v.filed_by,
        filed_by_label,
        supersedes_id: v.supersedes_id,
        // Un brouillon rectificatif ne remplace encore rien (revue P1, L1) : seule
        // une version déposée (`filed`, puis éventuellement `reopened` ou
        // `superseded`) compte.
        superseded_by_id: versions
            .iter()
            .find(|w| w.supersedes_id == Some(v.id) && w.filed_at.is_some())
            .map(|w| w.id),
        reopened_at: v.reopened_at,
        reopened_by: v.reopened_by,
        reopened_by_label,
        reopen_reason: v.reopen_reason.clone(),
    })
}

/// Les décomptes d'une année et le statut de chaque période (AC-7). Une année
/// non réglée rend `periods: []` et `periodicity: null` (pas de `409` : un
/// dépôt passé reste lisible si le réglage disparaissait). Lecture sans trace.
/// `period` (84-4a AC-16, `0..=12`) ne garde que les versions de cette période
/// et que cette période (aucune pour `0`, la concordance).
pub async fn depots_de_l_annee(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
    period: Option<u32>,
) -> Result<DepotsDeLAnnee, AppError> {
    acces.exiger(EXIGENCE_LIRE_DEPOT)?;
    let periodes = match periodes_de_l_annee_tva(acces, lecture, year).await {
        Ok(p) => Some(p),
        Err(AppError::VatFormUnavailable {
            reason: MotifFormulaireIndisponible::YearNotSet,
            ..
        }) => None,
        Err(e) => return Err(e),
    };
    let versions = vat_returns::list_by_year(lecture.pool(), acces.company_id(), year).await?;
    let de_la_periode =
        |v: &VatReturnRecord| period.is_none_or(|p| u32::try_from(v.period).ok() == Some(p));
    // Story 87-5a (AC-10) : le total des acomptes payés, lu une fois par
    // requête, sans verrou.
    let acomptes_payes =
        vat_instalments::paid_total_by_year(lecture.pool(), acces.company_id(), year).await?;
    let mut returns = Vec::with_capacity(versions.len());
    let mut libelles = BTreeMap::new();
    for v in versions.iter().filter(|v| de_la_periode(v)) {
        returns.push(
            resume(
                lecture,
                acces.company_id(),
                v,
                &versions,
                acomptes_payes,
                &mut libelles,
            )
            .await?,
        );
    }
    let mut periods = Vec::new();
    let mut periodicity = None;
    if let Some(p) = periodes {
        periodicity = Some(p.periodicity);
        for periode in p
            .periods
            .into_iter()
            .filter(|x| period.is_none_or(|n| n == x.number))
        {
            let mut de_la_periode = Vec::new();
            // Une version d'une autre périodicité (réglage changé depuis le
            // brouillon) ne se range sous aucune période (revue P1, L7) ; elle
            // reste dans `returns`.
            for v in versions.iter().filter(|v| {
                u32::try_from(v.period).ok() == Some(periode.number)
                    && v.periodicity == p.periodicity
            }) {
                de_la_periode.push(VatReturnResume {
                    id: v.id,
                    status: v.status()?,
                    revision: v.revision,
                    filed_at: v.filed_at,
                });
            }
            periods.push(PeriodeEtDepot {
                filing: statut_de_la_periode(&de_la_periode),
                periode,
            });
        }
    }
    Ok(DepotsDeLAnnee {
        year,
        periodicity,
        periods,
        returns,
    })
}

/// Le détail d'un décompte (AC-5) : les champs de la ligne, et les chiffres,
/// lignes par taux, acquisitions et totaux de l'instantané **à la forme de
/// `…/form`** (sérialisés depuis `formulaire_de_l_instantane`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailDuDepot {
    pub id: i64,
    pub year: i16,
    pub period: i16,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub kind: String,
    pub revision: i32,
    pub status: String,
    pub method: String,
    pub periodicity: String,
    pub consideration: String,
    #[serde(rename = "roundPayableTo5ct")]
    pub round_payable_to_5ct: bool,
    pub figures: serde_json::Value,
    pub supplies_per_rate: serde_json::Value,
    /// Story 86-5a2 (AC-6, C-5a2-2) : les lignes par activité, présentes (même
    /// `[]`) quand la méthode du décompte est simple, omises en effective.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplies_per_activity: Option<serde_json::Value>,
    pub acquisitions: serde_json::Value,
    /// Story 86-9 — les lignes que Kesh ne compte pas et qui se confirment au dépôt
    /// (confirmées, sur un décompte déposé) ; omises quand il n'y en a pas.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lines_not_counted: Vec<AvertissementInstantane>,
    /// Story 86-9 (revue Pt2p2, M3) — ce que ces lignes font au chiffre d'affaires
    /// déclaré ; omis quand aucune n'est une vente.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lines_not_counted_totals: Option<OmissionDuChiffreDAffaires>,
    pub totals: serde_json::Value,
    pub computed_amount_due: Decimal,
    pub amount_due: Option<Decimal>,
    pub xml_sha256: Option<String>,
    pub rf_reference: Option<String>,
    pub filed_at: Option<NaiveDateTime>,
    pub filed_by: Option<i64>,
    pub filed_by_label: Option<String>,
    pub supersedes_id: Option<i64>,
    pub settlement_entry_id: Option<i64>,
    /// Story tva4b-6 (revue de code P2, M1, Q-0-5) : **cette version** attend
    /// sa comptabilisation, le geste lui étant ouvert (déposée, méthode servie,
    /// sans écriture de décompte : `VatReturnRecord::settlement_pending`) ;
    /// la même règle que `vatReturn.settlementPending` d'une candidate de
    /// paiement. Le panneau de paiement n'avertit que si `true`.
    pub settlement_pending: bool,
    /// Story tva4b-1 (AC-4) : l'écriture de paiement rapprochée, écrite par
    /// tva4b-4 ; `null` sinon.
    pub payment_entry_id: Option<i64>,
    /// Story tva4b-3 (AC-21, AC-23) : l'échéance du paiement — `null` pour un
    /// brouillon, une concordance annuelle ou un montant nul.
    pub payment_due_date: Option<NaiveDate>,
    /// Story tva4b-3 (AC-22, AC-23) : `open`, `paid`, `overdue` ou
    /// `nothing_due` ; `null` pour un brouillon (ou un rectificatif dont la
    /// version remplacée manque, invariant rompu).
    pub payment_status: Option<&'static str>,
    /// Story tva4b-3 (AC-22, AC-23) : le premier jour de retard (`overdue`
    /// seulement) ; Kesh ne calcule aucun intérêt.
    pub interest_from: Option<NaiveDate>,
    pub reopened_at: Option<NaiveDateTime>,
    pub reopened_by: Option<i64>,
    pub reopened_by_label: Option<String>,
    pub reopen_reason: Option<String>,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub created_by: i64,
    pub updated_at: NaiveDateTime,
    /// Story 84-4a (AC-11) : le delta d'un rectificatif contre la version qu'il
    /// remplace ; `null` pour `initial` et `annual`.
    pub delta: Option<DeltaDuDepot>,
    /// Story 84-5 (AC-13) : ce que la concordance a compté (`basis`,
    /// `reopenedPeriods`), lu de son instantané ; absent hors concordance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annual: Option<BaseDeLaConcordance>,
    /// Story 87-5a (AC-10) : les acomptes imputés sur la version initiale
    /// retenue d'une année annuelle ; `null` pour toute autre version,
    /// brouillon compris.
    pub instalments: Option<crate::services::acomptes_tva::AcomptesDuDecompte>,
}

/// Un décompte de la société, ou `404 VAT_RETURN_NOT_FOUND` (autre société
/// comprise, C-3a-15).
async fn trouver(
    acces: &ContexteAcces,
    lecture: &Lecture,
    id: i64,
) -> Result<VatReturnRecord, AppError> {
    vat_returns::find_by_id(lecture.pool(), acces.company_id(), id)
        .await?
        .ok_or(AppError::VatReturnNotFound { vat_return_id: id })
}

/// Le nom d'utilisateur d'un auteur (C-3a-21 a), `None` s'il a disparu.
async fn libelle(
    lecture: &Lecture,
    company_id: i64,
    user_id: Option<i64>,
) -> Result<Option<String>, AppError> {
    let Some(id) = user_id else {
        return Ok(None);
    };
    Ok(users::find_by_id_in_company(lecture.pool(), id, company_id)
        .await?
        .map(|u| u.username))
}

/// [`libelle`], lu une fois par utilisateur (liste, 84-4a AC-16).
async fn libelle_en_cache(
    lecture: &Lecture,
    company_id: i64,
    user_id: Option<i64>,
    cache: &mut BTreeMap<i64, Option<String>>,
) -> Result<Option<String>, AppError> {
    let Some(id) = user_id else {
        return Ok(None);
    };
    if let Some(l) = cache.get(&id) {
        return Ok(l.clone());
    }
    let l = libelle(lecture, company_id, Some(id)).await?;
    cache.insert(id, l.clone());
    Ok(l)
}

/// `GET /api/v1/vat-returns/{id}` (AC-5) : lecture sans trace.
pub async fn detail_du_depot(
    acces: &ContexteAcces,
    lecture: &Lecture,
    id: i64,
) -> Result<DetailDuDepot, AppError> {
    acces.exiger(EXIGENCE_LIRE_DEPOT)?;
    let v = trouver(acces, lecture, id).await?;
    detail_de(acces, lecture, &v).await
}

/// Le détail d'un décompte **déjà lu** dans la transaction d'écriture (création,
/// dépôt) : rendu après le commit sans relire la ligne (revue P1, L8) ; seuls
/// les libellés d'auteur se lisent encore.
pub async fn detail_de_l_enregistrement(
    acces: &ContexteAcces,
    lecture: &Lecture,
    v: &VatReturnRecord,
) -> Result<DetailDuDepot, AppError> {
    acces.exiger(EXIGENCE_LIRE_DEPOT)?;
    detail_de(acces, lecture, v).await
}

/// Le détail d'un décompte déjà lu.
async fn detail_de(
    acces: &ContexteAcces,
    lecture: &Lecture,
    v: &VatReturnRecord,
) -> Result<DetailDuDepot, AppError> {
    let i = instantane_de(v)?;
    let f = serde_json::to_value(formulaire_de_l_instantane(&i))
        .map_err(|e| AppError::Internal(format!("instantané : {e}")))?;
    let filed_by_label = libelle(lecture, acces.company_id(), v.filed_by).await?;
    let reopened_by_label = libelle(lecture, acces.company_id(), v.reopened_by).await?;
    let remplacee = match v.supersedes_id {
        Some(sid) => vat_returns::find_by_id(lecture.pool(), acces.company_id(), sid).await?,
        None => None,
    };
    let delta = delta_du_depot(v, remplacee.as_ref())?;
    // Story tva4b-3 (AC-23) : l'échéance et le statut du paiement, calculés à
    // la lecture au jour de Zurich de l'horloge de l'application (la `Lecture`
    // porte `state.horloge`), jamais stockés ; trois `null` pour un brouillon.
    // Un rectificatif dont la version remplacée manque (un invariant rompu) :
    // trois `null` aussi, comme `delta_du_depot` le tolère — la lecture du
    // détail n'échoue pas là où elle se rendait avant (revue de code P1, L7).
    // Story 87-4 (AC-4, C-4-22) : la composition vit dans
    // `paiement_tva::paiement_de_la_version`, qu'appelle aussi l'échéancier ; un
    // paiement rapproché sans version remplacée y rend `paid` (revue de code P2,
    // L9).
    // Story 87-5a (AC-10) : les totaux des acomptes de l'année, lus une fois,
    // sans verrou ; le total payé s'impute sur la version initiale retenue.
    let totaux =
        vat_instalments::totals_by_year(lecture.pool(), acces.company_id(), i32::from(v.year))
            .await?;
    let (payment_due_date, payment_status, interest_from) =
        match paiement_tva::paiement_de_la_version(
            v,
            remplacee.as_ref(),
            totaux.paid,
            lecture.aujourd_hui(),
        )? {
            Some(p) => (p.echeance, Some(p.statut.as_str()), p.interest_from),
            None => (None, None, None),
        };
    let instalments = crate::services::acomptes_tva::acomptes_du_decompte(v, totaux)?;
    Ok(DetailDuDepot {
        id: v.id,
        year: v.year,
        period: v.period,
        period_start: v.period_start,
        period_end: v.period_end,
        kind: v.kind.clone(),
        revision: v.revision,
        status: v.status.clone(),
        method: v.method.clone(),
        periodicity: v.periodicity.clone(),
        consideration: v.consideration.clone(),
        round_payable_to_5ct: v.rounding_5ct,
        figures: f["figures"].clone(),
        supplies_per_rate: f["suppliesPerRate"].clone(),
        supplies_per_activity: f.get("suppliesPerActivity").cloned(),
        acquisitions: f["acquisitions"].clone(),
        lines_not_counted_totals: Some(OmissionDuChiffreDAffaires::des_ecarts(
            i.lignes_a_confirmer().iter().map(|w| w.turnover_gap),
        ))
        .filter(|o| !o.est_nulle()),
        lines_not_counted: i.lignes_a_confirmer().into_iter().cloned().collect(),
        totals: f["totals"].clone(),
        computed_amount_due: paiement_tva::montant_calcule_servi(
            v,
            remplacee.as_ref(),
            totaux.paid,
        )?,
        amount_due: v.amount_due,
        xml_sha256: v.xml_sha256.clone(),
        rf_reference: v.rf_reference.clone(),
        filed_at: v.filed_at,
        filed_by: v.filed_by,
        filed_by_label,
        supersedes_id: v.supersedes_id,
        settlement_entry_id: v.settlement_entry_id,
        settlement_pending: v.settlement_pending()?,
        payment_entry_id: v.payment_entry_id,
        payment_due_date,
        payment_status,
        interest_from,
        reopened_at: v.reopened_at,
        reopened_by: v.reopened_by,
        reopened_by_label,
        reopen_reason: v.reopen_reason.clone(),
        version: v.version,
        created_at: v.created_at,
        created_by: v.created_by,
        updated_at: v.updated_at,
        delta,
        annual: i.annual.clone(),
        instalments,
    })
}

/// `GET /api/v1/vat-returns/{id}/lines` (AC-6) : les lignes de l'instantané,
/// dans l'ordre de `list_lines` (84-1), toutes ; lecture sans trace.
pub async fn lignes_du_depot(
    acces: &ContexteAcces,
    lecture: &Lecture,
    id: i64,
) -> Result<Vec<LigneInstantanee>, AppError> {
    acces.exiger(EXIGENCE_LIRE_DEPOT)?;
    trouver(acces, lecture, id).await?;
    let lignes = vat_returns::list_lines(lecture.pool(), acces.company_id(), id).await?;
    lignes
        .iter()
        .map(|l| l.ligne().map_err(AppError::Database))
        .collect()
}

/// Le XML d'un décompte et ce que son compte rendu ajoute (AC-8).
#[derive(Debug, Clone)]
pub struct XmlDuDepot {
    /// Le fichier, son nom et le compte rendu de 83-5b.
    pub fichier: XmlTva,
    pub vat_return_id: i64,
    pub status: String,
    /// `sha256(corps) == xml_sha256` ; `None` pour un brouillon (C-3a-17).
    pub matches_filed_sha256: Option<bool>,
}

/// Le compte rendu du téléchargement d'un dépôt : celui de 83-5b, augmenté.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompteRenduDuDepot<'a> {
    #[serde(flatten)]
    pub compte_rendu: &'a vat_xml::CompteRendu,
    pub vat_return_id: i64,
    pub status: &'a str,
    pub matches_filed_sha256: Option<bool>,
}

impl XmlDuDepot {
    /// La valeur de l'en-tête `Kesh-Vat-Xml-Report` (mêmes bornes que 83-5b).
    pub fn valeur_de_l_en_tete(&self) -> String {
        vat_xml::valeur_de_l_en_tete_de(&self.fichier.compte_rendu, |cr| {
            serde_json::to_value(CompteRenduDuDepot {
                compte_rendu: cr,
                vat_return_id: self.vat_return_id,
                status: &self.status,
                matches_filed_sha256: self.matches_filed_sha256,
            })
            .expect("compte rendu sérialisable")
        })
    }
}

/// `GET /api/v1/vat-returns/{id}/xml` (AC-8) : le XML **de l'instantané**,
/// jamais du grand livre courant ; trace `report.exported` après un rendu
/// réussi (C-3a-13).
pub async fn xml_du_depot(
    acces: &ContexteAcces,
    lecture: &Lecture,
    trace: &Trace,
    id: i64,
) -> Result<XmlDuDepot, AppError> {
    xml_du_depot_avec(acces, lecture, trace, id, &traduire_par_l_installation).await
}

/// [`xml_du_depot`], la traduction des messages donnée.
pub async fn xml_du_depot_avec(
    acces: &ContexteAcces,
    lecture: &Lecture,
    trace: &Trace,
    id: i64,
    traduire: Traduire<'_>,
) -> Result<XmlDuDepot, AppError> {
    acces.exiger(EXIGENCE_LIRE_DEPOT)?;
    let v = trouver(acces, lecture, id).await?;
    let i = instantane_de(&v)?;
    let kind = v.kind()?;
    let produit = xml_de_l_instantane(Some(v.id), kind, &i, traduire)?;
    let (company_name, accounting_language) = identite_societe(acces, lecture).await?;
    let sha = crate::exports::metadata::sha256_hex(produit.xml.as_bytes());
    let matches_filed_sha256 = v.xml_sha256.as_deref().map(|s| s == sha);
    let status = v.status()?;
    let (Some(du), Some(au)) = (i.period.from, i.period.till) else {
        return Err(AppError::Internal(
            "instantané sans bornes assujetties".to_string(),
        ));
    };
    tracer_export_xml_depot_tva(
        trace,
        acces,
        DetailsExportXmlDepot {
            vat_return_id: v.id,
            year: i.period.year,
            period: i.period.number,
            kind: kind.as_str(),
            revision: v.revision,
            status: status.as_str(),
            submission_type: produit.compte_rendu.submission_type,
        },
    )
    .await;
    Ok(XmlDuDepot {
        fichier: XmlTva {
            xml: produit.xml,
            company_name,
            accounting_language,
            du,
            au,
            provisoire: i.period.provisional,
            rectificatif: kind == VatReturnKind::Correction,
            concordance: kind == VatReturnKind::Annual,
            compte_rendu: produit.compte_rendu,
        },
        vat_return_id: v.id,
        status: status.as_str().to_string(),
        matches_filed_sha256,
    })
}

// ---------------------------------------------------------------------------
// Construction d'un brouillon (AC-2, AC-4 ; C-3a-19, C-3a-22, arbitrage A3)
// ---------------------------------------------------------------------------

/// Les refus de 84-1 dont cette story fixe le corps (AC-14) : `DejaDepose`,
/// `BrouillonExistant`, `Immuable` ; les autres restent au bras générique.
pub fn demeler_refus(r: RefusDecompte) -> AppError {
    match r {
        RefusDecompte::DejaDepose {
            existing_id,
            status,
            revision,
        } => AppError::VatReturnAlreadyFiled {
            existing_id,
            status: status.as_str(),
            revision,
        },
        RefusDecompte::BrouillonExistant { existing_id } => {
            AppError::VatReturnDraftExists { existing_id }
        }
        RefusDecompte::Immuable { status } => AppError::VatReturnImmutable {
            status: status.as_str(),
        },
        autre => AppError::Database(DbError::VatReturnRefused(autre)),
    }
}

/// Une erreur du dépôt `kesh-db` sur le décompte `id` : `NotFound` →
/// `404 VAT_RETURN_NOT_FOUND`, refus de 84-1 démêlés ([`demeler_refus`]).
pub fn erreur_du_depot(e: DbError, id: i64) -> AppError {
    match e {
        DbError::NotFound => AppError::VatReturnNotFound { vat_return_id: id },
        DbError::VatReturnRefused(r) => demeler_refus(r),
        autre => AppError::Database(autre),
    }
}

/// Le nom de la société, lu sur la connexion de la transaction (la concordance
/// annuelle, 84-5, la lit aussi).
pub(crate) async fn nom_de_la_societe(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
) -> Result<String, AppError> {
    let nom: String = sqlx::query_scalar("SELECT name FROM companies WHERE id = ?")
        .bind(company_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_db_error)?;
    Ok(nom)
}

/// L'en-tête figé du XML (AC-4, C-3a-20, C-3a-22) : l'UID de l'inscription
/// suisse qui couvre `jour` (absent : invariant rompu, `AppError::Internal`),
/// le nom de la société lu sur la transaction, l'instant de l'horloge de
/// l'application à la seconde, la version du binaire et le texte du 280 donné
/// par l'appelant.
pub async fn entete_fige_de_la_societe(
    tx: &mut Transaction<'_, MySql>,
    acces: &ContexteAcces,
    horloge: &(dyn Horloge + 'static),
    jour: NaiveDate,
    texte_280: Option<String>,
) -> Result<EnteteFige, AppError> {
    acces.exiger(EXIGENCE_DEPOSER)?;
    let (inscriptions, _) = vat_settings::load_for_company_on(tx, acces.company_id()).await?;
    let uid = numero_tva_a_la_date(&inscriptions, jour)
        .ok_or_else(|| {
            AppError::Internal(format!(
                "aucune inscription suisse ne couvre le dernier jour assujetti {jour}"
            ))
        })?
        .to_string();
    let organisation_name = nom_de_la_societe(tx, acces.company_id()).await?;
    Ok(EnteteFige {
        uid,
        organisation_name,
        generation_time: horloge.maintenant().timestamp(),
        product_version: VERSION_DU_PRODUIT.to_string(),
        text280: texte_280,
    })
}

/// La fin de la construction d'un brouillon (arbitrage A3, C-3a-19) :
/// l'instantané reçu porte déjà son en-tête figé ; le XML d'essai en est tiré
/// (refus `409 VAT_XML_FORM_NOT_FILEABLE`, `422 VAT_XML_REJECTED` ; la
/// référence métier sans identifiant), puis `create_draft_in_tx` (84-1, rangs
/// 1, 2 et 4) insère, `created_at` de l'horloge. Ne lit ni ne calcule le
/// formulaire ; n'écrit ni audit ni commit. 84-5 l'appelle pour la
/// concordance.
pub async fn enregistrer_brouillon_in_tx(
    tx: &mut Transaction<'_, MySql>,
    acces: &ContexteAcces,
    horloge: &(dyn Horloge + 'static),
    kind: VatReturnKind,
    supersedes_id: Option<i64>,
    instantane: &InstantaneDecompte,
    lignes: &[LigneInstantanee],
) -> Result<VatReturnRecord, AppError> {
    acces.exiger(EXIGENCE_DEPOSER)?;
    xml_de_l_instantane(None, kind, instantane, &traduire_par_l_installation)?;
    let created_at = horloge.maintenant().naive_utc();
    match vat_returns::create_draft_in_tx(
        tx,
        acces.company_id(),
        acces.user_id(),
        created_at,
        kind,
        supersedes_id,
        instantane,
        lignes,
    )
    .await
    {
        Ok(v) => Ok(v),
        Err(DbError::UniqueConstraintViolation(_)) => {
            // Défense (impossible sous les verrous) : jamais un 500.
            Err(occupant_de_la_periode(tx, acces.company_id(), instantane).await)
        }
        // `NotFound` : la version remplacée n'est plus de la période (84-4a) ; sans
        // version remplacée, un invariant rompu — jamais un identifiant 0 (revue
        // P1, L4).
        Err(DbError::NotFound) => Err(match supersedes_id {
            Some(sid) => AppError::VatReturnNotFound { vat_return_id: sid },
            None => AppError::Internal(
                "création d'un brouillon : NotFound sans version remplacée".to_string(),
            ),
        }),
        Err(DbError::VatReturnRefused(r)) => Err(demeler_refus(r)),
        Err(e) => Err(AppError::Database(e)),
    }
}

/// Le refus d'une course sur l'unicité `uq_vat_returns_slot` : le brouillon
/// ou la version déposée qui occupe la période.
async fn occupant_de_la_periode(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    instantane: &InstantaneDecompte,
) -> AppError {
    let p = &instantane.period;
    let versions = match vat_returns::list_by_year_on(tx, company_id, p.year).await {
        Ok(v) => v,
        Err(e) => return AppError::Database(e),
    };
    let mut de_la_periode = Vec::new();
    for v in versions
        .iter()
        .filter(|v| u32::try_from(v.period).ok() == Some(p.number))
    {
        match v.status() {
            Ok(s) => de_la_periode.push((v, s)),
            Err(e) => return AppError::Database(e),
        }
    }
    if let Some((b, _)) = de_la_periode
        .iter()
        .find(|(_, s)| *s == VatReturnStatus::Draft)
    {
        return AppError::VatReturnDraftExists { existing_id: b.id };
    }
    match de_la_periode
        .iter()
        .filter(|(_, s)| *s != VatReturnStatus::Superseded)
        .max_by_key(|(v, _)| v.revision)
    {
        Some((v, s)) => AppError::VatReturnAlreadyFiled {
            existing_id: v.id,
            status: s.as_str(),
            revision: v.revision,
        },
        None => {
            tracing::error!(
                company_id,
                year = p.year,
                period = p.number,
                "unicité de la période violée sans version qui l'occupe"
            );
            AppError::Internal("unicité de la période violée sans occupant".to_string())
        }
    }
}

/// La fin assujettie d'une période, à défaut la fin calendaire (C-3a-3).
fn fin_assujettie(till: Option<NaiveDate>, calendar_till: NaiveDate) -> NaiveDate {
    till.unwrap_or(calendar_till)
}

/// Construit un brouillon depuis le formulaire de la période (C-3a-19 ; AC-2
/// étapes 2 à 7) : rang 1 (sentinelle), formulaire **sur la transaction**
/// (ses refus tels quels), arrondi choisi (`avec_arrondi`), période finie,
/// `controler_creation` de 84-1 selon le genre, en-tête figé, conversion de
/// 84-1, puis [`enregistrer_brouillon_in_tx`]. 84-4a l'appelle pour un
/// rectificatif (`Correction`, `supersedes_id`). La révision vient de
/// `controler_creation`.
#[allow(clippy::too_many_arguments)]
pub async fn creer_brouillon_in_tx(
    tx: &mut Transaction<'_, MySql>,
    acces: &ContexteAcces,
    horloge: &(dyn Horloge + 'static),
    year: i32,
    period: u32,
    kind: VatReturnKind,
    supersedes_id: Option<i64>,
    arrondi: Option<bool>,
) -> Result<VatReturnRecord, AppError> {
    acces.exiger(EXIGENCE_DEPOSER)?;
    let company_id = acces.company_id();
    // Rang 1 (C-0-13) ; les rangs 2 et 4 sont pris par `create_draft_in_tx`.
    bank_accounts::acquire_company_sentinel_lock(tx, company_id).await?;
    let (entree, form) =
        formulaire_tva_et_entree_sur(tx, acces, horloge.aujourd_hui(), year, &period.to_string())
            .await?;
    let cinq_centimes = arrondi.unwrap_or(form.round_payable_to_5ct);
    let form = avec_arrondi(form, cinq_centimes);
    let fin = fin_assujettie(form.period.till, form.period.calendar_till);
    if form.period.provisional {
        return Err(AppError::VatReturnPeriodNotEnded {
            year,
            period,
            till: fin,
        });
    }
    // `controler_creation` de 84-1 (lecture ordinaire ; `create_draft_in_tx`
    // le refait sous ses verrous).
    let versions = vat_returns::list_by_year_on(tx, company_id, year).await?;
    let de_la_periode: Vec<&VatReturnRecord> = versions
        .iter()
        .filter(|v| u32::try_from(v.period).ok() == Some(period))
        .collect();
    let mut existants = Vec::with_capacity(de_la_periode.len());
    for v in &de_la_periode {
        existants.push(VersionExistante {
            id: v.id,
            status: v.status()?,
            revision: v.revision,
        });
    }
    let remplacee = match supersedes_id {
        None => None,
        Some(sid) => {
            let v = de_la_periode
                .iter()
                .find(|v| v.id == sid)
                .ok_or(AppError::VatReturnNotFound { vat_return_id: sid })?;
            Some(VersionRemplacee {
                id: v.id,
                status: v.status()?,
                kind: v.kind()?,
                year: i32::from(v.year),
                period,
                revision: v.revision,
            })
        }
    };
    controler_creation(
        &DemandeCreation {
            kind,
            year,
            period,
            remplacee,
        },
        &existants,
    )
    .map_err(demeler_refus)?;
    let texte = texte_du_280(&form, &entree.codes);
    let entete = entete_fige_de_la_societe(
        tx,
        acces,
        horloge,
        fin,
        (!texte.is_empty()).then_some(texte),
    )
    .await?;
    let (instantane, lignes) = instantane_du_formulaire(&form, &entree.codes, entete)
        .map_err(|e| AppError::Internal(format!("instantané du décompte : {e}")))?;
    enregistrer_brouillon_in_tx(
        tx,
        acces,
        horloge,
        kind,
        supersedes_id,
        &instantane,
        &lignes,
    )
    .await
}

// ---------------------------------------------------------------------------
// Le recalcul du dépôt (AC-9 étapes 3 à 5, AC-10)
// ---------------------------------------------------------------------------

/// Une autre version déposée de la période, hors de la chaîne du brouillon
/// (AC-9 étape 3, défense) : `409 VAT_RETURN_ALREADY_FILED`. À appeler après
/// `lock_for_filing_in_tx`.
pub async fn controler_periode_libre_in_tx(
    tx: &mut Transaction<'_, MySql>,
    acces: &ContexteAcces,
    v: &VatReturnRecord,
) -> Result<(), AppError> {
    acces.exiger(EXIGENCE_DEPOSER)?;
    let versions = vat_returns::list_by_year_on(tx, acces.company_id(), i32::from(v.year)).await?;
    for autre in versions
        .iter()
        .filter(|a| a.period == v.period && a.id != v.id && Some(a.id) != v.supersedes_id)
    {
        let status = autre.status()?;
        if matches!(status, VatReturnStatus::Filed | VatReturnStatus::Reopened) {
            return Err(AppError::VatReturnAlreadyFiled {
                existing_id: autre.id,
                status: status.as_str(),
                revision: autre.revision,
            });
        }
    }
    Ok(())
}

/// La période du brouillon est-elle terminée au jour de l'horloge (AC-9 étape
/// 4, défense) ? `409 VAT_RETURN_PERIOD_NOT_ENDED` sinon.
pub fn controler_periode_finie(
    instantane: &InstantaneDecompte,
    aujourd_hui: NaiveDate,
) -> Result<(), AppError> {
    let p = &instantane.period;
    let fin = fin_assujettie(p.till, p.calendar_till);
    if est_provisoire(fin, aujourd_hui) {
        return Err(AppError::VatReturnPeriodNotEnded {
            year: p.year,
            period: p.number,
            till: fin,
        });
    }
    Ok(())
}

/// Recalcule la période d'un brouillon **sur la transaction du dépôt**, après
/// `lock_for_filing_in_tx`, et rend ses écarts (AC-10). Ordre : le réglage de
/// l'année est comparé avant tout recalcul — changé ou disparu, aucun recalcul
/// (`settingsChanged`) ; sinon le formulaire, à l'arrondi de l'instantané
/// (`avec_arrondi`), converti par `instantane_du_formulaire` ; un refus du
/// recalcul (`VAT_FORM_UNAVAILABLE`, `VAT_PERIOD_NOT_FOUND`) devient `reason`,
/// jamais l'erreur du dépôt.
pub async fn ecarts_du_brouillon_in_tx(
    tx: &mut Transaction<'_, MySql>,
    acces: &ContexteAcces,
    horloge: &(dyn Horloge + 'static),
    v: &VatReturnRecord,
    instantane: &InstantaneDecompte,
) -> Result<Ecarts, AppError> {
    acces.exiger(EXIGENCE_DEPOSER)?;
    let company_id = acces.company_id();
    let (inscriptions, annees) = vat_settings::load_for_company_on(tx, company_id).await?;
    let nom = nom_de_la_societe(tx, company_id).await?;
    let p = &instantane.period;
    let reglage = annees
        .iter()
        .find(|a| i32::from(a.year) == p.year)
        .and_then(|a| a.reglage());
    let reglage_change = match &reglage {
        None => true,
        Some(r) => {
            r.method != instantane.method
                || r.periodicity != p.periodicity
                || r.consideration != instantane.consideration
        }
    };
    if reglage_change {
        // C-0-20 : refus de certitude, non accusable (`reason.code` `settings_changed`).
        let raison = serde_json::json!({ "code": "settings_changed" });
        return Ok(Ecarts::sans_recalcul(instantane, &nom, true, Some(raison)));
    }
    let lu = formulaire_tva_et_entree_sur(
        tx,
        acces,
        horloge.aujourd_hui(),
        p.year,
        &p.number.to_string(),
    )
    .await;
    let (entree, form) = match lu {
        Ok(lu) => lu,
        Err(AppError::VatFormUnavailable { reason, .. }) => {
            let raison = serde_json::json!({
                "code": "VAT_FORM_UNAVAILABLE",
                "reason": reason.as_str(),
            });
            return Ok(Ecarts::sans_recalcul(instantane, &nom, false, Some(raison)));
        }
        Err(AppError::VatPeriodNotFound { .. }) => {
            let raison = serde_json::json!({ "code": "VAT_PERIOD_NOT_FOUND" });
            return Ok(Ecarts::sans_recalcul(instantane, &nom, false, Some(raison)));
        }
        Err(e) => return Err(e),
    };
    let form = avec_arrondi(form, instantane.round_payable_to_5ct);
    let jour = fin_assujettie(form.period.till, form.period.calendar_till);
    let (recalcule, lignes_recalculees) =
        instantane_du_formulaire(&form, &entree.codes, instantane.header.clone())
            .map_err(|e| AppError::Internal(format!("instantané recalculé : {e}")))?;
    let lignes = vat_returns::list_lines_on(tx, company_id, v.id).await?;
    let mut figees = Vec::with_capacity(lignes.len());
    for l in &lignes {
        figees.push(l.ligne()?);
    }
    let actuel = EnteteActuel {
        uid: numero_tva_a_la_date(&inscriptions, jour).map(str::to_string),
        organisation_name: nom,
    };
    Ok(ecarts(
        instantane,
        &figees,
        &recalcule,
        &lignes_recalculees,
        &actuel,
    ))
}

// ---------------------------------------------------------------------------
// Le rectificatif (Story 84-4a) : notices, delta, raisons de refus
// ---------------------------------------------------------------------------

/// Le verrou de période couvre encore une date de la période (84-4a AC-6).
pub const NOTICE_BOOKS_LOCK_COVERS_PERIOD: &str = "BOOKS_LOCK_COVERS_PERIOD";
/// Un exercice qui chevauche la période est clos.
pub const NOTICE_FISCAL_YEAR_CLOSED_IN_PERIOD: &str = "FISCAL_YEAR_CLOSED_IN_PERIOD";
/// La concordance annuelle de l'année est déposée (C-0-12).
pub const NOTICE_ANNUAL_RECONCILIATION_FILED: &str = "ANNUAL_RECONCILIATION_FILED";
/// La période fiscale est finie depuis plus de 5 ans (art. 42 al. 1 LTVA).
pub const NOTICE_PRESCRIPTION_LIKELY: &str = "PRESCRIPTION_LIKELY";
/// La période fiscale est finie depuis plus de 10 ans (art. 42 al. 6 LTVA).
pub const NOTICE_PRESCRIPTION_ABSOLUTE: &str = "PRESCRIPTION_ABSOLUTE";

/// La liste close des notices de 84-4a, dans l'ordre où elles sont rendues.
pub const NOTICE_CODES: [&str; 5] = [
    NOTICE_BOOKS_LOCK_COVERS_PERIOD,
    NOTICE_FISCAL_YEAR_CLOSED_IN_PERIOD,
    NOTICE_ANNUAL_RECONCILIATION_FILED,
    NOTICE_PRESCRIPTION_LIKELY,
    NOTICE_PRESCRIPTION_ABSOLUTE,
];

/// Un avertissement rendu à la réouverture, à la création d'un rectificatif
/// et à son dépôt (AC-6) : signaler, jamais bloquer. `message` est le texte
/// traduit dans la langue de l'installation (C-4a-17) ; l'écran peut le
/// retraduire par `code` et `params`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Notice {
    pub code: &'static str,
    pub params: serde_json::Value,
    pub message: String,
}

/// La clé i18n d'une notice : `vat-return-notice-<code en kebab>`.
pub fn cle_de_la_notice(code: &str) -> String {
    format!(
        "vat-return-notice-{}",
        code.to_lowercase().replace('_', "-")
    )
}

/// Une notice, son message traduit par la clé de [`cle_de_la_notice`] (la
/// concordance annuelle, 84-5, l'emploie pour les siennes).
pub(crate) fn notice(
    code: &'static str,
    params: serde_json::Value,
    args: &[(&str, String)],
    defaut: &str,
) -> Notice {
    let mut fluent = kesh_i18n::FluentArgs::new();
    for (n, v) in args {
        fluent.set(*n, v.clone());
    }
    Notice {
        code,
        params,
        message: crate::errors::t_args(&cle_de_la_notice(code), defaut, &fluent),
    }
}

/// Les codes des notices, tels que l'audit les écrit.
pub fn codes_des_notices(notices: &[Notice]) -> serde_json::Value {
    serde_json::json!(notices.iter().map(|n| n.code).collect::<Vec<_>>())
}

/// La notice de prescription d'une année de TVA au jour `aujourd_hui`, pure
/// (AC-6, C-4a-12) : `PRESCRIPTION_ABSOLUTE` dès le 1er janvier de `year + 11`,
/// sinon `PRESCRIPTION_LIKELY` dès le 1er janvier de `year + 6`, sinon rien.
pub fn notice_de_prescription(year: i32, aujourd_hui: NaiveDate) -> Option<Notice> {
    let premier_janvier = |a: i32| NaiveDate::from_ymd_opt(a, 1, 1);
    let absolue = premier_janvier(year + 11)?;
    let relative = premier_janvier(year + 6)?;
    if aujourd_hui >= absolue {
        let date = kesh_i18n::format_date(&absolue);
        Some(notice(
            NOTICE_PRESCRIPTION_ABSOLUTE,
            serde_json::json!({ "year": year, "absolutelyPrescribedFrom": absolue }),
            &[("year", year.to_string()), ("date", date.clone())],
            &format!(
                "La période fiscale {year} est finie depuis plus de dix ans : prescription absolue depuis le {date} (art. 42 al. 6 LTVA)."
            ),
        ))
    } else if aujourd_hui >= relative {
        let date = kesh_i18n::format_date(&relative);
        Some(notice(
            NOTICE_PRESCRIPTION_LIKELY,
            serde_json::json!({ "year": year, "prescribedFrom": relative }),
            &[("year", year.to_string()), ("date", date.clone())],
            &format!(
                "La période fiscale {year} est finie depuis plus de cinq ans : la créance est probablement prescrite depuis le {date} (art. 42 al. 1 LTVA), sauf interruption."
            ),
        ))
    } else {
        None
    }
}

/// La raison pour laquelle une version ne se rouvre pas (AC-3), pure ; `None`
/// si elle se rouvre. Priorité : `annual_not_correctable` (genre, quel que soit
/// le statut), puis le statut.
pub fn raison_de_non_reouverture(
    status: VatReturnStatus,
    kind: VatReturnKind,
) -> Option<&'static str> {
    if kind == VatReturnKind::Annual {
        return Some("annual_not_correctable");
    }
    match status {
        VatReturnStatus::Filed => None,
        VatReturnStatus::Draft => Some("not_filed"),
        VatReturnStatus::Reopened => Some("already_reopened"),
        VatReturnStatus::Superseded => Some("superseded"),
    }
}

/// Le refus de réouverture d'une version (corps de l'AC-3), ou `None`.
/// `versions` sont les versions de sa période (lues sous les verrous) : pour
/// `superseded`, le message nomme la dernière version déposée
/// ([`derniere_revision_deposee`], revue P1, L5).
pub fn refus_de_reouverture(
    v: &VatReturnRecord,
    versions: &[VatReturnRecord],
) -> Result<Option<AppError>, AppError> {
    let Some(reason) = raison_de_non_reouverture(v.status()?, v.kind()?) else {
        return Ok(None);
    };
    let derniere_revision = if reason == "superseded" {
        derniere_revision_deposee(v, versions)?
    } else {
        None
    };
    Ok(Some(AppError::VatReturnNotReopenable {
        reason,
        year: v.year,
        period: v.period,
        revision: v.revision,
        derniere_revision,
    }))
}

/// La révision de la version courante (`filed` ou `reopened`) de la période de
/// `v`, parmi `versions` ; `None` s'il n'y en a pas.
pub fn derniere_revision_deposee(
    v: &VatReturnRecord,
    versions: &[VatReturnRecord],
) -> Result<Option<i32>, AppError> {
    let mut derniere = None;
    for w in versions
        .iter()
        .filter(|w| w.year == v.year && w.period == v.period)
    {
        if matches!(
            w.status()?,
            VatReturnStatus::Filed | VatReturnStatus::Reopened
        ) {
            derniere = derniere.max(Some(w.revision));
        }
    }
    Ok(derniere)
}

/// La concordance annuelle **déposée** de l'année, lue sur la transaction
/// (AC-5) : appelée après les verrous de l'AC-13, sentinelle tenue, elle dit
/// l'état vrai à l'instant du geste.
pub async fn concordance_deposee_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    year: i32,
) -> Result<Option<VatReturnRecord>, AppError> {
    let versions = vat_returns::list_by_year_on(tx, company_id, year).await?;
    for v in versions {
        if v.kind()? == VatReturnKind::Annual && v.status()? == VatReturnStatus::Filed {
            return Ok(Some(v));
        }
    }
    Ok(None)
}

/// Story 84-7 (AC-10) : le refus d'un brouillon rectificatif **rendu orphelin**
/// par la concordance — sa version remplacée a été regelée par elle (statut
/// `filed`, `reopened_at` renseigné : seule la concordance fait passer
/// `reopened → filed`, A-1) et la concordance de l'année est déposée. `None`
/// pour tout autre décompte, et le dépôt suit son cours.
///
/// À appeler dans le dépôt juste **après** `lock_for_filing_in_tx` (les
/// versions de la période sont verrouillées au rang 4) et **avant** le
/// recalcul : un brouillon orphelin dont le grand livre a bougé rendrait sinon
/// `VAT_RETURN_STALE`, accusable pour rien (C-7-3). Aucun verrou neuf.
pub async fn refus_du_brouillon_orphelin_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    v: &VatReturnRecord,
) -> Result<Option<AppError>, AppError> {
    let Some(sid) = v.supersedes_id else {
        return Ok(None);
    };
    if v.kind()? != VatReturnKind::Correction || v.status()? != VatReturnStatus::Draft {
        return Ok(None);
    }
    let versions = vat_returns::list_by_year_on(tx, company_id, i32::from(v.year)).await?;
    let Some(remplacee) = versions.iter().find(|r| r.id == sid) else {
        return Ok(None);
    };
    if remplacee.status()? != VatReturnStatus::Filed || remplacee.reopened_at.is_none() {
        return Ok(None);
    }
    for a in &versions {
        if a.kind()? == VatReturnKind::Annual && a.status()? == VatReturnStatus::Filed {
            return Ok(Some(AppError::VatReturnNotCorrectable {
                reason: "not_reopened",
                status: Some(VatReturnStatus::Filed.as_str()),
                kind: Some(remplacee.kind()?.as_str()),
                revision: Some(remplacee.revision),
                annual: Some((a.id, a.year)),
            }));
        }
    }
    Ok(None)
}

/// Les notices **d'état** d'une version (AC-6) : `ANNUAL_RECONCILIATION_FILED`
/// et `PRESCRIPTION_*`. Une seule fonction pour la réouverture, la création
/// d'un rectificatif et son dépôt (DRY) ; à appeler dans la transaction, après
/// les verrous. `declaredDelta` (les chiffres que la concordance a déclarés pour
/// la période) est calculé par la concordance (84-5) depuis son instantané ;
/// tant qu'il ne l'est pas, il vaut `[]`.
pub async fn notices_d_etat(
    tx: &mut Transaction<'_, MySql>,
    acces: &ContexteAcces,
    horloge: &(dyn Horloge + 'static),
    v: &VatReturnRecord,
) -> Result<Vec<Notice>, AppError> {
    let year = i32::from(v.year);
    let mut notices = Vec::new();
    if let Some(a) = concordance_deposee_in_tx(tx, acces.company_id(), year).await? {
        let filed_at = a.filed_at.ok_or_else(|| {
            AppError::Internal(format!("vat_returns {} : déposé sans instant", a.id))
        })?;
        // Story 84-5 (AC-15) : ce que la concordance a déclaré pour la période,
        // lu dans son instantané par la seule fonction de l'epic.
        let declared = match (instantane_de(&a)?.annual, u32::try_from(v.period)) {
            (Some(base), Ok(period)) => delta_declare_de_la_periode(&base, period),
            _ => Vec::new(),
        };
        notices.push(notice(
            NOTICE_ANNUAL_RECONCILIATION_FILED,
            serde_json::json!({
                "year": year,
                "annualReturnId": a.id,
                "filedAt": filed_at,
                "declaredDelta": declared,
            }),
            &[("year", year.to_string())],
            &format!(
                "La concordance annuelle {year} est déposée : le rectificatif déclare l’écart entier avec la version remplacée, y compris ce que la concordance a déjà déclaré pour la période ; ne déclarez pas deux fois la même différence."
            ),
        ));
    }
    notices.extend(notice_de_prescription(year, horloge.aujourd_hui()));
    Ok(notices)
}

/// Les notices de la réouverture (AC-6) : le verrou de période et les exercices
/// clos qui couvrent la période, puis les notices d'état ([`notices_d_etat`]).
pub async fn notices_de_reouverture(
    tx: &mut Transaction<'_, MySql>,
    acces: &ContexteAcces,
    horloge: &(dyn Horloge + 'static),
    v: &VatReturnRecord,
) -> Result<Vec<Notice>, AppError> {
    let company_id = acces.company_id();
    let mut notices = Vec::new();
    let verrou: Option<NaiveDate> =
        sqlx::query_scalar("SELECT books_locked_through FROM companies WHERE id = ?")
            .bind(company_id)
            .fetch_one(&mut **tx)
            .await
            .map_err(map_db_error)?;
    if let Some(borne) = verrou.filter(|b| *b >= v.period_start) {
        let date = kesh_i18n::format_date(&borne);
        notices.push(notice(
            NOTICE_BOOKS_LOCK_COVERS_PERIOD,
            serde_json::json!({ "booksLockedThrough": borne, "periodEnd": v.period_end }),
            &[("date", date.clone())],
            &format!(
                "Le verrou de période couvre encore la période jusqu’au {date} : pour y écrire la correction, un administrateur le lève ; Kesh ne le lève pas."
            ),
        ));
    }
    let clos: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM fiscal_years WHERE company_id = ? AND status = ? \
         AND start_date <= ? AND end_date >= ? ORDER BY start_date",
    )
    .bind(company_id)
    .bind(kesh_db::entities::FiscalYearStatus::Closed.as_str())
    .bind(v.period_end)
    .bind(v.period_start)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if !clos.is_empty() {
        let noms = clos.join(", ");
        notices.push(notice(
            NOTICE_FISCAL_YEAR_CLOSED_IN_PERIOD,
            serde_json::json!({ "fiscalYearNames": clos }),
            &[("names", noms.clone())],
            &format!(
                "Un exercice qui couvre la période est clos ({noms}) : pour y écrire la correction, un administrateur doit rouvrir les exercices clôturés jusqu'à celui-ci, en commençant par le plus récent."
            ),
        ));
    }
    notices.extend(notices_d_etat(tx, acces, horloge, v).await?);
    Ok(notices)
}

/// L'instant de la réouverture (AC-4, C-4a-16) : `maintenant`, tronqué à la
/// milliseconde (`DATETIME(3)`) ; si la concordance de l'année est déposée et
/// que cet instant ne lui est pas strictement postérieur, son `filed_at` +
/// 1 ms. Pure.
pub fn instant_de_reouverture(
    maintenant: NaiveDateTime,
    concordance_filed_at: Option<NaiveDateTime>,
) -> NaiveDateTime {
    use chrono::SubsecRound;
    let lu = maintenant.trunc_subsecs(3);
    match concordance_filed_at {
        Some(f) if lu <= f => f + chrono::Duration::milliseconds(1),
        _ => lu,
    }
}

/// Les six totaux du delta, **snake_case**, tels que l'audit du dépôt d'un
/// rectificatif les écrit (`delta_totals`, AC-14) — jamais la sérialisation
/// camelCase de [`DeltaDecompte`].
pub fn delta_totals_pour_audit(d: &DeltaDecompte) -> serde_json::Value {
    let t = &d.totals;
    let mut o = serde_json::Map::new();
    for (cle, x) in [
        ("tax_due", &t.tax_due),
        ("input_tax", &t.input_tax),
        ("payable", &t.payable),
        ("payable_rounded", &t.payable_rounded),
        ("acquisition_base", &t.acquisition_base),
        ("acquisition_tax", &t.acquisition_tax),
    ] {
        o.insert(
            cle.to_string(),
            serde_json::json!({
                "previous": x.previous.to_string(),
                "current": x.current.to_string(),
                "delta": x.delta.to_string(),
            }),
        );
    }
    serde_json::Value::Object(o)
}

/// Le delta d'un rectificatif contre la version qu'il remplace (AC-11), exposé
/// au détail ; calculé à la lecture, jamais stocké.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeltaDuDepot {
    pub superseded_id: i64,
    pub revision: i32,
    pub previous_revision: i32,
    #[serde(flatten)]
    pub delta: DeltaDecompte,
}

/// Le delta d'une version et de celle qu'elle remplace : `None` hors d'un
/// rectificatif.
pub fn delta_du_depot(
    v: &VatReturnRecord,
    remplacee: Option<&VatReturnRecord>,
) -> Result<Option<DeltaDuDepot>, AppError> {
    if v.kind()? != VatReturnKind::Correction {
        return Ok(None);
    }
    let Some(r) = remplacee else {
        return Ok(None);
    };
    Ok(Some(DeltaDuDepot {
        superseded_id: r.id,
        revision: v.revision,
        previous_revision: r.revision,
        delta: delta_entre_instantanes(&instantane_de(r)?, &instantane_de(v)?),
    }))
}

// ---------------------------------------------------------------------------
// Story 84-6a — les pièces du dépôt, en lecture (AC-9, AC-10 ; C-3a-12)
// ---------------------------------------------------------------------------

/// Le genre d'une pièce (colonne `vat_return_documents.kind`, contrainte
/// `CHECK` de la migration de 84-1) : `match` exhaustif, aucun littéral épars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenreDePiece {
    /// Le XML réellement envoyé au portail (`xml_sent`).
    XmlEnvoye,
    /// Le PDF rendu par le portail de l'AFC (`portal_pdf`).
    PdfDuPortail,
    /// Toute autre pièce reçue (`other`).
    Autre,
}

impl GenreDePiece {
    /// Les trois genres, dans l'ordre de la contrainte.
    pub const TOUS: [GenreDePiece; 3] = [Self::XmlEnvoye, Self::PdfDuPortail, Self::Autre];

    /// La valeur de la colonne et du champ `kind`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::XmlEnvoye => "xml_sent",
            Self::PdfDuPortail => "portal_pdf",
            Self::Autre => "other",
        }
    }

    /// Le genre d'une valeur de `kind`, `None` hors de la liste.
    pub fn depuis(valeur: &str) -> Option<Self> {
        Self::TOUS.into_iter().find(|g| g.as_str() == valeur)
    }
}

/// L'auteur d'une pièce : son identifiant et son nom d'utilisateur (`null`
/// s'il n'est plus lisible dans la société).
#[derive(Debug, Clone, Serialize)]
pub struct AuteurDePiece {
    pub id: i64,
    pub username: Option<String>,
}

/// Une pièce telle que l'API la rend (`VatReturnDocument`, AC-9) : jamais de
/// chemin de stockage.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PieceDuDepot {
    pub id: i64,
    pub kind: String,
    pub original_filename: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub uploaded_at: NaiveDateTime,
    pub uploaded_by: AuteurDePiece,
    /// `true`/`false` pour un `xml_sent` selon que son empreinte est celle du
    /// XML de l'instantané (`vat_returns.xml_sha256`), `null` sans empreinte
    /// au décompte et pour les autres genres (AC-7).
    pub xml_matches_snapshot: Option<bool>,
}

/// La concordance d'une pièce avec le XML de l'instantané (AC-7) : `None`
/// hors `xml_sent` ou sans `xml_sha256` au décompte.
pub fn concordance_avec_l_instantane(
    kind: &str,
    sha256: &str,
    xml_sha256: Option<&str>,
) -> Option<bool> {
    if GenreDePiece::depuis(kind) != Some(GenreDePiece::XmlEnvoye) {
        return None;
    }
    xml_sha256.map(|attendu| attendu == sha256)
}

/// La forme publique d'une pièce, son auteur déjà nommé.
fn piece_publique(
    r: &VatReturnDocumentRecord,
    xml_sha256: Option<&str>,
    username: Option<String>,
) -> PieceDuDepot {
    PieceDuDepot {
        id: r.id,
        kind: r.kind.clone(),
        original_filename: crate::document_storage::nom_de_la_piece_enregistree(
            &r.original_filename,
            &r.mime_type,
        ),
        mime_type: r.mime_type.clone(),
        size_bytes: r.size_bytes,
        sha256: r.sha256.clone(),
        uploaded_at: r.uploaded_at,
        uploaded_by: AuteurDePiece {
            id: r.uploaded_by,
            username,
        },
        xml_matches_snapshot: concordance_avec_l_instantane(&r.kind, &r.sha256, xml_sha256),
    }
}

/// `GET /api/v1/vat-returns/{id}/documents` (AC-9) : les pièces d'un décompte
/// de la société, tout statut (brouillon compris : liste vide), triées par
/// `uploaded_at` puis `id` ; lecture sans trace. Décompte inconnu ou d'une
/// autre société : `404 VAT_RETURN_NOT_FOUND`.
pub async fn pieces_du_depot(
    acces: &ContexteAcces,
    lecture: &Lecture,
    id: i64,
) -> Result<Vec<PieceDuDepot>, AppError> {
    acces.exiger(EXIGENCE_LIRE_DEPOT)?;
    let v = trouver(acces, lecture, id).await?;
    let lignes =
        vat_return_documents::list_by_return(lecture.pool(), acces.company_id(), id).await?;
    let mut cache = BTreeMap::new();
    let mut pieces = Vec::with_capacity(lignes.len());
    for r in &lignes {
        let nom =
            libelle_en_cache(lecture, acces.company_id(), Some(r.uploaded_by), &mut cache).await?;
        pieces.push(piece_publique(r, v.xml_sha256.as_deref(), nom));
    }
    Ok(pieces)
}

/// Une pièce **déjà lue** dans la transaction d'écriture (`POST …/documents`),
/// rendue après le commit ; seul le nom de son auteur se lit encore. Une
/// erreur de cette lecture ne fait pas annoncer en échec une pièce enregistrée
/// (revue P1, L2) : le nom vaut alors `null`, et l'erreur va au journal du
/// serveur.
pub async fn piece_de_l_enregistrement(
    acces: &ContexteAcces,
    lecture: &Lecture,
    r: &VatReturnDocumentRecord,
    xml_sha256: Option<&str>,
) -> Result<PieceDuDepot, AppError> {
    acces.exiger(EXIGENCE_LIRE_DEPOT)?;
    let nom = match libelle(lecture, acces.company_id(), Some(r.uploaded_by)).await {
        Ok(n) => n,
        Err(e) => {
            tracing::warn!(
                document_id = r.id,
                "pièce de décompte enregistrée ; nom de l'auteur illisible : {e}"
            );
            None
        }
    };
    Ok(piece_publique(r, xml_sha256, nom))
}

/// La ligne d'une pièce à télécharger (AC-10), patron de
/// `services::pieces::lire_entiere` : l'exigence, le décompte de la société
/// (`404 VAT_RETURN_NOT_FOUND`), puis la pièce filtrée par société, décompte
/// **et** identifiant (`404 VAT_RETURN_DOCUMENT_NOT_FOUND`). Le handler lit le
/// fichier et rend les octets.
pub async fn piece_a_servir(
    acces: &ContexteAcces,
    lecture: &Lecture,
    id: i64,
    document_id: i64,
) -> Result<VatReturnDocumentRecord, AppError> {
    acces.exiger(EXIGENCE_LIRE_DEPOT)?;
    trouver(acces, lecture, id).await?;
    vat_return_documents::find_scoped(lecture.pool(), acces.company_id(), id, document_id)
        .await?
        .ok_or(AppError::VatReturnDocumentNotFound {
            vat_return_id: id,
            document_id,
        })
}

#[cfg(test)]
#[path = "depots_tva_tests.rs"]
mod tests;
