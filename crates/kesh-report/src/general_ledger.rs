//! Grand livre — l'extrait d'un compte : ce qui a fait son solde, ligne à ligne.
//!
//! # Pourquoi ce rapport ne ressemble pas aux autres
//!
//! C'est le **premier rapport de Kesh qui franchit la borne d'exercice**, et c'est
//! délibéré : le bilan est cumulatif depuis l'origine, donc un grand livre borné
//! par exercice ne concorderait pas avec lui. Il n'utilise donc **pas**
//! [`crate::period::ReportPeriod`], qui exige un `fiscal_year_id` et refuse toute
//! borne hors exercice, mais [`LedgerPeriod`].
//!
//! # La règle du solde d'ouverture — le cœur du module
//!
//! Elle vit dans [`crate::opening`], **partagée avec la balance des comptes**
//! (Story 25-5-b) : une seule règle, que les deux rapports appliquent.
//!
//! Elle **diffère selon le type de compte**, et c'est ce qu'un lecteur pressé
//! prendra de travers :
//!
//! - `Asset` / `Liability` : cumul sur `entry_date < from`, **tous exercices
//!   confondus**, sans borne basse — même patron que
//!   [`crate::balance_sheet::generate`].
//! - `Revenue` / `Expense` : cumul depuis le **début de l'exercice contenant
//!   `from`** seulement. Si `from` est le premier jour d'un exercice, l'ouverture
//!   vaut 0.
//!
//! Un compte de bilan reporte son solde d'un exercice à l'autre ; un compte de
//! résultat est soldé au bouclement et repart de zéro. Cumuler un compte de
//! produits depuis l'origine donnerait un nombre qui ne correspond à **rien** —
//! ni au compte de résultat, ni à la balance, ni au bilan.
//!
//! ⚠️ **Kesh ne passe aucune écriture de clôture** : cette remise à zéro n'existe
//! que comme borne basse du `SUM`. Elle est **entièrement à la charge de ce
//! module**, et son échec serait **muet** — une ouverture mal bornée garderait
//! l'identité de la section (`closing = opening + mouvements` sur une période
//! d'un seul exercice ; la même, moins le solde des ruptures, quand la période
//! franchit une fin d'exercice — cf. ci-dessous), les totaux s'additionneraient,
//! le rapport serait intérieurement cohérent et extérieurement faux. C'est
//! pourquoi les tests de concordance appellent réellement
//! `generate_balance_sheet`, `generate_trial_balance` et
//! `generate_income_statement`.
//!
//! # Le solde de clôture et les fins d'exercice franchies
//!
//! Sur un compte de résultat, le solde progressif **repart de zéro** à chaque
//! fin d'exercice que la période franchit, et une rupture le dit
//! ([`FiscalYearBreak`]). Deux conséquences, que ce module tient ensemble :
//!
//! - l'exercice courant **avant la première ligne** est celui qui contient
//!   `from` : une première ligne d'un exercice postérieur pose une rupture qui
//!   clôt l'ouverture (#777) ;
//! - la **clôture** (`closing`) est le solde de l'exercice en cours à `to` —
//!   le dernier solde progressif, ruptures comprises, y compris une rupture
//!   franchie après la dernière ligne (#778). Elle ne vaut donc **pas**
//!   `opening + mouvements` quand la période franchit une fin d'exercice ; le
//!   cumul de la période reste dans `total_debit` et `total_credit`. Sur un
//!   compte de bilan, la chaîne est continue et rien ne change.
//!
//! # Deux pièges du schéma
//!
//! - `journal_entries.entry_number` est unique **par exercice** : il repart à 1.
//!   Le tri pose donc `fiscal_year_id` **avant** lui, sans quoi deux écritures de
//!   même date sur deux exercices s'entrelacent.
//! - `journal_entry_lines` **n'a aucun libellé** : il vient de l'écriture.
//!
//! # Limite connue
//!
//! Le signe est lu sur le `account_type` **courant** du compte. Retyper un compte
//! mouvementé re-signe donc silencieusement tout son historique — défaut
//! pré-existant, hors périmètre ici (issues #274 et #382).

use chrono::NaiveDate;
use kesh_db::entities::AccountType;
use kesh_db::repositories::account_balances::{Cote, somme_en_devise};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::MySqlPool;

use crate::errors::ReportError;
use crate::opening::{is_bilan, is_debit_natured, opening_from, signed};

/// Plafond de lignes rendues en une fois, aligné sur le patron du dépôt.
///
/// ⚠️ Il borne **l'écran**, jamais l'export. Un grand livre tronqué n'est pas
/// un grand livre : l'Olico exige qu'il soit produisible **en entier**, et c'est
/// l'export qui porte cette obligation. D'où [`LedgerOptions::limit`] à `None`,
/// qui ne pose aucune borne.
pub const MAX_LEDGER_LIMIT: i64 = 500;

/// Fenêtre du grand livre — **sans exercice**, contrairement à `ReportPeriod`.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LedgerPeriod {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

impl LedgerPeriod {
    /// Valide l'ordre des bornes. Aucune contrainte d'exercice : c'est le propre
    /// de ce rapport.
    pub fn new(from: NaiveDate, to: NaiveDate) -> Result<Self, ReportError> {
        if from > to {
            return Err(ReportError::PeriodInvalid {
                reason: format!("from ({from}) doit être ≤ to ({to})"),
            });
        }
        Ok(Self { from, to })
    }
}

/// Le grand livre : une section par compte.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneralLedger {
    pub period: LedgerPeriod,
    pub sections: Vec<LedgerSection>,
}

/// L'extrait d'un compte sur la période.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LedgerSection {
    pub account_id: i64,
    pub account_number: String,
    pub account_name: String,
    pub account_type: AccountType,
    /// `false` pour un compte archivé — il reste **inclus** s'il porte un solde.
    pub active: bool,
    /// Côté naturel du compte, pour l'affichage.
    pub balance_side: &'static str,
    pub opening: Decimal,
    pub lines: Vec<LedgerLine>,
    pub total_debit: Decimal,
    pub total_credit: Decimal,
    pub closing: Decimal,
    /// Vrai quand le solde de clôture est du côté contraire à la nature du
    /// compte — un compte de produits à solde débiteur, par exemple. C'est
    /// exactement l'anomalie que ce rapport doit rendre visible.
    pub unnatural_balance: bool,
    /// Ruptures d'exercice traversées, pour les comptes de résultat.
    pub fiscal_year_breaks: Vec<FiscalYearBreak>,
    /// Nombre total de lignes sur la période, **avant pagination**.
    pub line_count: i64,
    /// Story 56-1 (D11) — le décalage **appliqué** à la section : lignes de la
    /// période sautées avant la première ligne rendue (0 à l'export). Celui de
    /// la fenêtre autour d'une écriture, ou l'`offset` demandé.
    pub offset: i64,
    /// Devise du compte (`accounts.currency`, Story 37-4) ; `None` pour un
    /// compte en devise principale, qui n'a alors **aucun** champ en devise —
    /// ni dans la section, ni dans ses lignes, ni dans ses ruptures (AC-1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Solde d'ouverture en devise, signé comme [`Self::opening`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening_currency: Option<Decimal>,
    /// Total des mouvements au débit, en devise, sur toute la période.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_debit_currency: Option<Decimal>,
    /// Total des mouvements au crédit, en devise, sur toute la période.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_credit_currency: Option<Decimal>,
    /// Solde de clôture en devise, selon la règle de [`Self::closing`] (solde
    /// de l'exercice final pour un compte de résultat qui franchit un
    /// exercice).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closing_currency: Option<Decimal>,
}

