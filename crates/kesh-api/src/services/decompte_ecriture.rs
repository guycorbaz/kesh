//! L'écriture de décompte d'un décompte de TVA déposé (Story tva4b-1, Epic
//! TVA-4b, conception § 6.3) : la **proposition**, partagée par le `GET` et par
//! le `POST` de `/api/v1/vat-returns/{id}/settlement` (DRY : le `POST` la
//! recalcule sous verrou par la même fonction, [`proposition_in`]).
//!
//! Le calcul est celui, pur, de `kesh_core::accounting::vat_settlement` ; ce
//! module lit ses faits (lignes de l'instantané, compte de décompte, compte
//! d'arrondi, comptes, « déjà passé » des autres versions, bornes de date,
//! concordance comptabilisée) et assemble la vue. **Dérogation écrite à R4**
//! (comme `depots_tva`) : [`proposition_in`] reçoit la connexion de l'appelant —
//! la transaction de lecture du `GET`, ou la transaction d'écriture du `POST`
//! après ses verrous — et n'en ouvre aucune. L'écriture, l'audit et le commit
//! restent au handler (`routes/vat_returns.rs`). Jamais servi au MCP.

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_returns::{LigneInstantanee, VatReturnKind};
use kesh_core::accounting::vat_settlement::{
    self, AvertissementDecompte, DateProposee, EntreeCible, MotifDeDeplacement,
    RefusEcritureDeDecompte,
};
use kesh_db::entities::vat_return::VatReturnRecord;
use kesh_db::repositories::company_invoice_settings::{self, AccountLock};
use kesh_db::repositories::vat_returns::{
    self, CompteDuDecompte, EcriturePassee, Lecture as LectureDb,
};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::MySqlConnection;

use crate::errors::{AppError, t, t_args};
use crate::exports::metadata::sha256_hex;

// ---------------------------------------------------------------------------
// Les refus (empêchements et refus d'état)
// ---------------------------------------------------------------------------

/// Pourquoi une comptabilisation, ou son annulation, est refusée — liste
/// fermée ; chaque refus porte son statut, son code stable, son message traduit
/// et ses `details` camelCase (une table, aucune seconde liste).
#[derive(Debug, Clone, PartialEq)]
pub enum RefusComptabilisation {
    /// Aucun compte actif de rôle `VatSettlement`, imputable, du bon type.
    AccountMissing,
    /// Le compte d'arrondi reçu ne convient pas (`reason` : liste fermée).
    RoundingAccountInvalid {
        account_id: i64,
        reason: &'static str,
    },
    /// Arrondi non nul, ni compte reçu ni compte proposé utilisable.
    RoundingAccountMissing,
    /// Date non reçue et aucune date proposable (AC-9).
    DateUnavailable,
    /// Le delta est nul (Q-1-3).
    NothingToPost,
    /// La proposition recalculée sous verrou n'est plus celle qui a été vue.
    ProposalChanged { proposal: Box<serde_json::Value> },
    /// Le décompte porte déjà une écriture de décompte.
    AlreadySettled { entry_id: i64 },
    /// Annulation d'un décompte non comptabilisé.
    NotSettled,
    /// Le paiement est rapproché (tva4b-4).
    Paid { payment_entry_id: i64 },
    /// Une version plus récente de la période est comptabilisée.
    LaterVersionSettled { return_id: i64, revision: i32 },
    /// TDFN ou taux forfaitaire (C-0-6).
    MethodNotServed { method: &'static str },
}

impl RefusComptabilisation {
    /// Le statut HTTP, en nombre (la couche de services ne nomme pas les types
    /// d'Axum, AC10 (vi) ; `errors.rs` le convertit).
    pub fn status(&self) -> u16 {
        match self {
            Self::AccountMissing
            | Self::RoundingAccountInvalid { .. }
            | Self::RoundingAccountMissing => 400,
            Self::DateUnavailable
            | Self::NothingToPost
            | Self::ProposalChanged { .. }
            | Self::AlreadySettled { .. }
            | Self::NotSettled
            | Self::Paid { .. }
            | Self::LaterVersionSettled { .. }
            | Self::MethodNotServed { .. } => 409,
        }
    }

    /// Le code stable.
    pub fn code(&self) -> &'static str {
        match self {
            Self::AccountMissing => "VAT_SETTLEMENT_ACCOUNT_MISSING",
            Self::RoundingAccountInvalid { .. } => "VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID",
            Self::RoundingAccountMissing => vat_settlement::VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING,
            Self::DateUnavailable => "VAT_SETTLEMENT_DATE_UNAVAILABLE",
            Self::NothingToPost => "VAT_SETTLEMENT_NOTHING_TO_POST",
            Self::ProposalChanged { .. } => "VAT_SETTLEMENT_PROPOSAL_CHANGED",
            Self::AlreadySettled { .. } => "VAT_RETURN_ALREADY_SETTLED",
            Self::NotSettled => "VAT_RETURN_NOT_SETTLED",
            Self::Paid { .. } => "VAT_SETTLEMENT_PAID",
            Self::LaterVersionSettled { .. } => "VAT_SETTLEMENT_LATER_VERSION_SETTLED",
            Self::MethodNotServed { .. } => vat_settlement::VAT_SETTLEMENT_METHOD_NOT_SERVED,
        }
    }

