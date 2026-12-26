//! Éligibilité des factures aux rappels débiteurs (Story 21-5a, #231).
//!
//! Détermine, pour une company, la liste des factures « à rappeler » avec leur niveau
//! courant, prochain niveau, état terminal et date du dernier rappel.
//!
//! **Approche** : le SQL récupère les candidates brutes (factures `validated`/impayées/
//! non-suspendues, avec `due_date`, jointes au contact et à l'agrégat des rappels
//! non-annulés) ; la logique de déclenchement par date est faite en Rust. Le jour du
//! test est la date du jour **de Zurich**, passée par l'appelant (Story 35-5b, #929),
//! la même que celle du filtre « échues » de `due_dates_summary` ; le jour du dernier
//! rappel (`MAX(sent_at)`, un instant UTC) est lu à Zurich par la même fonction,
//! `kesh_core::horloge::jour_suisse` — jamais deux horloges mêlées. Cela évite
//! l'arithmétique de dates + sous-requêtes NULL fragiles en SQL.
//!
//! **Garde « dunning désactivé » (C1/D7)** : si la company a 0 niveau configuré (table
//! `dunning_levels` vidée volontairement, `seeded_at` non-NULL → seed lazy no-op), la
//! liste est **vide** — aucune facture candidate ni terminale (pas de résurrection).
//!
//! **Une seule règle de date** (Story 118-8, #2272) : [`next_reminder_due_on`], que le lot de
//! rappels appelle aussi, pour refuser ce que la liste ne montrerait pas.

use crate::entities::DunningLevel;
use crate::errors::{DbError, map_db_error};
use crate::repositories::{company_dunning_settings, dunning_levels};
use chrono::{Duration, NaiveDate, NaiveDateTime};
use kesh_core::horloge::jour_suisse;
use sqlx::MySqlPool;

/// Une facture candidate au rappel (ou en état terminal), avec le contexte de contact.
#[derive(Debug, Clone)]
pub struct ReminderCandidate {
    pub invoice_id: i64,
    pub invoice_number: Option<String>,
    pub due_date: NaiveDate,
    pub contact_id: i64,
    pub contact_name: String,
    /// `true` si le contact a une adresse e-mail non vide (cochable pour l'envoi lot, 21-6).
    pub has_email: bool,
    /// Niveau courant = MAX(level_number) des rappels non-annulés (0 si aucun).
    pub current_level: i16,
    /// Prochain niveau à envoyer (plus petit `level_number > current_level`), `None` si terminal.
    pub next_level: Option<i16>,
    /// `true` si le dernier niveau configuré est atteint (fin de cycle visible, item 9).
    pub terminal: bool,
    /// Date/heure du dernier rappel non-annulé (`None` si aucun).
    pub last_reminder_at: Option<NaiveDateTime>,
}

#[derive(sqlx::FromRow)]
struct CandidateRow {
    invoice_id: i64,
    invoice_number: Option<String>,
    due_date: NaiveDate,
    contact_id: i64,
    contact_name: String,
    contact_email: Option<String>,
    current_level: i64,
    last_reminder_at: Option<NaiveDateTime>,
}

/// `date + jours`, ou `None` si la durée ou la date sort de la plage de `chrono` (#949) :
/// `Duration::days` et l'opérateur `+` paniquent hors plage, ce qu'une valeur déjà en base
/// (insérée hors route, avant la borne de saisie) ne doit jamais provoquer.
fn plus_jours(date: NaiveDate, jours: i64) -> Option<NaiveDate> {
    Duration::try_days(jours).and_then(|d| date.checked_add_signed(d))
}

/// La première date, au jour de Zurich, où le prochain rappel d'une facture est dû ; il l'est dès ce
/// jour-là. La règle de la liste **et** du lot (Story 118-8, #2272) :
///
/// - jamais rappelée (`current_level == 0`) : échéance + grâce + délai du niveau 1 ;
/// - déjà rappelée : jour de Zurich du dernier rappel non annulé, tous niveaux et tous canaux, + délai
///   du niveau suivant.
///
/// `None` si aucune date ne se calcule : pas d'échéance (la liste écarte une telle facture, même déjà
/// rappelée), pas de niveau suivant, ou délai hors plage. Le rappel n'est alors jamais dû.
pub fn next_reminder_due_on(
    due_date: Option<NaiveDate>,
    grace_period_days: i32,
    levels: &[DunningLevel],
    current_level: i16,
    last_reminder_at: Option<NaiveDateTime>,
) -> Option<NaiveDate> {
    let due_date = due_date?;
    let delay_of = |ln: i16| -> i64 {
        levels
            .iter()
            .find(|l| l.level_number == ln)
            .map_or(0, |l| i64::from(l.delay_days))
    };
    let next_level = levels
        .iter()
        .map(|l| l.level_number)
        .filter(|ln| *ln > current_level)
        .min()?;
    if current_level == 0 {
        // `level_number` contigu 1-based (D5) → le niveau 1 existe dès que la config est non vide.
        // Somme en `i64` et addition gardée : une ligne déjà en base au-delà de la borne de
        // saisie (#949) ne fait pas paniquer `chrono` ; sa facture n'est jamais éligible.
        plus_jours(due_date, i64::from(grace_period_days) + delay_of(1))
    } else {
        plus_jours(
            jour_suisse(last_reminder_at?.and_utc()),
            delay_of(next_level),
        )
    }
}