/// Fin d'exercice traversée par la période, sur un compte de résultat : le solde
/// progressif y repart de zéro.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FiscalYearBreak {
    /// Date de la **première ligne du nouvel exercice**, avant laquelle la
    /// rupture se rend ; pour une rupture qu'aucune ligne de la période ne suit
    /// (« rupture finale »), **premier jour** de l'exercice en cours à `to`.
    pub date: NaiveDate,
    pub closing_fiscal_year_id: i64,
    pub closing_balance: Decimal,
    /// Solde en devise de l'exercice clos (compte en devise seulement).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closing_balance_currency: Option<Decimal>,
}

impl LedgerSection {
    /// La rupture d'exercice à rendre **avant** la ligne d'indice `idx`, s'il y
    /// en a une — règle commune au PDF et au CSV (l'écran l'applique en
    /// TypeScript, `GeneralLedgerView.svelte`).
    ///
    /// Une rupture précède la première ligne de son nouvel exercice, dont elle
    /// porte la date. Entre deux lignes, elle se reconnaît au **changement
    /// d'exercice** : c'est la rupture qui clôt l'exercice de la ligne
    /// précédente — jamais à la date seule. En tête de section, aucune ligne
    /// précédente ne dit quel exercice se clôt : c'est alors la rupture datée du
    /// jour de la ligne, qui clôt un autre exercice que le sien (#777 : la
    /// rupture entre l'exercice de `from` et la première ligne ; #775 : celle
    /// qui tombe à la frontière de deux pages).
    pub fn break_before(&self, idx: usize) -> Option<&FiscalYearBreak> {
        let cur = self.lines.get(idx)?;
        match idx.checked_sub(1).map(|p| self.lines[p].fiscal_year_id) {
            Some(prev) if prev == cur.fiscal_year_id => None,
            Some(prev) => self
                .fiscal_year_breaks
                .iter()
                .find(|b| b.closing_fiscal_year_id == prev),
            None => self.fiscal_year_breaks.iter().find(|b| {
                b.date == cur.entry_date && b.closing_fiscal_year_id != cur.fiscal_year_id
            }),
        }
    }

    /// Les ruptures qu'aucune ligne rendue ne suit : une fin d'exercice franchie
    /// après la dernière ligne de la période (#778). Elles se rendent après les
    /// lignes, avant les totaux — toutes, quand la section n'a aucune ligne.
    ///
    /// Ce sont, par construction, celles que [`Self::break_before`] ne place
    /// devant aucune ligne : chaque rupture est rendue **une fois**, aucune ne se
    /// perd. Un exercice ne se clôt qu'une fois par section, d'où la
    /// comparaison sur `closing_fiscal_year_id`.
    pub fn trailing_breaks(&self) -> impl Iterator<Item = &FiscalYearBreak> {
        let placees: Vec<i64> = (0..self.lines.len())
            .filter_map(|idx| self.break_before(idx))
            .map(|b| b.closing_fiscal_year_id)
            .collect();
        self.fiscal_year_breaks
            .iter()
            .filter(move |b| !placees.contains(&b.closing_fiscal_year_id))
    }
}

/// Une ligne d'écriture vue depuis le compte.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LedgerLine {
    pub line_id: i64,
    pub entry_id: i64,
    pub entry_date: NaiveDate,
    pub fiscal_year_id: i64,
    /// Nom de l'exercice (`fiscal_years.name`). ⚠️ Il n'est pas décoratif : sans
    /// lui, un numéro de pièce est **ambigu** dès que la période traverse deux
    /// exercices, puisqu'il y repart à 1. C'est la pièce « n° 12 » de quel
    /// exercice ? La question doit se lire, pas se déduire.
    pub fiscal_year_name: String,
    /// ⚠️ Unique **par exercice** seulement.
    pub entry_number: i64,
    pub journal: String,
    /// Libellé de l'**écriture** : les lignes n'en portent pas.
    pub description: String,
    /// Comptes de l'écriture autres que celui-ci — ce qui rend l'extrait lisible.
    pub counterpart: Vec<String>,
    pub debit: Decimal,
    pub credit: Decimal,
    pub running_balance: Decimal,
    /// Code du groupe de lettrage d'**aujourd'hui** (`AA`), `None` si la ligne
    /// est ouverte (Story 15-1b, AC6) — par `letterings::code_of`. Le JSON seul
    /// le porte : l'export CSV et le PDF écrivent leurs colonnes une à une, et
    /// restent tels quels (C-15-1b-6).
    pub lettering_code: Option<String>,
    /// Montant en devise au débit (Story 37-4) — `Some` sur toute ligne d'une
    /// section en devise (0 du côté opposé, comme le CHF), `None` ailleurs.
    /// Une ligne `revaluation` porte 0 des deux côtés : elle ne change que le
    /// montant en devise principale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debit_currency: Option<Decimal>,
    /// Montant en devise au crédit (même règle).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_currency: Option<Decimal>,
    /// Cours par unité de devise de la ligne (10 décimales stockées).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_rate: Option<Decimal>,
    /// Provenance du cours : `afc`, `manual` ou `revaluation` — la dernière se
    /// lit « Réévaluation au cours X », sans montant en devise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_source: Option<String>,
    /// Solde progressif en devise, mêmes remises à zéro que le CHF.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub running_balance_currency: Option<Decimal>,
    /// L'écriture a au moins un justificatif (Story 55-3a, [`crate::documents`])
    /// — omis quand il est faux (JSON identique à celui d'avant pour ces
    /// lignes). Écran seulement : PDF et CSV inchangés ; l'outil MCP ne le
    /// recopie pas. Faux aussi quand il n'est **pas lu**
    /// ([`LedgerOptions::with_documents`], #1741).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub has_documents: bool,
    /// Code TVA de la ligne (`vat_codes.code`, Story 81-5b, AC-2) — omis quand
    /// la ligne n'en porte pas (JSON identique à celui d'avant). Lu par une
    /// jointure qui porte le prédicat de société : un code d'une autre société
    /// rend `None`. Écran et API seulement : PDF, CSV et outil MCP inchangés.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_code: Option<String>,
}

impl LedgerLine {
    /// Vrai pour une ligne de réévaluation de change (`rate_source =
    /// revaluation`) : elle s'affiche « Réévaluation au cours X », sans montant
    /// en devise (AC-2).
    pub fn is_revaluation(&self) -> bool {
        self.rate_source.as_deref()
            == Some(kesh_core::accounting::fx::RateProvenance::Revaluation.as_str())
    }
}

