//! Repository `vat_concordance` — la lecture du membre « grand livre » de la
//! concordance de la TVA (Story 83-3a, #392, TVA-3 de la conception).
//!
//! Ce module **lit** ; le calcul est celui, pur, de
//! `kesh_core::accounting::vat_concordance::concorder`. Il rend :
//!
//! - [`lignes_de_concordance`] : **une** requête, propre, qui ne partage aucun
//!   filtre avec celle du formulaire (C-3-2 : relire les lignes du formulaire
//!   referait #392), réunion de deux clauses sur les écritures de la société
//!   datées de la période (bornes incluses) — (i) **toutes** les lignes des
//!   comptes de rôle `VatPayable` ou `VatRecoverable`, codées ou non, quels que
//!   soient leur code, leur rôle de ligne et leur journal, comptes archivés
//!   compris ; (ii) les lignes d'un code **suisse** de rôle `base` ou `tax`
//!   posées sur tout autre compte. Les rôles, la juridiction et les rôles de
//!   ligne sont **liés** depuis leurs constantes, jamais écrits dans le SQL.
//!   Aucun filtre `vat_codes.active` ; aucune jointure à une table de document ;
//! - [`comptes_designes_et_roles`] : les comptes désignés pour la TVA due et
//!   l'impôt préalable (`company_invoice_settings`) et le compte **actif** de
//!   chaque rôle (AC-7).
//!
//! **Une seule connexion** : le service (`kesh-api`, `services/concordance_tva`)
//! passe la connexion de son instantané de lecture à chaque lecture.

use chrono::NaiveDate;
use kesh_core::accounting::balance::Journal;
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_concordance::{ComptesDesignes, LigneDeConcordance, TvaDeLaLigne};
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::chart_of_accounts::{AccountRole, AccountType};
use rust_decimal::Decimal;
use sqlx::MySql;

use crate::errors::{DbError, map_db_error};

/// Les rôles de compte lus en entier par la clause (i).
pub const ROLES_LUS: [AccountRole; 2] = [AccountRole::VatPayable, AccountRole::VatRecoverable];

/// La juridiction des lignes lues hors des comptes de rôle (clause (ii)).
pub const JURIDICTION_DE_LA_CONCORDANCE: Juridiction = Juridiction::CH;

/// Les lignes du membre « grand livre » d'une société, écritures datées de `du`
/// à `au` (bornes incluses), triées par date, numéro d'écriture, écriture et
/// rang (deux exercices peuvent partager une période).
///
/// Une valeur illisible (journal, type ou rôle de compte, juridiction, rôle de
/// ligne ; groupe ou rôle absent d'une ligne codée) est un
/// [`DbError::Invariant`], jamais une ligne ignorée.
pub async fn lignes_de_concordance<'e, E>(
    executor: E,
    company_id: i64,
    du: NaiveDate,
    au: NaiveDate,
) -> Result<Vec<LigneDeConcordance>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let rows = sqlx::query_as::<_, LigneBrute>(
        "SELECT l.id AS line_id, l.entry_id, e.entry_number, e.entry_date, e.journal, \
                e.description, l.line_order, l.account_id, a.number AS account_number, \
                a.name AS account_name, a.account_type, a.role AS account_role, \
                l.debit, l.credit, l.vat_code_id, c.code AS vat_code, \
                c.jurisdiction AS vat_jurisdiction, l.vat_role, l.vat_group, l.vat_base_amount \
         FROM journal_entry_lines l \
         JOIN journal_entries e ON e.id = l.entry_id \
         JOIN accounts a ON a.id = l.account_id AND a.company_id = e.company_id \
         LEFT JOIN vat_codes c ON c.id = l.vat_code_id AND c.company_id = e.company_id \
         WHERE e.company_id = ? AND e.entry_date BETWEEN ? AND ? \
           AND (a.role IN (?, ?) \
                OR (l.vat_code_id IS NOT NULL AND c.jurisdiction = ? AND l.vat_role IN (?, ?))) \
         ORDER BY e.entry_date, e.entry_number, l.entry_id, l.line_order",
    )
    .bind(company_id)
    .bind(du)
    .bind(au)
    .bind(ROLES_LUS[0].as_str())
    .bind(ROLES_LUS[1].as_str())
    .bind(JURIDICTION_DE_LA_CONCORDANCE.as_str())
    .bind(VatLineRole::Base.as_str())
    .bind(VatLineRole::Tax.as_str())
    .fetch_all(executor)
    .await
    .map_err(map_db_error)?;
    rows.into_iter().map(LigneBrute::lue).collect()
}

