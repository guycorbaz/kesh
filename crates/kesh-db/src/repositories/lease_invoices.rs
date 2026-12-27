//! Lectures des factures de bail (Story 80-5a, #223) : les factures de loyer déjà
//! liées à un bail, et celles faites à la main qui semblent payer la même période.
//!
//! La création d'une facture liée est à [`super::invoices::create_for_lease`].

use chrono::NaiveDate;
use sqlx::{MySql, QueryBuilder, Transaction};

use crate::entities::invoice::Invoice;
use crate::errors::{DbError, FactureDeLoyer, RefusDePeriode, map_db_error};
use crate::repositories::invoices::INVOICE_COLUMNS;
use crate::repositories::sale_documents_vat::compte_de_produit_effectif;

/// Lecture simple, ou verrouillante en partage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verrou {
    /// Lecture de l'instantané.
    Aucun,
    /// `LOCK IN SHARE MODE` : l'état validé en base au moment de la lecture.
    Partage,
}

/// Les factures de loyer des baux `lease_ids`, **quel que soit leur statut**, dont la
/// période touche celle du `debut` au `fin` ; par bail, puis par début de période.
pub async fn factures_de_loyer(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    lease_ids: &[i64],
    (debut, fin): (NaiveDate, NaiveDate),
    verrou: Verrou,
) -> Result<Vec<FactureDeLoyer>, DbError> {
    if lease_ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "SELECT lease_id, id AS invoice_id, status, invoice_number, \
         lease_period_start AS period_start, lease_period_end AS period_end \
         FROM invoices FORCE INDEX (uq_invoices_lease_rent) \
         WHERE lease_kind = 'rent' AND company_id = ",
    );
    qb.push_bind(company_id);
    qb.push(" AND lease_period_start <= ").push_bind(fin);
    qb.push(" AND lease_period_end >= ").push_bind(debut);
    qb.push(" AND lease_id IN (");
    let mut sep = qb.separated(", ");
    for id in lease_ids {
        sep.push_bind(*id);
    }
    qb.push(") ORDER BY lease_id, lease_period_start, id");
    if verrou == Verrou::Partage {
        qb.push(" LOCK IN SHARE MODE");
    }
    qb.build_query_as()
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)
}

/// Le refus qu'opposent à la période du `debut` au `fin` du bail `lease_id` ses
/// factures de loyer lues ([`factures_de_loyer`]) : le même début d'abord, puis la
/// première qui en couvre une partie. **Seule écriture** de cette règle, avant et
/// sous le verrou du bail.
pub fn refus_de_periode(
    factures: &[FactureDeLoyer],
    lease_id: i64,
    (debut, fin): (NaiveDate, NaiveDate),
) -> Option<RefusDePeriode> {
    let du_bail = || {
        factures
            .iter()
            .filter(|f| f.lease_id == lease_id && f.period_start <= fin && f.period_end >= debut)
    };
    if let Some(meme_debut) = du_bail().find(|f| f.period_start == debut) {
        return Some(RefusDePeriode::DejaFacturee(Some(Box::new(
            meme_debut.clone(),
        ))));
    }
    du_bail()
        .next()
        .map(|f| RefusDePeriode::Chevauche(Box::new(f.clone())))
}

/// Les factures de loyer des baux `lease_ids` dont la période touche celle du `debut`
/// au `fin`, entières et **quel que soit leur statut** ; par bail (Story 80-5a-bis). Sur
/// un mois, une au plus par bail : une facture annulée garde sa période.
pub async fn loyers_couvrant(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    lease_ids: &[i64],
    (debut, fin): (NaiveDate, NaiveDate),
) -> Result<Vec<Invoice>, DbError> {
    if lease_ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(format!(
        "SELECT {INVOICE_COLUMNS} FROM invoices WHERE lease_kind = 'rent' AND company_id = "
    ));
    qb.push_bind(company_id);
    qb.push(" AND lease_period_start <= ").push_bind(fin);
    qb.push(" AND lease_period_end >= ").push_bind(debut);
    qb.push(" AND lease_id IN (");
    let mut sep = qb.separated(", ");
    for id in lease_ids {
        sep.push_bind(*id);
    }
    qb.push(") ORDER BY lease_id, lease_period_start, id");
    qb.build_query_as()
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)
}

/// Une période d'un bail, telle que la cherche [`autres_factures`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriodeDuLocataire {
    /// Le locataire.
    pub contact_id: i64,
    /// Premier jour de la période.
    pub debut: NaiveDate,
    /// Dernier jour de la période.
    pub fin: NaiveDate,
    /// Le ou les comptes du loyer.
    pub comptes: Vec<i64>,
}