    /// Le message traduit.
    pub fn message(&self) -> String {
        match self {
            Self::AccountMissing => t(
                "error-vat-settlement-account-missing",
                "Aucun compte de décompte TVA utilisable : désignez un compte actif et imputable au rôle « Décompte TVA » dans le plan comptable.",
            ),
            Self::RoundingAccountInvalid { .. } => t(
                "error-vat-settlement-rounding-account-invalid",
                "Ce compte ne peut pas recevoir l’écart d’arrondi : choisissez un compte actif, imputable, en francs, hors des comptes de TVA et du compte de décompte.",
            ),
            Self::RoundingAccountMissing => t(
                "error-vat-settlement-rounding-account-missing",
                "L’arrondi aux 5 centimes laisse un écart : choisissez le compte où le passer, ou demandez à un administrateur de désigner le compte de différences d’arrondi dans Administration → Facturation.",
            ),
            Self::DateUnavailable => t(
                "error-vat-settlement-date-unavailable",
                "Aucune date ne permet de passer l’écriture après la fin de la période : les exercices suivants sont clos ou verrouillés. Ouvrez un exercice ou choisissez une date.",
            ),
            Self::NothingToPost => t(
                "error-vat-settlement-nothing-to-post",
                "Rien à comptabiliser : ce décompte ne change aucun montant déjà passé.",
            ),
            Self::ProposalChanged { .. } => t(
                "error-vat-settlement-proposal-changed",
                "L’écriture proposée a changé depuis son affichage : vérifiez la nouvelle proposition, puis confirmez de nouveau.",
            ),
            Self::AlreadySettled { .. } => t(
                "error-vat-return-already-settled",
                "Ce décompte est déjà comptabilisé : annulez sa comptabilisation pour en passer une autre.",
            ),
            Self::NotSettled => t(
                "error-vat-return-not-settled",
                "Ce décompte n’est pas comptabilisé : il n’y a rien à annuler.",
            ),
            Self::Paid { .. } => t(
                "error-vat-settlement-paid",
                "Le paiement de ce décompte est rapproché : annulez d’abord ce rapprochement, puis la comptabilisation.",
            ),
            Self::LaterVersionSettled { revision, .. } => {
                let mut args = kesh_i18n::FluentArgs::new();
                args.set("revision", *revision);
                t_args(
                    "error-vat-settlement-later-version-settled",
                    &format!(
                        "La version {revision} de ce décompte est comptabilisée : annulez d’abord sa comptabilisation."
                    ),
                    &args,
                )
            }
            Self::MethodNotServed { .. } => t(
                "error-vat-settlement-method-not-served",
                "Kesh ne comptabilise pas encore un décompte selon la méthode des taux de la dette fiscale nette ou des taux forfaitaires.",
            ),
        }
    }

    /// Les `details` (camelCase).
    pub fn details(&self) -> serde_json::Value {
        use serde_json::json;
        match self {
            Self::AccountMissing
            | Self::RoundingAccountMissing
            | Self::DateUnavailable
            | Self::NothingToPost
            | Self::NotSettled => json!({}),
            Self::RoundingAccountInvalid { account_id, reason } => {
                json!({ "accountId": account_id, "reason": reason })
            }
            Self::ProposalChanged { proposal } => json!({ "proposal": proposal }),
            Self::AlreadySettled { entry_id } => json!({ "entryId": entry_id }),
            Self::Paid { payment_entry_id } => json!({ "paymentEntryId": payment_entry_id }),
            Self::LaterVersionSettled {
                return_id,
                revision,
            } => json!({ "returnId": return_id, "revision": revision }),
            Self::MethodNotServed { method } => json!({ "method": method }),
        }
    }

    /// Le constat de la proposition (`blockers[]`) : le même code, les mêmes
    /// `params` et le même message que le refus du `POST`.
    fn constat(&self) -> Constat {
        Constat {
            code: self.code(),
            params: self.details(),
            message: self.message(),
        }
    }
}

impl From<RefusComptabilisation> for AppError {
    fn from(r: RefusComptabilisation) -> Self {
        AppError::VatSettlementRefused(Box::new(r))
    }
}

// ---------------------------------------------------------------------------
// La vue
// ---------------------------------------------------------------------------

/// Un avertissement ou un empêchement : code stable, `params` camelCase,
/// message traduit.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Constat {
    pub code: &'static str,
    pub params: serde_json::Value,
    pub message: String,
}