/// Ligne brute, telle que la lit SQL.
#[derive(Debug, sqlx::FromRow)]
pub(crate) struct RawLine {
    pub(crate) line_id: i64,
    pub(crate) entry_id: i64,
    pub(crate) entry_date: NaiveDate,
    pub(crate) fiscal_year_id: i64,
    pub(crate) fiscal_year_name: String,
    pub(crate) entry_number: i64,
    pub(crate) journal: String,
    pub(crate) description: String,
    pub(crate) debit: Decimal,
    pub(crate) credit: Decimal,
    pub(crate) lettering_key: Option<i64>,
    /// `NULL` pour une ligne en devise principale.
    pub(crate) amount_currency: Option<Decimal>,
    pub(crate) exchange_rate: Option<Decimal>,
    pub(crate) rate_source: Option<String>,
    /// Code TVA de la ligne (Story 81-5b) ; `NULL` sans code, ou si le code
    /// appartient à une autre société (prédicat de la jointure).
    pub(crate) vat_code: Option<String>,
}

impl RawLine {
    /// La paire brute `(débit, crédit)` en devise de la ligne : côté lu sur son
    /// montant en devise principale (AC-1), `(0, 0)` pour une ligne sans montant
    /// en devise.
    fn paire_devise(&self) -> (Decimal, Decimal) {
        let m = self.amount_currency.unwrap_or_default();
        if self.debit > Decimal::ZERO {
            (m, Decimal::ZERO)
        } else if self.credit > Decimal::ZERO {
            (Decimal::ZERO, m)
        } else {
            (Decimal::ZERO, Decimal::ZERO)
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
pub(crate) struct RawAccount {
    pub(crate) account_id: i64,
    pub(crate) number: String,
    pub(crate) name: String,
    pub(crate) account_type: AccountType,
    pub(crate) active: bool,
    /// Devise du compte — elle gouverne l'affichage en devise de la section.
    pub(crate) currency: Option<String>,
}

/// Un exercice, réduit à ce dont le grand livre a besoin : son identifiant — la
/// clé sur laquelle [`Cumul`] pose ses ruptures — et son premier jour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Exercice {
    pub(crate) id: i64,
    pub(crate) start: NaiveDate,
}

/// L'exercice qui contient `date`, s'il en existe un.
///
/// C'est l'**exercice en cours au début de la période** : son premier jour borne
/// le solde d'ouverture d'un compte de résultat, et son identifiant est
/// l'exercice courant de [`Cumul`] avant la première ligne (#777). `None` si
/// aucun exercice ne couvre la date — l'ouverture d'un compte de résultat est
/// alors nulle.
async fn fiscal_year_containing(
    pool: &MySqlPool,
    company_id: i64,
    date: NaiveDate,
) -> Result<Option<Exercice>, ReportError> {
    let row: Option<(i64, NaiveDate)> = sqlx::query_as(
        "SELECT id, start_date FROM fiscal_years \
         WHERE company_id = ? AND start_date <= ? AND end_date >= ? \
         ORDER BY start_date DESC LIMIT 1",
    )
    .bind(company_id)
    .bind(date)
    .bind(date)
    .fetch_optional(pool)
    .await
    .map_err(kesh_db::errors::map_db_error)?;

    Ok(row.map(|(id, start)| Exercice { id, start }))
}

/// Le dernier exercice commencé au plus tard le `date` — l'**exercice en cours
/// à la fin de la période** (#778).
///
/// ⚠️ Pas « l'exercice qui contient `date` » : si `to` tombe après le dernier
/// exercice créé, ou entre deux exercices, c'est le dernier exercice commencé
/// qui reste en cours. Aucune écriture ne se date hors d'un exercice, si bien que
/// ce choix ne change rien aux lignes ; il évite seulement de prendre pour
/// « aucun exercice » une période qui déborde du dernier.
pub(crate) async fn fiscal_year_current_at(
    pool: &MySqlPool,
    company_id: i64,
    date: NaiveDate,
) -> Result<Option<Exercice>, ReportError> {
    let row: Option<(i64, NaiveDate)> = sqlx::query_as(
        "SELECT id, start_date FROM fiscal_years \
         WHERE company_id = ? AND start_date <= ? \
         ORDER BY start_date DESC LIMIT 1",
    )
    .bind(company_id)
    .bind(date)
    .fetch_optional(pool)
    .await
    .map_err(kesh_db::errors::map_db_error)?;

    Ok(row.map(|(id, start)| Exercice { id, start }))
}

/// Solde d'ouverture d'un compte au `from` — **la règle centrale du module**,
/// appliquée par [`opening_from`] (module partagé avec la balance des comptes).
///
/// Une requête lit les deux paires de sommes brutes : avant `from`, et depuis le
/// début de l'exercice contenant `from` (`exercice_initial`). Quand aucun
/// exercice ne couvre `from`, la borne basse vaut `from` lui-même : la seconde
/// paire est nulle, et l'ouverture d'un compte de résultat aussi.
///
/// Rend `(ouverture, ouverture en devise)` : la seconde par la **même** règle
/// ([`opening_from`]) appliquée à la paire en devise (Story 37-4, AC-1) ; elle
/// vaut 0 pour un compte sans ligne en devise, et l'appelant ne la lit que pour
/// une section en devise.
pub(crate) async fn opening_balance(
    pool: &MySqlPool,
    company_id: i64,
    account_id: i64,
    account_type: AccountType,
    from: NaiveDate,
    exercice_initial: Option<Exercice>,
) -> Result<(Decimal, Decimal), ReportError> {
    let fy_start = exercice_initial.map_or(from, |e| e.start);
    let depuis = Some("je.entry_date >= ?");

    let sql = format!(
        "SELECT COALESCE(SUM(jel.debit), 0), COALESCE(SUM(jel.credit), 0), \
                COALESCE(SUM(CASE WHEN je.entry_date >= ? THEN jel.debit ELSE 0 END), 0), \
                COALESCE(SUM(CASE WHEN je.entry_date >= ? THEN jel.credit ELSE 0 END), 0), \
                {bd_fx}, {bc_fx}, {sd_fx}, {sc_fx} \
         FROM journal_entry_lines jel \
         INNER JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE jel.account_id = ? AND je.company_id = ? AND je.entry_date < ?",
        bd_fx = somme_en_devise("jel", Cote::Debit, None),
        bc_fx = somme_en_devise("jel", Cote::Credit, None),
        sd_fx = somme_en_devise("jel", Cote::Debit, depuis),
        sc_fx = somme_en_devise("jel", Cote::Credit, depuis),
    );
    let row: (
        Decimal,
        Decimal,
        Decimal,
        Decimal,
        Decimal,
        Decimal,
        Decimal,
        Decimal,
    ) = sqlx::query_as(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(fy_start)
        .bind(fy_start)
        .bind(fy_start) // sd_fx
        .bind(fy_start) // sc_fx
        .bind(account_id)
        .bind(company_id)
        .bind(from)
        .fetch_one(pool)
        .await
        .map_err(kesh_db::errors::map_db_error)?;
    let (bd, bc, sd, sc, bd_fx, bc_fx, sd_fx, sc_fx) = row;

    Ok((
        opening_from(account_type, (bd, bc), (sd, sc)),
        opening_from(account_type, (bd_fx, bc_fx), (sd_fx, sc_fx)),
    ))
}

/// Comptes à rendre : ceux qui ont un mouvement sur la période **ou** un solde
/// d'ouverture non nul. Un compte explicitement demandé est toujours rendu.
pub(crate) async fn select_accounts(
    pool: &MySqlPool,
    company_id: i64,
    account_ids: Option<&[i64]>,
) -> Result<Vec<RawAccount>, ReportError> {
    let base = "SELECT a.id AS account_id, a.number, a.name, a.account_type, a.active, \
                a.currency \
                FROM accounts a WHERE a.company_id = ?";

    let rows = match account_ids {
        Some(ids) if !ids.is_empty() => {
            let placeholders = std::iter::repeat_n("?", ids.len())
                .collect::<Vec<_>>()
                .join(",");
            let sql = format!("{base} AND a.id IN ({placeholders}) ORDER BY a.number ASC");
            let mut q =
                sqlx::query_as::<_, RawAccount>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
            for id in ids {
                q = q.bind(id);
            }
            q.fetch_all(pool).await
        }
        _ => {
            let sql = format!("{base} ORDER BY a.number ASC");
            sqlx::query_as::<_, RawAccount>(sqlx::AssertSqlSafe(sql.as_str()))
                .bind(company_id)
                .fetch_all(pool)
                .await
        }
    }
    .map_err(kesh_db::errors::map_db_error)?;

    Ok(rows)
}

/// Les colonnes d'une ligne rendue ([`RawLine`]) : communes à [`fetch_lines`]
/// et à [`fetch_last_lines`].
const COLONNES_DES_LIGNES: &str =
    "SELECT jel.id AS line_id, je.id AS entry_id, je.entry_date, je.fiscal_year_id,
               fy.name AS fiscal_year_name,
               je.entry_number, je.journal, je.description, jel.debit, jel.credit,
               jel.lettering_key, jel.amount_currency, jel.exchange_rate, jel.rate_source,
               vc.code AS vat_code";

/// Les lignes d'un compte sur la période : `FROM` et `WHERE` communs à
/// [`fetch_lines`], à [`fetch_last_lines`] et à [`focus_rank`], liés dans
/// l'ordre `account_id`, `company_id`, `from`, `to`.
///
/// La jointure `vat_codes` (Story 81-5b, AC-2) porte le **prédicat de
/// société** (`journal_entry_lines` n'a pas de `company_id`) : un code d'une
/// autre société rend `NULL`. Jointure gauche sur clé primaire : cardinalité et
/// rangs de [`focus_rank`] inchangés.
const LIGNES_DU_COMPTE: &str = "FROM journal_entry_lines jel
        INNER JOIN journal_entries je ON je.id = jel.entry_id
        INNER JOIN fiscal_years fy ON fy.id = je.fiscal_year_id
        LEFT JOIN vat_codes vc ON vc.id = jel.vat_code_id AND vc.company_id = je.company_id
        WHERE jel.account_id = ? AND je.company_id = ?
          AND je.entry_date >= ? AND je.entry_date <= ?";

/// L'ordre des lignes d'un compte — **une seule définition** (Story 56-1,
/// AC-S2) : [`fetch_lines`] l'emploie pour rendre les lignes, [`focus_rank`]
/// pour compter le rang d'une écriture, et [`fetch_last_lines`] le prend à
/// rebours ([`ordre_inverse_des_lignes`]). Un rang compté dans un autre ordre
/// que celui des lignes rendues décalerait la fenêtre.
const ORDRE_DES_LIGNES: &str = "je.entry_date ASC, je.fiscal_year_id ASC, je.entry_number ASC,
                 jel.line_order ASC, jel.id ASC";

/// [`ORDRE_DES_LIGNES`] à rebours : chaque `ASC` devient `DESC` (Story 74-6,
/// D1). Dérivé, non recopié : une seule définition de l'ordre. Les cinq clés
/// sont `NOT NULL` et la dernière (`jel.id`) est unique : l'ordre est total, et
/// son inverse rend exactement les mêmes lignes, renversées.
fn ordre_inverse_des_lignes() -> String {
    ORDRE_DES_LIGNES.replace(" ASC", " DESC")
}

/// Lignes rendues **avant** l'écriture visée par
/// [`LedgerOptions::focus_entry_id`] (Story 56-1, D11) : la moitié d'une page
/// d'écran de [`MAX_LEDGER_LIMIT`] lignes.
pub const FOCUS_LINES_BEFORE: i64 = 250;

/// Le rang, compté depuis 0 dans l'ordre de [`fetch_lines`], de la **première**
/// ligne de l'écriture `entry_id` sur le compte et la période ; `None` si
/// l'écriture n'y a aucune ligne. Une seule requête (`ROW_NUMBER()`).
async fn focus_rank(
    pool: &MySqlPool,
    company_id: i64,
    account_id: i64,
    period: &LedgerPeriod,
    entry_id: i64,
) -> Result<Option<i64>, ReportError> {
    let sql = format!(
        "SELECT CAST(MIN(r.rang) AS SIGNED) FROM (
            SELECT jel.entry_id, ROW_NUMBER() OVER (ORDER BY {ORDRE_DES_LIGNES}) - 1 AS rang
            {LIGNES_DU_COMPTE}
        ) r WHERE r.entry_id = ?"
    );
    sqlx::query_scalar::<_, Option<i64>>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(account_id)
        .bind(company_id)
        .bind(period.from)
        .bind(period.to)
        .bind(entry_id)
        .fetch_one(pool)
        .await
        .map_err(|e| ReportError::Db(kesh_db::errors::map_db_error(e)))
}

/// Lignes d'un compte sur la période, dans l'ordre de lecture d'un réviseur.
///
/// ⚠️ `fiscal_year_id` est trié **avant** `entry_number` : ce dernier repart à 1
/// à chaque exercice. `jel.id` en dernier ressort rend l'ordre **totalement
/// déterministe** — deux appels rendent la même chose, et c'est testé.
pub(crate) async fn fetch_lines(
    pool: &MySqlPool,
    company_id: i64,
    account_id: i64,
    period: &LedgerPeriod,
    offset: i64,
    // `None` ⇒ pas de borne (export).
    limit: Option<i64>,
) -> Result<Vec<RawLine>, ReportError> {
    let sql = format!(
        "{COLONNES_DES_LIGNES}
        {LIGNES_DU_COMPTE}
        ORDER BY {ORDRE_DES_LIGNES}
        LIMIT ? OFFSET ?"
    );

    sqlx::query_as::<_, RawLine>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(account_id)
        .bind(company_id)
        .bind(period.from)
        .bind(period.to)
        // MariaDB n'a pas de « LIMIT ALL » : la borne absente se dit i64::MAX.
        .bind(limit.unwrap_or(i64::MAX))
        .bind(offset)
        .fetch_all(pool)
        .await
        .map_err(|e| ReportError::Db(kesh_db::errors::map_db_error(e)))
}

/// Les `n` **dernières** lignes d'un compte sur la période, dans l'ordre des
/// lignes, **du plus récent au plus ancien** (Story 74-6, D1).
///
/// Une requête, `ORDER BY` inverse et `LIMIT n` sans `OFFSET` : le tri est
/// borné à `n` lignes au lieu de porter sur toute la période, et la liste ne
/// dépend d'aucun décompte lu par une autre requête. Mêmes lignes que les `n`
/// dernières de [`fetch_lines`], renversées.
pub(crate) async fn fetch_last_lines(
    pool: &MySqlPool,
    company_id: i64,
    account_id: i64,
    period: &LedgerPeriod,
    n: i64,
) -> Result<Vec<RawLine>, ReportError> {
    let sql = format!(
        "{COLONNES_DES_LIGNES}
        {LIGNES_DU_COMPTE}
        ORDER BY {ordre}
        LIMIT ?",
        ordre = ordre_inverse_des_lignes()
    );

    sqlx::query_as::<_, RawLine>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(account_id)
        .bind(company_id)
        .bind(period.from)
        .bind(period.to)
        .bind(n)
        .fetch_all(pool)
        .await
        .map_err(|e| ReportError::Db(kesh_db::errors::map_db_error(e)))
}

/// Totaux d'un compte sur **toute la période**.
pub(crate) struct Totaux {
    pub(crate) debit: Decimal,
    pub(crate) credit: Decimal,
    /// Nombre de lignes de la période, avant pagination.
    pub(crate) count: i64,
    /// Débit et crédit des seules lignes de l'exercice en cours à la fin de la
    /// période — la clôture d'un compte de résultat quand la période a franchi
    /// une fin d'exercice (#778).
    pub(crate) debit_exercice_final: Decimal,
    pub(crate) credit_exercice_final: Decimal,
    /// Les mêmes quatre sommes en devise (règle de l'AC-1 de la 37-4) ; nulles
    /// pour un compte sans ligne en devise.
    pub(crate) debit_fx: Decimal,
    pub(crate) credit_fx: Decimal,
    pub(crate) debit_fx_exercice_final: Decimal,
    pub(crate) credit_fx_exercice_final: Decimal,
}

/// Totaux et compte de lignes sur **toute la période**.
///
/// ⚠️ Requête distincte de [`fetch_lines`] **à dessein** : les totaux ne doivent
/// jamais être calculés sur la page rendue. `limit=5` et `limit=1000` doivent
/// donner les mêmes totaux — c'est testé.
///
/// La somme de l'exercice final se lit sur `fiscal_year_id`, **la clé même** sur
/// laquelle [`Cumul`] remet le solde à zéro : la clôture d'un compte de résultat
/// et le dernier solde progressif ne peuvent donc pas diverger sur la borne.
pub(crate) async fn fetch_totals(
    pool: &MySqlPool,
    company_id: i64,
    account_id: i64,
    period: &LedgerPeriod,
    exercice_final: Option<i64>,
) -> Result<Totaux, ReportError> {
    // `exercice_final` à NULL : la comparaison n'est jamais vraie, les deux
    // sommes valent zéro — et ne sont pas lues (cf. `closing`).
    let final_ = Some("je.fiscal_year_id = ?");
    let sql = format!(
        "SELECT COALESCE(SUM(jel.debit), 0) AS d, COALESCE(SUM(jel.credit), 0) AS c,
               COUNT(*) AS n,
               COALESCE(SUM(CASE WHEN je.fiscal_year_id = ? THEN jel.debit ELSE 0 END), 0),
               COALESCE(SUM(CASE WHEN je.fiscal_year_id = ? THEN jel.credit ELSE 0 END), 0),
               {d_fx}, {c_fx}, {df_fx}, {cf_fx}
        FROM journal_entry_lines jel
        INNER JOIN journal_entries je ON je.id = jel.entry_id
        WHERE jel.account_id = ? AND je.company_id = ?
          AND je.entry_date >= ? AND je.entry_date <= ?",
        d_fx = somme_en_devise("jel", Cote::Debit, None),
        c_fx = somme_en_devise("jel", Cote::Credit, None),
        df_fx = somme_en_devise("jel", Cote::Debit, final_),
        cf_fx = somme_en_devise("jel", Cote::Credit, final_),
    );

    type Ligne = (
        Decimal,
        Decimal,
        i64,
        Decimal,
        Decimal,
        Decimal,
        Decimal,
        Decimal,
        Decimal,
    );
    let row: Ligne = sqlx::query_as(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(exercice_final)
        .bind(exercice_final)
        .bind(exercice_final) // df_fx
        .bind(exercice_final) // cf_fx
        .bind(account_id)
        .bind(company_id)
        .bind(period.from)
        .bind(period.to)
        .fetch_one(pool)
        .await
        .map_err(|e| ReportError::Db(kesh_db::errors::map_db_error(e)))?;
    let (
        debit,
        credit,
        count,
        debit_exercice_final,
        credit_exercice_final,
        debit_fx,
        credit_fx,
        debit_fx_exercice_final,
        credit_fx_exercice_final,
    ) = row;

    Ok(Totaux {
        debit,
        credit,
        count,
        debit_exercice_final,
        credit_exercice_final,
        debit_fx,
        credit_fx,
        debit_fx_exercice_final,
        credit_fx_exercice_final,
    })
}

/// Contreparties des écritures rendues, en **une seule requête** pour toutes.
///
/// ⚠️ Surtout pas une sous-requête corrélée par ligne.
async fn fetch_counterparts(
    pool: &MySqlPool,
    company_id: i64,
    account_id: i64,
    entry_ids: &[i64],
) -> Result<std::collections::HashMap<i64, Vec<String>>, ReportError> {
    use std::collections::HashMap;
    if entry_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let placeholders = std::iter::repeat_n("?", entry_ids.len())
        .collect::<Vec<_>>()
        .join(",");
    let sql = format!(
        "SELECT jel.entry_id, a.number \
         FROM journal_entry_lines jel \
         INNER JOIN journal_entries je ON je.id = jel.entry_id \
         INNER JOIN accounts a ON a.id = jel.account_id \
         WHERE je.company_id = ? AND jel.account_id <> ? \
           AND jel.entry_id IN ({placeholders}) \
         ORDER BY jel.entry_id ASC, jel.line_order ASC"
    );

    let mut q = sqlx::query_as::<_, (i64, String)>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(account_id);
    for id in entry_ids {
        q = q.bind(id);
    }
    let rows = q
        .fetch_all(pool)
        .await
        .map_err(kesh_db::errors::map_db_error)?;

    let mut map: HashMap<i64, Vec<String>> = HashMap::new();
    for (entry_id, number) in rows {
        let v = map.entry(entry_id).or_default();
        if !v.contains(&number) {
            v.push(number);
        }
    }
    Ok(map)
}

/// Le solde progressif d'un compte, ligne après ligne — **une seule règle**,
/// appliquée aux lignes sautées par `offset` comme aux lignes rendues.
///
/// ⚠️ C'est ce partage qui rend une page juste au-delà de la première (#775) :
/// le solde de départ d'une page est l'ouverture **plus** les lignes qui la
/// précèdent, prises dans le même ordre et avec les mêmes remises à zéro. Une
/// règle recopiée pour les lignes sautées pourrait diverger de celle des lignes
/// rendues sans que rien ne le signale ; une règle partagée ne le peut pas.
struct Cumul {
    account_type: AccountType,
    /// Compte de RÉSULTAT : le solde repart de zéro à chaque exercice franchi.
    /// Compte de BILAN : la chaîne est continue.
    resets: bool,
    running: Decimal,
    /// Solde progressif en devise (Story 37-4, AC-1 bis) — **dans le même
    /// cumul** que le CHF, pour qu'il ne puisse pas diverger de lui sur une
    /// remise à zéro ni sur les lignes sautées par `offset`. `None` pour un
    /// compte sans devise.
    running_fx: Option<Decimal>,
    /// Exercice de la **dernière ligne lue**, sautée ou rendue ; avant la
    /// première, l'**exercice qui contient `from`** — celui dont l'ouverture
    /// porte le solde.
    ///
    /// ⚠️ #777 — il valait `None` avant la première ligne : quand celle-ci tombait
    /// dans un exercice postérieur à celui de `from`, aucune rupture n'était posée
    /// et l'ouverture d'un compte de résultat se reportait dans l'exercice
    /// suivant. `None` ne reste possible que si aucun exercice ne contient
    /// `from` ; l'ouverture d'un compte de résultat est alors nulle, et la
    /// première ligne n'a rien à remettre à zéro.
    current_fy: Option<i64>,
}

impl Cumul {
    fn new(
        account_type: AccountType,
        opening: Decimal,
        opening_fx: Option<Decimal>,
        exercice_initial: Option<i64>,
    ) -> Self {
        Self {
            account_type,
            resets: !is_bilan(account_type),
            running: opening,
            running_fx: opening_fx,
            current_fy: exercice_initial,
        }
    }

    /// La rupture qui clôt l'exercice en cours, datée de `date` ; remet les
    /// deux soldes à zéro.
    fn rompt(&mut self, date: NaiveDate, fy: i64) -> FiscalYearBreak {
        let rupture = FiscalYearBreak {
            date,
            closing_fiscal_year_id: fy,
            closing_balance: self.running,
            closing_balance_currency: self.running_fx,
        };
        self.running = Decimal::ZERO;
        self.running_fx = self.running_fx.map(|_| Decimal::ZERO);
        rupture
    }

    /// Clôt le cumul à la fin de la période : si l'exercice en cours à `to` n'est
    /// pas celui de la dernière ligne lue, la période a franchi une fin
    /// d'exercice **après** sa dernière ligne. La rupture est alors rendue, datée
    /// du premier jour de cet exercice, et le solde repart de zéro — c'est ce qui
    /// fait du dernier solde progressif la clôture de la section (#778).
    fn termine(&mut self, exercice_final: Option<Exercice>) -> Option<FiscalYearBreak> {
        let fin = exercice_final?;
        let fy = self.current_fy?;
        if !self.resets || fy == fin.id {
            return None;
        }
        let rupture = self.rompt(fin.start, fy);
        self.current_fy = Some(fin.id);
        Some(rupture)
    }

    /// Ajoute une ligne au solde. Rend la rupture d'exercice franchie **avant**
    /// elle, s'il y en a une — la remise à zéro est alors déjà faite.
    fn avance(&mut self, r: &RawLine) -> Option<FiscalYearBreak> {
        let mut rupture = None;
        if self.resets
            && let Some(fy) = self.current_fy
            && r.fiscal_year_id != fy
        {
            rupture = Some(self.rompt(r.entry_date, fy));
        }
        self.current_fy = Some(r.fiscal_year_id);
        self.running += signed(self.account_type, r.debit, r.credit);
        if let Some(fx) = self.running_fx.as_mut() {
            let (d, c) = r.paire_devise();
            *fx += signed(self.account_type, d, c);
        }
        rupture
    }
}

/// Options de rendu du grand livre.
#[derive(Debug, Clone, Default)]
pub struct LedgerOptions {
    /// Comptes demandés. `None` ⇒ ceux qui ont un mouvement ou un solde.
    pub account_ids: Option<Vec<i64>>,
    /// Rendre aussi les comptes sans mouvement **et** sans solde.
    pub include_zero: bool,
    /// Lignes sautées **par compte**. Le solde progressif de la page en tient
    /// compte : il part de l'ouverture plus ces lignes (#775).
    pub offset: i64,
    /// Écrêté à [`MAX_LEDGER_LIMIT`]. **`None` ⇒ aucune borne** — c'est ce que
    /// prend l'export, qui doit rendre le livre entier. L'appelant qui veut le
    /// défaut d'écran passe `Some(MAX_LEDGER_LIMIT)` explicitement.
    pub limit: Option<i64>,
    /// Story 56-1 (D11) — l'écriture autour de laquelle rendre la page. Retenue
    /// seulement si **un seul** compte est demandé et que l'écriture y a une
    /// ligne dans la période : le décalage devient alors `max(0, p −`
    /// [`FOCUS_LINES_BEFORE`]`)`, `p` le rang de sa première ligne, et remplace
    /// [`Self::offset`]. Sinon ignorée, comme une valeur `≤ 0`. L'export passe
    /// `None`.
    pub focus_entry_id: Option<i64>,
    /// Lire les justificatifs des écritures (#1741). Faux (le défaut) : aucune
    /// requête, et [`LedgerLine::has_documents`] veut alors dire « non lu ».
    /// Seul l'écran le demande : aucun export ne s'en sert.
    pub with_documents: bool,
}

/// Génère le grand livre.
///
/// Une section par compte, triées par numéro. Chaque section porte son solde
/// d'ouverture, ses lignes avec solde progressif, ses totaux et son solde de
/// clôture — les trois lignes d'encadrement sans lesquelles ce n'est pas un
/// extrait de compte.
pub async fn generate(
    pool: &MySqlPool,
    company_id: i64,
    period: &LedgerPeriod,
    options: &LedgerOptions,
) -> Result<GeneralLedger, ReportError> {
    let explicit = options
        .account_ids
        .as_ref()
        .is_some_and(|ids| !ids.is_empty());
    let accounts = select_accounts(pool, company_id, options.account_ids.as_deref()).await?;

    let limit = options.limit.map(|l| l.clamp(1, MAX_LEDGER_LIMIT));
    let offset_demande = options.offset.max(0);
    // Story 56-1 (D11) : l'écriture visée, sur un seul compte demandé.
    let focus = match (options.focus_entry_id, options.account_ids.as_deref()) {
        (Some(e), Some([_])) if e > 0 => Some(e),
        _ => None,
    };

    // Les deux exercices qui encadrent la période — communs à tous les comptes.
    let exercice_initial = fiscal_year_containing(pool, company_id, period.from).await?;
    let exercice_final = fiscal_year_current_at(pool, company_id, period.to).await?;

    // Story 55-3a — les écritures à justificatif de la PÉRIODE (C-55-3a-4 :
    // quelle que soit la page), lues UNE fois, avant la boucle des comptes
    // (AC-5). Non demandés (#1741) : ensemble vide, aucune requête.
    let avec_justificatifs = if options.with_documents {
        crate::documents::entries_with_documents(pool, company_id, period.from, period.to).await?
    } else {
        Default::default()
    };

    let mut sections = Vec::new();

    for acc in accounts {
        // La devise du COMPTE gouverne tout l'affichage en devise (AC-1, T3) :
        // une ligne en devise posée hors du dépôt sur un compte CHF n'y
        // apparaît pas.
        let en_devise = acc.currency.is_some();
        let (opening, opening_fx) = opening_balance(
            pool,
            company_id,
            acc.account_id,
            acc.account_type,
            period.from,
            exercice_initial,
        )
        .await?;
        let totaux = fetch_totals(
            pool,
            company_id,
            acc.account_id,
            period,
            exercice_final.map(|e| e.id),
        )
        .await?;
        let (total_debit, total_credit, line_count) = (totaux.debit, totaux.credit, totaux.count);

        // Un compte sans mouvement NI solde n'a rien à montrer — sauf s'il a été
        // explicitement demandé, ou si l'appelant veut tout voir.
        // AC-1 ter : une ouverture en devise non nulle suffit (conversion qui
        // laisse un compte à CHF 0 et USD ≠ 0).
        let opening_fx = en_devise.then_some(opening_fx);
        let ouverture_nulle = opening.is_zero() && opening_fx.is_none_or(|o| o.is_zero());
        if !explicit && !options.include_zero && line_count == 0 && ouverture_nulle {
            continue;
        }

        // Le décalage de CETTE section : la fenêtre autour de l'écriture visée,
        // ou le décalage demandé (AC-S2). Les chiffres qui suivent ne dépendent
        // que de lui (AC-S4).
        let offset = match focus {
            Some(e) => focus_rank(pool, company_id, acc.account_id, period, e)
                .await?
                .map_or(offset_demande, |p| (p - FOCUS_LINES_BEFORE).max(0)),
            None => offset_demande,
        };
        let raw = fetch_lines(pool, company_id, acc.account_id, period, offset, limit).await?;
        let entry_ids: Vec<i64> = raw.iter().map(|r| r.entry_id).collect();
        let counterparts = fetch_counterparts(pool, company_id, acc.account_id, &entry_ids).await?;

        // Solde progressif + ruptures d'exercice.
        //
        // Sur un compte de RÉSULTAT, franchir une fin d'exercice remet le solde à
        // zéro : sinon le progressif affiché sur deux ans ne veut rien dire. Sur
        // un compte de BILAN, la chaîne est continue.
        let mut cumul = Cumul::new(
            acc.account_type,
            opening,
            opening_fx,
            exercice_initial.map(|e| e.id),
        );

        // ⚠️ #775 — au-delà de la première page, le solde de départ n'est PAS
        // l'ouverture : c'est l'ouverture plus les lignes sautées par `offset`.
        // Elles sont lues par `fetch_lines` lui-même — même requête, même
        // `ORDER BY` — puis passées dans le même `Cumul` : les remises à zéro des
        // exercices franchis s'y appliquent, et l'exercice courant s'initialise
        // sur la dernière ligne sautée, si bien qu'une rupture qui tombe pile à
        // la frontière de deux pages est posée sur la page suivante. Les
        // ruptures franchies DANS les lignes sautées appartiennent aux pages
        // précédentes : elles ne sont pas rendues ici.
        let sautees = offset.min(line_count);
        if sautees > 0 {
            for r in fetch_lines(pool, company_id, acc.account_id, period, 0, Some(sautees)).await?
            {
                cumul.avance(&r);
            }
        }

        let mut breaks = Vec::new();
        let mut lines = Vec::with_capacity(raw.len());

        for r in raw {
            breaks.extend(cumul.avance(&r));
            let running = cumul.running;
            let (debit_fx, credit_fx) = r.paire_devise();
            let devise = |v: Decimal| en_devise.then_some(v);

            lines.push(LedgerLine {
                debit_currency: devise(debit_fx),
                credit_currency: devise(credit_fx),
                exchange_rate: r.exchange_rate.filter(|_| en_devise),
                rate_source: r.rate_source.clone().filter(|_| en_devise),
                running_balance_currency: cumul.running_fx,
                line_id: r.line_id,
                entry_id: r.entry_id,
                entry_date: r.entry_date,
                fiscal_year_id: r.fiscal_year_id,
                fiscal_year_name: r.fiscal_year_name,
                entry_number: r.entry_number,
                journal: r.journal,
                description: r.description,
                counterpart: counterparts.get(&r.entry_id).cloned().unwrap_or_default(),
                debit: r.debit,
                credit: r.credit,
                running_balance: running,
                lettering_code: r
                    .lettering_key
                    .map(kesh_db::repositories::letterings::code_of),
                has_documents: avec_justificatifs.contains(&r.entry_id),
                vat_code: r.vat_code,
            });
        }

        // Une fin d'exercice franchie APRÈS la dernière ligne de la période se rend
        // sur la page qui porte cette dernière ligne — ou sur la première, quand
        // la période n'a aucune ligne.
        let page_finale = if line_count == 0 {
            offset == 0
        } else {
            !lines.is_empty() && offset + lines.len() as i64 == line_count
        };
        if page_finale {
            breaks.extend(cumul.termine(exercice_final));
        }

        // ⚠️ La clôture se calcule sur les totaux de la PÉRIODE, jamais sur la
        // page rendue — c'est ce qui rend `limit` sans effet sur les chiffres.
        //
        // #778 — compte de RÉSULTAT dont la période franchit une fin d'exercice :
        // la clôture est le solde de l'exercice en cours à `to`, c'est-à-dire ses
        // seules lignes, puisque le solde y est reparti de zéro. Elle égale le
        // dernier solde progressif, ruptures comprises. Le cumul de la période
        // reste lisible dans `total_debit` et `total_credit`. Compte de BILAN, ou
        // période d'un seul exercice : ouverture plus mouvements.
        let franchit_un_exercice = match (exercice_initial, exercice_final) {
            (Some(debut), Some(fin)) => debut.id != fin.id,
            (None, Some(_)) => true,
            (_, None) => false,
        };
        let borne_par_exercice = !is_bilan(acc.account_type) && franchit_un_exercice;
        let closing = if borne_par_exercice {
            signed(
                acc.account_type,
                totaux.debit_exercice_final,
                totaux.credit_exercice_final,
            )
        } else {
            opening + signed(acc.account_type, total_debit, total_credit)
        };
        // La même règle en devise (AC-1 bis, #778).
        let closing_fx = opening_fx.map(|o| {
            if borne_par_exercice {
                signed(
                    acc.account_type,
                    totaux.debit_fx_exercice_final,
                    totaux.credit_fx_exercice_final,
                )
            } else {
                o + signed(acc.account_type, totaux.debit_fx, totaux.credit_fx)
            }
        });

        sections.push(LedgerSection {
            account_id: acc.account_id,
            account_number: acc.number,
            account_name: acc.name,
            account_type: acc.account_type,
            active: acc.active,
            balance_side: if is_debit_natured(acc.account_type) {
                "debit"
            } else {
                "credit"
            },
            opening,
            lines,
            total_debit,
            total_credit,
            closing,
            unnatural_balance: closing.is_sign_negative() && !closing.is_zero(),
            fiscal_year_breaks: breaks,
            line_count,
            offset,
            currency: acc.currency,
            opening_currency: opening_fx,
            total_debit_currency: en_devise.then_some(totaux.debit_fx),
            total_credit_currency: en_devise.then_some(totaux.credit_fx),
            closing_currency: closing_fx,
        });
    }

    Ok(GeneralLedger {
        period: *period,
        sections,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les clés d'un `ORDER BY` : `(colonne, sens)`, dans l'ordre.
    fn cles(ordre: &str) -> Vec<(String, String)> {
        ordre
            .split(',')
            .map(|c| {
                let mut mots = c.split_whitespace();
                let col = mots.next().unwrap().to_string();
                let sens = mots.next().unwrap().to_string();
                assert!(mots.next().is_none(), "clé illisible : {c}");
                (col, sens)
            })
            .collect()
    }

    /// Story 74-6, AC-3 — l'ordre inverse est l'inverse : mêmes clés, dans le
    /// même ordre, chacune passée de `ASC` à `DESC`. Mutation jouée : le
    /// remplacement limité à la première clé (`replacen(…, 1)`) → rouge. Lu au
    /// code, non joué : une clé `DESC` ajoutée à `ORDRE_DES_LIGNES` rougirait les
    /// deux premières assertions.
    #[test]
    fn ordre_inverse_est_l_inverse() {
        let croissant = cles(ORDRE_DES_LIGNES);
        assert_eq!(croissant.len(), 5, "{croissant:?}");
        assert!(croissant.iter().all(|(_, s)| s == "ASC"), "{croissant:?}");
        let inverse = cles(&ordre_inverse_des_lignes());
        assert_eq!(
            inverse,
            croissant
                .iter()
                .map(|(c, _)| (c.clone(), "DESC".to_string()))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn periode_inversee_est_refusee() {
        let from = NaiveDate::from_ymd_opt(2026, 3, 1).unwrap();
        let to = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        assert!(LedgerPeriod::new(from, to).is_err());
        assert!(LedgerPeriod::new(to, from).is_ok());
        // Une période d'un seul jour est valide.
        assert!(LedgerPeriod::new(from, from).is_ok());
    }

    fn ligne(id: i64, fy: i64, date: NaiveDate) -> LedgerLine {
        LedgerLine {
            line_id: id,
            entry_id: id,
            entry_date: date,
            fiscal_year_id: fy,
            fiscal_year_name: format!("FY {fy}"),
            entry_number: id,
            journal: "OD".into(),
            description: "synthétique".into(),
            counterpart: vec![],
            debit: Decimal::ZERO,
            credit: Decimal::ONE,
            running_balance: Decimal::ONE,
            lettering_code: None,
            debit_currency: None,
            credit_currency: None,
            exchange_rate: None,
            rate_source: None,
            running_balance_currency: None,
            has_documents: false,
            vat_code: None,
        }
    }

    fn rupture(date: NaiveDate, clos: i64) -> FiscalYearBreak {
        FiscalYearBreak {
            date,
            closing_fiscal_year_id: clos,
            closing_balance: Decimal::TEN,
            closing_balance_currency: None,
        }
    }

    fn section(lines: Vec<LedgerLine>, breaks: Vec<FiscalYearBreak>) -> LedgerSection {
        LedgerSection {
            account_id: 1,
            account_number: "3000".into(),
            account_name: "Ventes".into(),
            account_type: AccountType::Revenue,
            active: true,
            balance_side: "credit",
            opening: Decimal::ZERO,
            lines,
            total_debit: Decimal::ZERO,
            total_credit: Decimal::ZERO,
            closing: Decimal::ZERO,
            unnatural_balance: false,
            fiscal_year_breaks: breaks,
            line_count: 0,
            offset: 0,
            currency: None,
            opening_currency: None,
            total_debit_currency: None,
            total_credit_currency: None,
            closing_currency: None,
        }
    }

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    /// #777 — la rupture qui clôt l'exercice de `from` se place devant la
    /// première ligne, sans ligne précédente pour le dire.
    #[test]
    fn une_rupture_en_tete_de_section_se_place_devant_la_premiere_ligne() {
        let s = section(
            vec![ligne(1, 26, d(2026, 2, 1)), ligne(2, 26, d(2026, 3, 1))],
            vec![rupture(d(2026, 2, 1), 25)],
        );
        assert_eq!(
            s.break_before(0).map(|b| b.closing_fiscal_year_id),
            Some(25)
        );
        assert!(s.break_before(1).is_none());
        assert_eq!(s.trailing_breaks().count(), 0, "rendue une fois, en tête");
    }

    /// Entre deux lignes, la rupture se lit au changement d'exercice.
    #[test]
    fn une_rupture_entre_deux_lignes_se_lit_au_changement_d_exercice() {
        let s = section(
            vec![ligne(1, 25, d(2025, 12, 31)), ligne(2, 26, d(2026, 1, 1))],
            vec![rupture(d(2026, 1, 1), 25)],
        );
        assert!(s.break_before(0).is_none(), "la ligne 1 ouvre la section");
        assert_eq!(
            s.break_before(1).map(|b| b.closing_fiscal_year_id),
            Some(25)
        );
        assert_eq!(s.trailing_breaks().count(), 0);
    }

    /// #778 — une fin d'exercice franchie après la dernière ligne se rend après
    /// elle ; sans aucune ligne, elle se rend quand même.
    #[test]
    fn une_rupture_sans_ligne_apres_elle_se_rend_a_la_fin() {
        let s = section(
            vec![ligne(1, 25, d(2025, 3, 1))],
            vec![rupture(d(2026, 1, 1), 25)],
        );
        assert!(s.break_before(0).is_none());
        let fin: Vec<_> = s
            .trailing_breaks()
            .map(|b| b.closing_fiscal_year_id)
            .collect();
        assert_eq!(fin, vec![25]);

        let vide = section(vec![], vec![rupture(d(2026, 1, 1), 25)]);
        assert_eq!(vide.trailing_breaks().count(), 1);
    }

    #[test]
    fn periode_traverse_les_exercices_sans_broncher() {
        // Le propre de ce rapport : aucune contrainte d'exercice, contrairement
        // à `ReportPeriod`.
        let from = NaiveDate::from_ymd_opt(2024, 6, 1).unwrap();
        let to = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
        let p = LedgerPeriod::new(from, to).expect("deux ans doivent passer");
        assert_eq!(p.from, from);
        assert_eq!(p.to, to);
    }
}