/// La période que cherche [`autres_factures`] pour chacun des brouillons de loyer
/// `brouillons`, dans le même ordre : la période de la facture, et les comptes de **ses
/// lignes de loyer**, que le compte du bail ait changé depuis ou non. Seule écriture de
/// cette règle, pour l'état du mois et pour la validation en lot (Story 80-5a-bis).
pub async fn periodes_des_brouillons(
    tx: &mut Transaction<'_, MySql>,
    brouillons: &[&Invoice],
) -> Result<Vec<PeriodeDuLocataire>, DbError> {
    if brouillons.is_empty() {
        return Ok(Vec::new());
    }
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "SELECT invoice_id, revenue_account_id FROM invoice_lines \
         WHERE lease_nature = 'rent' AND revenue_account_id IS NOT NULL AND invoice_id IN (",
    );
    let mut sep = qb.separated(", ");
    for b in brouillons {
        sep.push_bind(b.id);
    }
    qb.push(")");
    let comptes: Vec<(i64, i64)> = qb
        .build_query_as()
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)?;
    brouillons
        .iter()
        .map(|b| {
            let (Some(debut), Some(fin)) = (b.lease_period_start, b.lease_period_end) else {
                return Err(DbError::Invariant(format!(
                    "facture de loyer {} sans période",
                    b.id
                )));
            };
            Ok(PeriodeDuLocataire {
                contact_id: b.contact_id,
                debut,
                fin,
                comptes: comptes
                    .iter()
                    .filter(|(facture, _)| *facture == b.id)
                    .map(|(_, compte)| *compte)
                    .collect(),
            })
        })
        .collect()
}

/// Une facture sans bail qui semble payer la période d'un loyer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutreFacture {
    /// La facture.
    pub id: i64,
    /// Son numéro, `None` tant qu'elle n'a jamais été validée.
    pub invoice_number: Option<String>,
    /// `draft` ou `validated`.
    pub status: String,
}

/// Pour chaque période, les factures **sans bail** qui semblent la payer déjà, par
/// identifiant : brouillon ou validée, au même locataire, dont la date **ou**
/// l'échéance tombe dans la période, bornes comprises, et dont une ligne chiffrée a
/// pour compte effectif un compte du loyer.
///
/// Rien d'autre ne se compare, ni texte ni montant : l'appelant en fait un
/// avertissement, jamais un refus. Le *compte effectif* est celui de la ligne, à
/// défaut le compte de produit par défaut de la société
/// ([`compte_de_produit_effectif`]), que la validation y écrirait.
pub async fn autres_factures(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    periodes: &[PeriodeDuLocataire],
) -> Result<Vec<Vec<AutreFacture>>, DbError> {
    let (Some(debut), Some(fin)) = (
        periodes.iter().map(|p| p.debut).min(),
        periodes.iter().map(|p| p.fin).max(),
    ) else {
        return Ok(Vec::new());
    };
    let defaut = compte_de_produit_effectif(tx, company_id, None).await?;
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "SELECT i.id, i.invoice_number, i.status, i.contact_id, i.date, i.due_date, \
         l.revenue_account_id \
         FROM invoices i JOIN invoice_lines l ON l.invoice_id = i.id \
         WHERE i.lease_id IS NULL AND i.status IN ('draft', 'validated') \
         AND l.line_type = 'priced' AND i.company_id = ",
    );
    qb.push_bind(company_id);
    qb.push(" AND (i.date BETWEEN ").push_bind(debut);
    qb.push(" AND ").push_bind(fin);
    qb.push(" OR i.due_date BETWEEN ").push_bind(debut);
    qb.push(" AND ").push_bind(fin);
    qb.push(") AND i.contact_id IN (");
    let mut sep = qb.separated(", ");
    for p in periodes {
        sep.push_bind(p.contact_id);
    }
    qb.push(") ORDER BY i.id");
    type Ligne = (
        i64,
        Option<String>,
        String,
        i64,
        NaiveDate,
        Option<NaiveDate>,
        Option<i64>,
    );
    let lignes: Vec<Ligne> = qb
        .build_query_as()
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)?;
    Ok(periodes
        .iter()
        .map(|p| {
            let dedans = |jour: NaiveDate| p.debut <= jour && jour <= p.fin;
            let mut factures: Vec<AutreFacture> = lignes
                .iter()
                .filter(|(_, _, _, contact, date, echeance, compte)| {
                    *contact == p.contact_id
                        && (dedans(*date) || echeance.is_some_and(dedans))
                        && compte.or(defaut).is_some_and(|c| p.comptes.contains(&c))
                })
                .map(|(id, numero, statut, ..)| AutreFacture {
                    id: *id,
                    invoice_number: numero.clone(),
                    status: statut.clone(),
                })
                .collect();
            factures.dedup();
            factures
        })
        .collect())
}