/// La date proposée déplacée.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DateDeplacee {
    pub reason: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub through: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_number: Option<String>,
}

/// Une écriture de décompte encore passée d'une autre version.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EcritureAnterieure {
    pub entry_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub return_id: i64,
    pub revision: i32,
}

/// Une ligne de l'écriture proposée.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LigneVue {
    pub account_id: i64,
    pub account_number: String,
    pub account_name: String,
    /// `vat`, `settlement`, `rounding`, `previous`.
    pub kind: &'static str,
    pub debit: Decimal,
    pub credit: Decimal,
}

/// Les totaux de l'écriture.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Totaux {
    pub debit: Decimal,
    pub credit: Decimal,
}

/// L'arrondi.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArrondiVue {
    pub amount: Decimal,
    pub account_id: Option<i64>,
    pub proposed_account_id: Option<i64>,
}

/// La proposition (AC-11).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Proposition {
    pub date: Option<NaiveDate>,
    pub default_date: Option<NaiveDate>,
    pub date_moved: Option<DateDeplacee>,
    pub period_from: NaiveDate,
    pub period_till: NaiveDate,
    pub label: String,
    pub basis: &'static str,
    pub previous_entries: Vec<EcritureAnterieure>,
    pub lines: Vec<LigneVue>,
    pub totals: Totaux,
    /// Le montant porté au compte de décompte par cette écriture, dû positif.
    pub settlement_amount: Decimal,
    pub rounding: Option<ArrondiVue>,
    pub nothing_to_post: bool,
    pub fingerprint: String,
    pub warnings: Vec<Constat>,
    pub blockers: Vec<Constat>,
}

/// Ce que le `POST` lit d'une proposition, à côté de sa vue.
#[derive(Debug, Clone)]
pub struct Calcul {
    pub vue: Proposition,
    /// L'écriture à passer (le delta), `compte → débit − crédit`.
    pub table: BTreeMap<i64, Decimal>,
    pub compte_de_decompte: Option<i64>,
    pub compte_d_arrondi: Option<i64>,
    /// Les empêchements, dans l'ordre des refus du `POST` (AC-12).
    pub empechements: Vec<RefusComptabilisation>,
    /// La date proposée (sans date reçue).
    pub date_proposee: Option<DateProposee>,
    pub precedentes: Vec<EcriturePassee>,
    pub arrondi: Decimal,
}

/// Ce que l'utilisateur choisit (paramètres du `GET`, corps du `POST`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Choix {
    pub date: Option<NaiveDate>,
    pub rounding_account_id: Option<i64>,
}

/// La valeur `basis` d'un genre.
pub fn basis(kind: VatReturnKind) -> &'static str {
    match kind {
        VatReturnKind::Initial => "initial",
        VatReturnKind::Correction => "correction",
        VatReturnKind::Annual => "annual",
    }
}

/// La méthode servie, ou le refus (C-0-6) — avant toute lecture des faits.
pub fn controler_methode(v: &VatReturnRecord) -> Result<(), AppError> {
    match v.method()? {
        VatMethod::Effective => Ok(()),
        m @ (VatMethod::NetTaxRate | VatMethod::FlatRate) => {
            Err(RefusComptabilisation::MethodNotServed { method: m.as_str() }.into())
        }
    }
}

/// L'empreinte d'une écriture : SHA-256 hexadécimal de la forme canonique
/// `date` + lignes `accountId:debit:credit` triées (montants normalisés).
pub fn empreinte(date: Option<NaiveDate>, lignes: &[LigneVue]) -> String {
    let mut l: Vec<String> = lignes
        .iter()
        .map(|x| {
            format!(
                "{}:{}:{}",
                x.account_id,
                x.debit.normalize(),
                x.credit.normalize()
            )
        })
        .collect();
    l.sort();
    let forme = format!(
        "{}|{}",
        date.map(|d| d.to_string()).unwrap_or_default(),
        l.join(";")
    );
    sha256_hex(forme.as_bytes())
}

/// La raison du refus d'un compte d'arrondi (liste fermée, AC-12), `None` s'il
/// convient.
pub fn raison_du_compte_d_arrondi(
    compte: Option<&CompteDuDecompte>,
    compte_de_decompte: Option<i64>,
    mouvement: &BTreeMap<i64, Decimal>,
) -> Option<&'static str> {
    let Some(c) = compte else {
        return Some("unknown");
    };
    if !c.active {
        return Some("archived");
    }
    if c.is_mirror {
        return Some("mirror");
    }
    if !c.postable {
        return Some("not_postable");
    }
    if c.currency.is_some() {
        return Some("foreign_currency");
    }
    if c.role.is_some_and(|r| r.is_vat_account()) {
        return Some("vat_role");
    }
    if Some(c.id) == compte_de_decompte
        || c.role == Some(kesh_db::entities::AccountRole::VatSettlement)
    {
        return Some("settlement_role");
    }
    if mouvement.contains_key(&c.id) {
        return Some("in_movement");
    }
    None
}