/// Une ligne telle que la requête la rend, avant la lecture des énumérations.
#[derive(sqlx::FromRow)]
struct LigneBrute {
    line_id: i64,
    entry_id: i64,
    entry_number: i64,
    entry_date: NaiveDate,
    journal: String,
    description: String,
    line_order: i32,
    account_id: i64,
    account_number: String,
    account_name: String,
    account_type: String,
    account_role: Option<String>,
    debit: Decimal,
    credit: Decimal,
    vat_code_id: Option<i64>,
    vat_code: Option<String>,
    vat_jurisdiction: Option<String>,
    vat_role: Option<String>,
    vat_group: Option<i16>,
    vat_base_amount: Option<Decimal>,
}

impl LigneBrute {
    /// Les énumérations en types de `kesh-core` ; une valeur illisible est un
    /// invariant rompu (la base les contraint).
    fn lue(self) -> Result<LigneDeConcordance, DbError> {
        let invariant = |quoi: &str| {
            DbError::Invariant(format!(
                "journal_entry_lines {} : {quoi} absent d'une ligne codée",
                self.line_id
            ))
        };
        let vat = match self.vat_code_id {
            None => None,
            Some(code_id) => Some(TvaDeLaLigne {
                code_id,
                code: self.vat_code.clone(),
                jurisdiction: self
                    .vat_jurisdiction
                    .as_deref()
                    .map(str::parse::<Juridiction>)
                    .transpose()
                    .map_err(DbError::Invariant)?,
                role: self
                    .vat_role
                    .as_deref()
                    .ok_or_else(|| invariant("rôle TVA"))?
                    .parse::<VatLineRole>()
                    .map_err(DbError::Invariant)?,
                group: self.vat_group.ok_or_else(|| invariant("groupe TVA"))?,
                base_amount: self.vat_base_amount,
            }),
        };
        Ok(LigneDeConcordance {
            line_id: self.line_id,
            entry_id: self.entry_id,
            entry_number: self.entry_number,
            entry_date: self.entry_date,
            journal: self
                .journal
                .parse::<Journal>()
                .map_err(DbError::Invariant)?,
            description: self.description,
            line_order: self.line_order,
            account_id: self.account_id,
            account_number: self.account_number,
            account_name: self.account_name,
            account_type: self
                .account_type
                .parse::<AccountType>()
                .map_err(DbError::Invariant)?,
            account_role: self
                .account_role
                .as_deref()
                .map(str::parse::<AccountRole>)
                .transpose()
                .map_err(DbError::Invariant)?,
            debit: self.debit,
            credit: self.credit,
            vat,
            decompte: None,
        })
    }
}

/// Les comptes désignés pour la TVA (`company_invoice_settings`, `None` sans
/// ligne de réglages) et, pour chaque rôle, le compte **actif** qui le porte
/// (un compte archivé garde son rôle sans le tenir : la colonne
/// `singleton_role` ne voit que les actifs).
pub async fn comptes_designes_et_roles<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<ComptesDesignes, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let (designe_tva_due, designe_impot_prealable, role_tva_due, role_impot_prealable): (
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<i64>,
    ) = sqlx::query_as(
        "SELECT s.default_vat_payable_account_id, s.default_vat_recoverable_account_id, \
                (SELECT MIN(a.id) FROM accounts a \
                  WHERE a.company_id = ? AND a.role = ? AND a.active = TRUE), \
                (SELECT MIN(a.id) FROM accounts a \
                  WHERE a.company_id = ? AND a.role = ? AND a.active = TRUE) \
         FROM (SELECT 1 AS un) AS x \
         LEFT JOIN company_invoice_settings s ON s.company_id = ?",
    )
    .bind(company_id)
    .bind(AccountRole::VatPayable.as_str())
    .bind(company_id)
    .bind(AccountRole::VatRecoverable.as_str())
    .bind(company_id)
    .fetch_one(executor)
    .await
    .map_err(map_db_error)?;
    Ok(ComptesDesignes {
        designe_tva_due,
        designe_impot_prealable,
        role_tva_due,
        role_impot_prealable,
    })
}
