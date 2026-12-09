//! Le résumé d'un compte à une date — les chiffres de la bulle d'information
//! « i » (Story 74-4a).
//!
//! # Ce qu'il rend
//!
//! Pour un compte et une date : l'**exercice en cours** à cette date (le dernier
//! commencé au plus tard ce jour-là, [`fiscal_year_current_at`]), le **solde
//! d'ouverture** au premier jour de cet exercice, le **solde à la date**, le
//! nombre de mouvements de la période et les **cinq derniers**, du plus récent au
//! plus ancien. Sans exercice commencé à la date, la période commence à la date
//! elle-même.
//!
//! # Une seule règle
//!
//! Tout passe par les aides du grand livre ([`crate::general_ledger`]) : même
//! ouverture ([`opening_balance`], règle [`crate::opening::opening_from`]), mêmes
//! lignes et même ordre ([`fetch_last_lines`], l'ordre du grand livre pris à
//! rebours), mêmes totaux ([`fetch_totals`]). La bulle et le grand livre de la
//! même période donnent donc les mêmes chiffres. Aucune requête n'est recopiée
//! ici.
//!
//! # Coût
//!
//! Six requêtes courtes : le compte, l'exercice (deux), l'ouverture, les totaux,
//! les cinq lignes (ordre inverse, `LIMIT 5` sans `OFFSET` : les lignes de la
//! période sont lues, mais le tri est borné à cinq — Story 74-6). Aucune
//! n'écrit. La liste des mouvements ne dépend pas du nombre lu par les totaux.

use chrono::NaiveDate;
use kesh_db::entities::AccountType;
use kesh_db::repositories::fiscal_years;
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::MySqlPool;

use crate::errors::ReportError;
use crate::general_ledger::{
    LedgerPeriod, fetch_last_lines, fetch_totals, fiscal_year_current_at, opening_balance,
    select_accounts,
};
use crate::opening::{is_debit_natured, signed};

/// Nombre de mouvements rendus par le résumé.
pub const LAST_MOVEMENTS: i64 = 5;

/// L'exercice de la période du résumé.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryFiscalYear {
    pub id: i64,
    pub name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

/// Un mouvement du compte (une ligne d'écriture), vu depuis le compte.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryMovement {
    pub line_id: i64,
    pub entry_id: i64,
    pub entry_date: NaiveDate,
    /// ⚠️ Unique **par exercice** seulement.
    pub entry_number: i64,
    pub fiscal_year_name: String,
    /// Libellé de l'**écriture** : les lignes n'en portent pas.
    pub description: String,
    pub debit: Decimal,
    pub credit: Decimal,
    /// `signed(type, débit, crédit)` : positif quand le mouvement augmente le
    /// solde du côté naturel du compte, comme [`AccountSummary::balance`].
    pub amount: Decimal,
}

/// Le résumé d'un compte à une date.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountSummary {
    pub account_id: i64,
    pub number: String,
    pub name: String,
    pub account_type: AccountType,
    pub active: bool,
    /// La date du résumé (fin de la période).
    pub date: NaiveDate,
    /// L'exercice en cours à la date ; `None` si aucun n'a commencé.
    pub fiscal_year: Option<SummaryFiscalYear>,
    /// Premier jour de la période : celui de l'exercice, ou la date.
    pub from: NaiveDate,
    /// Côté naturel du compte (`debit` ou `credit`).
    pub balance_side: &'static str,
    /// Solde d'ouverture au premier jour de la période, signé du côté naturel.
    pub opening: Decimal,
    /// Solde à la date : ouverture plus mouvements de la période.
    pub balance: Decimal,
    /// Nombre de mouvements de la période.
    pub movement_count: i64,
    /// Les cinq derniers mouvements de la période, du plus récent au plus ancien.
    pub last_movements: Vec<SummaryMovement>,
    /// Devise du compte ; `None` pour un compte en devise principale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Ouverture en devise (compte en devise seulement).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening_currency: Option<Decimal>,
    /// Solde à la date en devise (compte en devise seulement).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_currency: Option<Decimal>,
}

/// Le résumé du compte `account_id` de la société à la date `date` ; `None` si
/// le compte n'existe pas dans cette société.
pub async fn generate(
    pool: &MySqlPool,
    company_id: i64,
    account_id: i64,
    date: NaiveDate,
) -> Result<Option<AccountSummary>, ReportError> {
    let Some(acc) = select_accounts(pool, company_id, Some(&[account_id]))
        .await?
        .into_iter()
        .next()
    else {
        return Ok(None);
    };

    let trouve = fiscal_year_current_at(pool, company_id, date).await?;
    let fiscal_year = match trouve {
        Some(e) => fiscal_years::find_by_id_in_company(pool, company_id, e.id)
            .await
            .map_err(ReportError::Db)?
            .map(|fy| SummaryFiscalYear {
                id: fy.id,
                name: fy.name,
                start_date: fy.start_date,
                end_date: fy.end_date,
            }),
        None => None,
    };
    // Un exercice relu absent (supprimé entre les deux lectures) vaut « aucun
    // exercice » : `fiscalYear` et `from` restent cohérents.
    let exercice = trouve.filter(|_| fiscal_year.is_some());
    let from = exercice.map_or(date, |e| e.start);
    let period = LedgerPeriod::new(from, date)?;

    let (opening, opening_fx) = opening_balance(
        pool,
        company_id,
        acc.account_id,
        acc.account_type,
        from,
        exercice,
    )
    .await?;
    // La période tient dans un seul exercice : la clôture est l'ouverture plus
    // les mouvements (règle du grand livre hors franchissement d'exercice).
    let totaux = fetch_totals(
        pool,
        company_id,
        acc.account_id,
        &period,
        exercice.map(|e| e.id),
    )
    .await?;
    let balance = opening + signed(acc.account_type, totaux.debit, totaux.credit);

    // Du plus récent au plus ancien, tels que rendus (Story 74-6, D1).
    let last_movements: Vec<SummaryMovement> =
        fetch_last_lines(pool, company_id, acc.account_id, &period, LAST_MOVEMENTS)
            .await?
            .into_iter()
            .map(|r| SummaryMovement {
                amount: signed(acc.account_type, r.debit, r.credit),
                line_id: r.line_id,
                entry_id: r.entry_id,
                entry_date: r.entry_date,
                entry_number: r.entry_number,
                fiscal_year_name: r.fiscal_year_name,
                description: r.description,
                debit: r.debit,
                credit: r.credit,
            })
            .collect();

    let en_devise = acc.currency.is_some();
    let opening_currency = en_devise.then_some(opening_fx);
    let balance_currency =
        opening_currency.map(|o| o + signed(acc.account_type, totaux.debit_fx, totaux.credit_fx));

    Ok(Some(AccountSummary {
        account_id: acc.account_id,
        number: acc.number,
        name: acc.name,
        account_type: acc.account_type,
        active: acc.active,
        date,
        fiscal_year,
        from,
        balance_side: if is_debit_natured(acc.account_type) {
            "debit"
        } else {
            "credit"
        },
        opening,
        balance,
        movement_count: totaux.count,
        last_movements,
        currency: acc.currency,
        opening_currency,
        balance_currency,
    }))
}