/// Le motif de déplacement exposé.
fn date_deplacee(m: MotifDeDeplacement, comptes: &BTreeMap<i64, CompteDuDecompte>) -> DateDeplacee {
    match m {
        MotifDeDeplacement::NoFiscalYear | MotifDeDeplacement::FiscalYearClosed => DateDeplacee {
            reason: m.as_str(),
            through: None,
            account_id: None,
            account_number: None,
        },
        MotifDeDeplacement::PeriodLocked { through } => DateDeplacee {
            reason: m.as_str(),
            through: Some(through),
            account_id: None,
            account_number: None,
        },
        MotifDeDeplacement::AccountFrozen {
            account_id,
            through,
        } => DateDeplacee {
            reason: m.as_str(),
            through: Some(through),
            account_id: Some(account_id),
            account_number: comptes.get(&account_id).map(|c| c.number.clone()),
        },
    }
}

fn avertissement(
    code: &'static str,
    cle: &str,
    defaut: &str,
    params: serde_json::Value,
) -> Constat {
    Constat {
        code,
        params,
        message: t(cle, defaut),
    }
}

/// **La** proposition d'un décompte (AC-5 à AC-11), sur la connexion de
/// l'appelant : `lecture = Conseil` pour le `GET` (sans verrou),
/// `Verrouillante` sous le `POST`, après ses verrous (comptes en partagé,
/// jamais `FOR UPDATE`, C-1-6). `versions` : toutes les versions de la
/// période, `v` comprise. L'état (`filed`, non comptabilisé, méthode servie)
/// est contrôlé par l'appelant.
pub async fn proposition_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    v: &VatReturnRecord,
    versions: &[VatReturnRecord],
    choix: Choix,
    lecture: LectureDb,
) -> Result<Calcul, AppError> {
    let verrou = match lecture {
        LectureDb::Verrouillante => AccountLock::Share,
        LectureDb::Conseil => AccountLock::None,
    };
    let i = v.instantane()?;
    let kind = v.kind()?;
    let lignes: Vec<LigneInstantanee> = vat_returns::list_lines_on(conn, company_id, v.id)
        .await?
        .iter()
        .map(|l| l.ligne())
        .collect::<Result<_, _>>()?;
    let mouvement = vat_settlement::mouvement_declare_par_compte(&lignes);
    let s = company_invoice_settings::usable_settlement_account(conn, company_id, verrou).await?;
    let arrondi = i.totals.payable_rounded - i.totals.payable;

    // Le « déjà passé » des autres versions encore comptabilisées.
    let autres: Vec<VatReturnRecord> = versions.iter().filter(|x| x.id != v.id).cloned().collect();
    let (deja, precedentes) = vat_returns::settled_postings_on(conn, company_id, &autres).await?;

    // Les comptes lus : mouvement, décompte, arrondi reçu et proposé, déjà passé.
    let defaut = company_invoice_settings::find_by_company(&mut *conn, company_id)
        .await?
        .and_then(|r| r.default_rounding_account_id);
    let mut ids: BTreeSet<i64> = mouvement.keys().copied().collect();
    ids.extend(s);
    ids.extend(choix.rounding_account_id);
    ids.extend(defaut);
    ids.extend(deja.keys().copied());
    let ids: Vec<i64> = ids.into_iter().collect();
    let comptes: BTreeMap<i64, CompteDuDecompte> =
        vat_returns::settlement_accounts_on(conn, company_id, &ids, lecture)
            .await?
            .into_iter()
            .map(|c| (c.id, c))
            .collect();

    // Le compte d'arrondi : reçu (contrôlé), sinon proposé s'il convient.
    let mut empechements: Vec<RefusComptabilisation> = Vec::new();
    if s.is_none() {
        empechements.push(RefusComptabilisation::AccountMissing);
    }
    let propose =
        defaut.filter(|d| raison_du_compte_d_arrondi(comptes.get(d), s, &mouvement).is_none());
    let r = match choix.rounding_account_id {
        Some(recu) => match raison_du_compte_d_arrondi(comptes.get(&recu), s, &mouvement) {
            None => Some(recu),
            Some(reason) => {
                empechements.push(RefusComptabilisation::RoundingAccountInvalid {
                    account_id: recu,
                    reason,
                });
                None
            }
        },
        None => propose,
    };

    // La cible et le delta.
    let comptes_sans_role_tva: BTreeSet<i64> = mouvement
        .keys()
        .filter(|a| {
            !comptes
                .get(a)
                .and_then(|c| c.role)
                .is_some_and(|r| r.is_vat_account())
        })
        .copied()
        .collect();
    let mut avertissements: Vec<Constat> = Vec::new();
    let table = match s {
        None => BTreeMap::new(),
        Some(s) => {
            let entree = EntreeCible {
                method: i.method,
                mouvement: mouvement.clone(),
                compte_de_decompte: s,
                compte_d_arrondi: r,
                payable: i.totals.payable,
                payable_rounded: i.totals.payable_rounded,
                comptes_sans_role_tva,
            };
            match vat_settlement::cible(&entree) {
                Ok(c) => {
                    for a in &c.avertissements {
                        avertissements.push(constat_du_calcul(a, &comptes));
                    }
                    vat_settlement::delta(&c.table, &deja)
                }
                Err(RefusEcritureDeDecompte::CompteDArrondiManquant) => {
                    if !empechements
                        .iter()
                        .any(|e| matches!(e, RefusComptabilisation::RoundingAccountInvalid { .. }))
                    {
                        empechements.push(RefusComptabilisation::RoundingAccountMissing);
                    }
                    BTreeMap::new()
                }
                Err(RefusEcritureDeDecompte::MethodeNonServie { method }) => {
                    return Err(RefusComptabilisation::MethodNotServed {
                        method: method.as_str(),
                    }
                    .into());
                }
                Err(RefusEcritureDeDecompte::Invariant(m)) => return Err(AppError::Internal(m)),
            }
        }
    };

    // La date (AC-9) : la fin de la période, déplacée au besoin.
    let comptes_de_l_ecriture: Vec<i64> = table.keys().copied().collect();
    let contraintes = vat_returns::settlement_date_constraints_on(
        conn,
        company_id,
        &comptes_de_l_ecriture,
        lecture,
    )
    .await?;
    let date_proposee = vat_settlement::date_proposee(v.period_end, &contraintes);
    let date = choix.date.or(date_proposee.map(|p| p.date));
    let date_moved = date_proposee
        .and_then(|p| p.deplacee)
        .map(|m| date_deplacee(m, &comptes));
    if choix.date.is_none()
        && let Some(m) = &date_moved
    {
        avertissements.insert(
            0,
            avertissement(
                "VAT_SETTLEMENT_DATE_MOVED",
                "vat-settlement-warning-date-moved",
                "La fin de la période est close, verrouillée ou gelée : l’écriture est proposée à la première date libre.",
                serde_json::to_value(m).unwrap_or_default(),
            ),
        );
    }
    if let Some(d) = choix.date
        && (d < v.period_start || d > v.period_end)
    {
        avertissements.insert(
            0,
            avertissement(
                "VAT_SETTLEMENT_DATE_OUTSIDE_PERIOD",
                "vat-settlement-warning-date-outside-period",
                "La date choisie est hors de la période du décompte.",
                serde_json::json!({
                    "date": d.to_string(),
                    "periodFrom": v.period_start.to_string(),
                    "periodTill": v.period_end.to_string(),
                }),
            ),
        );
    }
    if date.is_none() {
        empechements.push(RefusComptabilisation::DateUnavailable);
    }
    let rien = s.is_some() && table.is_empty() && !empechements_de_compte(&empechements);
    if rien {
        empechements.push(RefusComptabilisation::NothingToPost);
    }

    // Les avertissements des autres versions.
    if kind == VatReturnKind::Correction
        && let Some(sid) = v.supersedes_id
        && versions
            .iter()
            .any(|x| x.id == sid && x.settlement_entry_id.is_none())
        && precedentes.is_empty()
    {
        let remplacee = versions.iter().find(|x| x.id == sid);
        avertissements.push(avertissement(
            "VAT_SETTLEMENT_PREVIOUS_NOT_SETTLED",
            "vat-settlement-warning-previous-not-settled",
            "La version remplacée n’a jamais été comptabilisée : cette écriture porte tout le décompte.",
            serde_json::json!({
                "returnId": sid,
                "revision": remplacee.map(|x| x.revision),
            }),
        ));
    }
    if kind == VatReturnKind::Correction
        && let Some((annuelle, lignes_annuelles)) =
            vat_returns::settled_annual_of_year_on(conn, company_id, v.year).await?
    {
        let de_la_periode: Vec<LigneInstantanee> = lignes_annuelles
            .iter()
            .map(|l| l.ligne())
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .filter(|l| v.period_start <= l.entry_date && l.entry_date <= v.period_end)
            .collect();
        let declare: Decimal = vat_settlement::mouvement_declare_par_compte(&de_la_periode)
            .values()
            .copied()
            .sum();
        avertissements.push(avertissement(
            "VAT_SETTLEMENT_AFTER_ANNUAL",
            "vat-settlement-warning-after-annual",
            "La concordance annuelle de cette année est comptabilisée et a déclaré une différence pour cette période : vérifiez qu’elle n’est pas comptée deux fois.",
            serde_json::json!({
                "annualReturnId": annuelle.id,
                "declaredDelta": declare.normalize().to_string(),
            }),
        ));
    }

    // Les lignes, leurs genres et leurs totaux.
    let s_id = s.unwrap_or(0);
    let lignes_vue: Vec<LigneVue> = vat_settlement::lignes_d_ecriture(&table, r, s_id)
        .into_iter()
        .map(|l| {
            let genre = if Some(l.account_id) == s {
                "settlement"
            } else if Some(l.account_id) == r {
                "rounding"
            } else if mouvement.contains_key(&l.account_id) {
                "vat"
            } else {
                "previous"
            };
            let c = comptes.get(&l.account_id);
            LigneVue {
                account_id: l.account_id,
                account_number: c.map(|c| c.number.clone()).unwrap_or_default(),
                account_name: c.map(|c| c.name.clone()).unwrap_or_default(),
                kind: genre,
                debit: l.debit,
                credit: l.credit,
            }
        })
        .collect();
    let totaux = Totaux {
        debit: lignes_vue.iter().map(|l| l.debit).sum(),
        credit: lignes_vue.iter().map(|l| l.credit).sum(),
    };
    let fingerprint = empreinte(date, &lignes_vue);
    let vue = Proposition {
        date,
        default_date: date_proposee.map(|p| p.date),
        date_moved,
        period_from: v.period_start,
        period_till: v.period_end,
        label: vat_settlement::libelle(
            kind,
            v.period_start,
            v.period_end,
            i32::from(v.year),
            v.revision,
        ),
        basis: basis(kind),
        previous_entries: precedentes
            .iter()
            .map(|p| EcritureAnterieure {
                entry_id: p.entry_id,
                entry_number: p.entry_number,
                entry_date: p.entry_date,
                return_id: p.return_id,
                revision: p.revision,
            })
            .collect(),
        lines: lignes_vue,
        totals: totaux,
        settlement_amount: s
            .map(|s| vat_settlement::montant_du_decompte(&table, s))
            .unwrap_or(Decimal::ZERO),
        rounding: (!arrondi.is_zero()).then_some(ArrondiVue {
            amount: arrondi,
            account_id: r,
            proposed_account_id: propose,
        }),
        nothing_to_post: rien,
        fingerprint,
        warnings: avertissements,
        blockers: empechements.iter().map(|e| e.constat()).collect(),
    };
    Ok(Calcul {
        vue,
        table,
        compte_de_decompte: s,
        compte_d_arrondi: r,
        empechements,
        date_proposee,
        precedentes,
        arrondi,
    })
}