/// Retourne les factures à rappeler pour une company (déclenche le seed lazy des
/// niveaux par défaut si la company n'a jamais été seedée). Vide si dunning désactivé.
///
/// `aujourd_hui` est la date du jour de Zurich, lue par l'appelant (Story 35-5b, #929).
pub async fn list_reminder_candidates(
    pool: &MySqlPool,
    company_id: i64,
    aujourd_hui: NaiveDate,
) -> Result<Vec<ReminderCandidate>, DbError> {
    // Seed lazy « au premier accès / 1re évaluation » (no-op si déjà seedé OU vidé
    // volontairement — `seeded_at` non-NULL). Transaction courte dédiée.
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let settings = company_dunning_settings::ensure_seeded_in_tx(&mut tx, company_id).await?;
    tx.commit().await.map_err(map_db_error)?;

    // Config des niveaux (level_number → delay_days). Garde C1 : 0 niveau → liste vide.
    let levels = dunning_levels::list_all_by_company(pool, company_id).await?;
    if levels.is_empty() {
        return Ok(Vec::new());
    }
    let grace = settings.grace_period_days;

    let rows = sqlx::query_as::<_, CandidateRow>(
        "SELECT i.id AS invoice_id, i.invoice_number AS invoice_number, i.due_date AS due_date, \
                c.id AS contact_id, c.name AS contact_name, c.email AS contact_email, \
                CAST(COALESCE(ra.current_level, 0) AS SIGNED) AS current_level, \
                ra.last_reminder_at AS last_reminder_at \
         FROM invoices i \
         JOIN contacts c ON c.id = i.contact_id \
         LEFT JOIN ( \
             SELECT invoice_id, MAX(level_number) AS current_level, MAX(sent_at) AS last_reminder_at \
             FROM invoice_reminders \
             WHERE company_id = ? AND cancelled_at IS NULL \
             GROUP BY invoice_id \
         ) ra ON ra.invoice_id = i.id \
         WHERE i.company_id = ? \
           AND i.status = 'validated' \
           AND i.paid_at IS NULL \
           AND i.dunning_paused_at IS NULL \
           AND i.due_date IS NOT NULL \
         ORDER BY c.name, c.id, i.due_date, i.id",
    )
    .bind(company_id)
    .bind(company_id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)?;

    let mut candidates = Vec::new();
    for row in rows {
        let current_level = row.current_level as i16;
        let next_level = levels
            .iter()
            .map(|l| l.level_number)
            .filter(|ln| *ln > current_level)
            .min();
        // Terminal : au moins un rappel envoyé et aucun niveau supérieur configuré.
        let terminal = current_level >= 1 && next_level.is_none();

        let due = next_reminder_due_on(
            Some(row.due_date),
            grace,
            &levels,
            current_level,
            row.last_reminder_at,
        )
        .is_some_and(|trigger| aujourd_hui >= trigger);

        if due || terminal {
            let has_email = row
                .contact_email
                .as_deref()
                .map(str::trim)
                .is_some_and(|e| !e.is_empty());
            candidates.push(ReminderCandidate {
                invoice_id: row.invoice_id,
                invoice_number: row.invoice_number,
                due_date: row.due_date,
                contact_id: row.contact_id,
                contact_name: row.contact_name,
                has_email,
                current_level,
                next_level,
                terminal,
                last_reminder_at: row.last_reminder_at,
            });
        }
    }

    Ok(candidates)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Délais 10, 7 et 3, différents exprès.
    fn niveaux() -> Vec<DunningLevel> {
        [(1, 10), (2, 7), (3, 3)]
            .into_iter()
            .map(|(level_number, delay_days)| niveau(level_number, delay_days))
            .collect()
    }

    fn niveau(level_number: i16, delay_days: i32) -> DunningLevel {
        let instant = "2026-01-01T00:00:00".parse().unwrap();
        DunningLevel {
            id: i64::from(level_number),
            company_id: 1,
            level_number,
            delay_days,
            fee_amount: rust_decimal::Decimal::ZERO,
            version: 1,
            created_at: instant,
            updated_at: instant,
        }
    }

    fn jour(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn premier_rappel_echeance_plus_grace_plus_delai_du_niveau_1() {
        assert_eq!(
            next_reminder_due_on(Some(jour("2026-05-14")), 5, &niveaux(), 0, None),
            Some(jour("2026-05-29"))
        );
    }

    #[test]
    fn niveau_suivant_jour_de_zurich_du_dernier_rappel_plus_son_delai() {
        // 22 h 30 UTC le 1er juin : le 2 juin à Zurich. Délai du niveau 2 (7), sans la grâce.
        let dernier = "2026-06-01T22:30:00".parse().unwrap();
        assert_eq!(
            next_reminder_due_on(Some(jour("2026-05-14")), 5, &niveaux(), 1, Some(dernier)),
            Some(jour("2026-06-09"))
        );
    }

    #[test]
    fn aucune_date_sans_echeance_sans_niveau_suivant_ou_hors_plage() {
        let dernier = Some("2026-06-01T10:00:00".parse().unwrap());
        let echeance = Some(jour("2026-05-14"));
        assert_eq!(next_reminder_due_on(None, 5, &niveaux(), 0, None), None);
        assert_eq!(next_reminder_due_on(None, 5, &niveaux(), 1, dernier), None);
        assert_eq!(
            next_reminder_due_on(echeance, 5, &niveaux(), 3, dernier),
            None
        );
        assert_eq!(next_reminder_due_on(echeance, 5, &[], 0, None), None);
        assert_eq!(
            next_reminder_due_on(echeance, i32::MAX, &[niveau(1, i32::MAX)], 0, None),
            None
        );
    }
}