/// Un empêchement de compte empêche de calculer la cible : « rien à passer »
/// n'y a pas de sens.
fn empechements_de_compte(e: &[RefusComptabilisation]) -> bool {
    e.iter().any(|x| {
        matches!(
            x,
            RefusComptabilisation::AccountMissing
                | RefusComptabilisation::RoundingAccountInvalid { .. }
                | RefusComptabilisation::RoundingAccountMissing
        )
    })
}

/// Le constat d'un avertissement du calcul pur.
fn constat_du_calcul(
    a: &AvertissementDecompte,
    comptes: &BTreeMap<i64, CompteDuDecompte>,
) -> Constat {
    match a {
        AvertissementDecompte::LignesEcartees {
            lines_total,
            payable,
        } => avertissement(
            a.code(),
            "vat-settlement-warning-lines-mismatch",
            "Les lignes déclarées ne retombent pas sur le montant calculé : le solde du compte de décompte différera de ce montant.",
            serde_json::json!({
                "linesTotal": lines_total.normalize().to_string(),
                "payable": payable.normalize().to_string(),
            }),
        ),
        AvertissementDecompte::CompteSansRoleTva { account_id } => avertissement(
            a.code(),
            "vat-settlement-warning-non-vat-account",
            "Une ligne de TVA déclarée porte sur un compte sans rôle de TVA : l’écriture la solde quand même sur ce compte.",
            serde_json::json!({
                "accountId": account_id,
                "accountNumber": comptes.get(account_id).map(|c| c.number.clone()),
            }),
        ),
    }
}

/// Le refus de date d'un `POST` sans date reçue (AC-14) : la date proposée
/// recalculée sous verrou doit être celle qui a servi à verrouiller l'exercice
/// (`avant`, calculée sur le pool). Rend `None` si elle tient, l'empêchement
/// sinon : aucune date → `DateUnavailable` ; une autre date → la proposition a
/// changé.
pub fn controle_de_date(
    date_recue: Option<NaiveDate>,
    avant: Option<NaiveDate>,
    sous_verrou: Option<NaiveDate>,
) -> Option<DateRefusee> {
    if date_recue.is_some() {
        return None;
    }
    match (avant, sous_verrou) {
        (_, None) => Some(DateRefusee::Indisponible),
        (a, Some(d)) if a != Some(d) => Some(DateRefusee::Changee),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// La lecture (`GET`) et ce que les gestes lisent avant leurs verrous
// ---------------------------------------------------------------------------

/// Une écriture désignée : identifiant, numéro, date.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EcritureVue {
    pub id: i64,
    pub number: i64,
    pub date: NaiveDate,
}

/// Un décompte comptabilisé (AC-11).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Comptabilise {
    pub entry: EcritureVue,
    pub cancellable: bool,
    pub cancel_blocked_by: Option<&'static str>,
}

/// La réponse de `GET /api/v1/vat-returns/{id}/settlement` (AC-11).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VueComptabilisation {
    pub vat_return_id: i64,
    pub version: i32,
    /// `proposed` ou `settled`.
    pub state: &'static str,
    pub proposal: Option<Proposition>,
    pub settled: Option<Comptabilise>,
}

/// Ce qui empêche d'annuler la comptabilisation de `v` — le paiement
/// rapproché, puis une version plus récente de la période comptabilisée
/// (AC-13). **Une** règle, lue par le `GET` (`cancelBlockedBy`) et par le
/// `DELETE` sous verrou.
pub fn blocage_d_annulation(
    v: &VatReturnRecord,
    versions: &[VatReturnRecord],
) -> Option<RefusComptabilisation> {
    if let Some(p) = v.payment_entry_id {
        return Some(RefusComptabilisation::Paid {
            payment_entry_id: p,
        });
    }
    versions
        .iter()
        .filter(|x| x.id != v.id && x.revision > v.revision && x.settlement_entry_id.is_some())
        .max_by_key(|x| x.revision)
        .map(|x| RefusComptabilisation::LaterVersionSettled {
            return_id: x.id,
            revision: x.revision,
        })
}

/// L'écriture de décompte d'un décompte comptabilisé, lue sur `conn`.
pub async fn ecriture_de(
    conn: &mut MySqlConnection,
    company_id: i64,
    v: &VatReturnRecord,
) -> Result<Option<EcritureVue>, AppError> {
    let (_, passees) =
        vat_returns::settled_postings_on(conn, company_id, std::slice::from_ref(v)).await?;
    Ok(passees.first().map(|p| EcritureVue {
        id: p.entry_id,
        number: p.entry_number,
        date: p.entry_date,
    }))
}

/// Les versions de la période de `v`, lues sur `conn` (sans verrou).
async fn versions_de_la_periode(
    conn: &mut MySqlConnection,
    company_id: i64,
    v: &VatReturnRecord,
) -> Result<Vec<VatReturnRecord>, AppError> {
    Ok(
        vat_returns::list_by_year_on(conn, company_id, i32::from(v.year))
            .await?
            .into_iter()
            .filter(|x| x.period == v.period)
            .collect(),
    )
}

/// `GET /api/v1/vat-returns/{id}/settlement` (AC-11) : lecture sur une
/// transaction de lecture, sans verrou ni trace. Ordre : `404` (autre société
/// comprise) ; comptabilisé → `settled`, quel que soit le statut ; statut
/// autre que `filed` → `409 VAT_RETURN_NOT_FILED` ; méthode non servie →
/// `409` ; sinon `proposed`.
pub async fn vue_du_decompte(
    acces: &crate::services::acces::ContexteAcces,
    lecture: &crate::services::poignees::Lecture,
    id: i64,
    choix: Choix,
) -> Result<VueComptabilisation, AppError> {
    acces.exiger(crate::services::depots_tva::EXIGENCE_LIRE_DEPOT)?;
    let company_id = acces.company_id();
    // Le `404` sur le pool ; l'année et la période d'un décompte ne changent
    // jamais.
    let v0 = vat_returns::find_by_id(lecture.pool(), company_id, id)
        .await?
        .ok_or(AppError::VatReturnNotFound { vat_return_id: id })?;
    // Une transaction de lecture : le décompte et les faits de la proposition
    // se lisent sur un seul instantané — revue de code P1 (L5) : le décompte
    // est relu parmi les versions de la période, dans la transaction, pour que
    // `cancelBlockedBy` ne mêle pas deux instantanés.
    let mut tx = lecture
        .pool()
        .begin()
        .await
        .map_err(kesh_db::errors::map_db_error)?;
    let versions = versions_de_la_periode(&mut tx, company_id, &v0).await?;
    let v = versions
        .iter()
        .find(|x| x.id == id)
        .cloned()
        .ok_or(AppError::VatReturnNotFound { vat_return_id: id })?;
    if v.settlement_entry_id.is_some() {
        let entry = ecriture_de(&mut tx, company_id, &v).await?.ok_or_else(|| {
            AppError::Internal(format!("vat_returns {id} : écriture introuvable"))
        })?;
        let blocage = blocage_d_annulation(&v, &versions);
        return Ok(VueComptabilisation {
            vat_return_id: v.id,
            version: v.version,
            state: "settled",
            proposal: None,
            settled: Some(Comptabilise {
                entry,
                cancellable: blocage.is_none(),
                cancel_blocked_by: blocage.map(|b| b.code()),
            }),
        });
    }
    controler_l_etat(&v)?;
    let calcul = proposition_in(
        &mut tx,
        company_id,
        &v,
        &versions,
        choix,
        LectureDb::Conseil,
    )
    .await?;
    Ok(VueComptabilisation {
        vat_return_id: v.id,
        version: v.version,
        state: "proposed",
        proposal: Some(calcul.vue),
        settled: None,
    })
}

/// Un décompte non comptabilisé se comptabilise s'il est `filed` et de
/// méthode servie (`409 VAT_RETURN_NOT_FILED`, puis `409
/// VAT_SETTLEMENT_METHOD_NOT_SERVED`).
pub fn controler_l_etat(v: &VatReturnRecord) -> Result<(), AppError> {
    let status = v.status()?;
    if status != kesh_core::accounting::vat_returns::VatReturnStatus::Filed {
        return Err(AppError::VatReturnNotFiled {
            vat_return_id: v.id,
            status: status.as_str(),
            route: crate::errors::RouteNonDepose::Comptabilisation,
        });
    }
    controler_methode(v)
}

/// La date de l'écriture **avant** les verrous (AC-14) : la date proposée,
/// calculée sur le pool (sans verrou), pour un décompte qui se comptabilise
/// en l'état ; `None` sinon (le refus, certain, se rend sous verrou).
pub async fn date_avant_les_verrous(
    lecture: &crate::services::poignees::Lecture,
    company_id: i64,
    v: &VatReturnRecord,
    choix: Choix,
) -> Result<Option<NaiveDate>, AppError> {
    if v.settlement_entry_id.is_some() || controler_l_etat(v).is_err() {
        return Ok(None);
    }
    let mut conn = lecture
        .pool()
        .acquire()
        .await
        .map_err(kesh_db::errors::map_db_error)?;
    let versions = versions_de_la_periode(&mut conn, company_id, v).await?;
    let calcul = proposition_in(
        &mut conn,
        company_id,
        v,
        &versions,
        choix,
        LectureDb::Conseil,
    )
    .await?;
    Ok(calcul.date_proposee.map(|p| p.date))
}

/// La date de l'écriture de décompte d'un décompte, lue sur le pool avant les
/// verrous de l'annulation (AC-14) ; `None` si non comptabilisé.
pub async fn date_de_l_ecriture_avant_les_verrous(
    lecture: &crate::services::poignees::Lecture,
    company_id: i64,
    v: &VatReturnRecord,
) -> Result<Option<NaiveDate>, AppError> {
    if v.settlement_entry_id.is_none() {
        return Ok(None);
    }
    let mut conn = lecture
        .pool()
        .acquire()
        .await
        .map_err(kesh_db::errors::map_db_error)?;
    Ok(ecriture_de(&mut conn, company_id, v).await?.map(|e| e.date))
}

/// Ce que [`controle_de_date`] refuse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateRefusee {
    Indisponible,
    Changee,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2025, 4, j).unwrap()
    }

    #[test]
    fn controle_de_date_sous_verrou() {
        // Date reçue : jamais refusée ici (la création la juge).
        assert_eq!(controle_de_date(Some(d(1)), None, None), None);
        // Même date avant et sous verrou : tenue.
        assert_eq!(controle_de_date(None, Some(d(1)), Some(d(1))), None);
        // Un verrou posé entre-temps : la proposition a changé.
        assert_eq!(
            controle_de_date(None, Some(d(1)), Some(d(2))),
            Some(DateRefusee::Changee)
        );
        // Aucune date avant, une date proposable sous verrou : changée.
        assert_eq!(
            controle_de_date(None, None, Some(d(2))),
            Some(DateRefusee::Changee)
        );
        // Aucune date proposable : indisponible.
        assert_eq!(
            controle_de_date(None, None, None),
            Some(DateRefusee::Indisponible)
        );
        assert_eq!(
            controle_de_date(None, Some(d(1)), None),
            Some(DateRefusee::Indisponible)
        );
    }

    #[test]
    fn empreinte_independante_de_l_ordre_et_de_l_echelle() {
        let l = |a: i64, debit: Decimal, credit: Decimal| LigneVue {
            account_id: a,
            account_number: String::new(),
            account_name: String::new(),
            kind: "vat",
            debit,
            credit,
        };
        let a = vec![
            l(1, Decimal::new(8100, 2), Decimal::ZERO),
            l(2, Decimal::ZERO, Decimal::new(81, 0)),
        ];
        let b = vec![
            l(2, Decimal::ZERO, Decimal::new(810000, 4)),
            l(1, Decimal::new(81, 0), Decimal::ZERO),
        ];
        assert_eq!(empreinte(Some(d(1)), &a), empreinte(Some(d(1)), &b));
        assert_ne!(empreinte(Some(d(1)), &a), empreinte(Some(d(2)), &a));
    }
}
