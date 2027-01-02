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
//!   chaque rôle (AC-7) ;
//! - [`ecritures_de_decompte`] (Story tva4b-2) : les écritures de décompte de la
//!   société datées de la période — vivantes, annulées et leurs
//!   contre-passations —, chacune avec le décompte qu'elle porte. Requête
//!   **séparée** de celle des lignes (C-2-8) : une ligne du grand livre n'a pas
//!   à connaître les décomptes ; le service pose la marque par
//!   `marquer_les_ecritures_de_decompte` (`kesh-core`).
//!
//! **Une seule connexion** : le service (`kesh-api`, `services/concordance_tva`)
//! passe la connexion de son instantané de lecture à chaque lecture.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use chrono::NaiveDate;
use kesh_core::accounting::balance::Journal;
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_concordance::{
    ComptesDesignes, EcritureDeDecompte, EtatDEcritureDeDecompte, LigneDeConcordance,
    ReferenceDeDecompte, TvaDeLaLigne,
};
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::accounting::vat_returns::VatReturnKind;
use kesh_core::accounting::vat_settings::VatPeriodicity;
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
                c.jurisdiction AS vat_jurisdiction, l.vat_role, l.vat_group, l.vat_base_amount, \
                CAST(l.vat_group IS NOT NULL AND EXISTS (SELECT 1 FROM journal_entry_lines d \
                    WHERE d.entry_id = l.entry_id AND d.vat_group = l.vat_group \
                      AND d.vat_role = 'tax_deferred' AND d.vat_base_amount IS NOT NULL) \
                    AS SIGNED) AS groupe_de_transfert \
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
    /// Story 87-2a (revue de code P1, M-1) — le groupe de la ligne porte une ligne
    /// `tax_deferred` à base déclarée (groupe de transfert).
    groupe_de_transfert: i64,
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
                groupe_de_transfert: self.groupe_de_transfert != 0,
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

/// Les branches de [`ecritures_de_decompte`] : `(état, jointure qui mène de
/// l'écriture `je` au décompte `vr`)`. L'état est lié par son rang dans
/// `EtatDEcritureDeDecompte::ALL` (`live`, `cancelled`, `reversal`). Filtre de
/// société sur **chaque** table jointe (KF-002) : les clés étrangères ne visent
/// que l'écriture ou le décompte, si bien que le schéma admet une ligne d'une
/// société qui nomme l'écriture d'une autre.
const BRANCHES_DES_ECRITURES_DE_DECOMPTE: [(EtatDEcritureDeDecompte, &str); 3] = [
    (
        EtatDEcritureDeDecompte::Live,
        "JOIN vat_returns vr ON vr.settlement_entry_id = je.id \
         AND vr.company_id = je.company_id",
    ),
    (
        EtatDEcritureDeDecompte::Cancelled,
        "JOIN vat_return_settlement_cancellations c ON c.journal_entry_id = je.id \
         AND c.company_id = je.company_id \
         JOIN vat_returns vr ON vr.id = c.vat_return_id AND vr.company_id = je.company_id",
    ),
    (
        EtatDEcritureDeDecompte::Reversal,
        "JOIN vat_return_settlement_cancellations c ON c.reversal_entry_id = je.id \
         AND c.company_id = je.company_id \
         JOIN vat_returns vr ON vr.id = c.vat_return_id AND vr.company_id = je.company_id",
    ),
];

/// La requête de [`ecritures_de_decompte`] : réunion (`UNION ALL`, identifiants
/// seulement, aucun texte comparé) des trois branches, chacune bornée par
/// `je.company_id = ? AND je.entry_date BETWEEN ? AND ?`.
fn requete_des_ecritures_de_decompte() -> String {
    let branches: Vec<String> = BRANCHES_DES_ECRITURES_DE_DECOMPTE
        .iter()
        .map(|(etat, jointure)| {
            let rang = EtatDEcritureDeDecompte::ALL
                .iter()
                .position(|e| e == etat)
                .expect("l'état d'une branche vient de la liste fermée ALL");
            format!(
                "SELECT je.id AS entry_id, CAST({rang} AS SIGNED) AS state, \
                        {COLONNES_DE_LA_REFERENCE} \
                 FROM journal_entries je {jointure} \
                 WHERE je.company_id = ? AND je.entry_date BETWEEN ? AND ?"
            )
        })
        .collect();
    format!(
        "{} ORDER BY entry_id, state, vat_return_id",
        branches.join(" UNION ALL ")
    )
}

/// Les colonnes de `vat_returns vr` qui forment une [`ReferenceDeDecompte`], sous
/// les noms que lit [`ReferenceDeDecompteBrute`] (Story tva4b-6 : partagées avec
/// `vat_returns::find_settlement_ref_of_entry`).
pub(crate) const COLONNES_DE_LA_REFERENCE: &str = "vr.id AS vat_return_id, vr.year, vr.period, \
     vr.periodicity, vr.kind, vr.revision, vr.period_start, vr.period_end";

/// Une ligne `vat_returns` lue par [`COLONNES_DE_LA_REFERENCE`] — **seule**
/// conversion d'une ligne en [`ReferenceDeDecompte`] : la concordance
/// ([`ecritures_de_decompte`]) et le détail d'une écriture
/// (`vat_returns::find_settlement_ref_of_entry`, Story tva4b-6) la partagent.
#[derive(sqlx::FromRow)]
pub(crate) struct ReferenceDeDecompteBrute {
    vat_return_id: i64,
    year: i16,
    period: i16,
    periodicity: String,
    kind: String,
    revision: i32,
    period_start: NaiveDate,
    period_end: NaiveDate,
}

impl ReferenceDeDecompteBrute {
    /// La référence ; `DbError::Invariant` pour une période négative, une
    /// périodicité ou une sorte inconnues.
    pub(crate) fn lue(self) -> Result<ReferenceDeDecompte, DbError> {
        Ok(ReferenceDeDecompte {
            vat_return_id: self.vat_return_id,
            year: i32::from(self.year),
            period: u32::try_from(self.period).map_err(|_| {
                DbError::Invariant(format!(
                    "vat_returns {} : période négative",
                    self.vat_return_id
                ))
            })?,
            periodicity: self
                .periodicity
                .parse::<VatPeriodicity>()
                .map_err(DbError::Invariant)?,
            kind: self
                .kind
                .parse::<VatReturnKind>()
                .map_err(DbError::Invariant)?,
            revision: self.revision,
            period_start: self.period_start,
            period_end: self.period_end,
        })
    }
}

/// Une ligne de la requête de [`ecritures_de_decompte`].
#[derive(sqlx::FromRow)]
struct EcritureDeDecompteBrute {
    entry_id: i64,
    state: i64,
    #[sqlx(flatten)]
    reference: ReferenceDeDecompteBrute,
}

impl EcritureDeDecompteBrute {
    fn lue(self) -> Result<(i64, EcritureDeDecompte), DbError> {
        let state = usize::try_from(self.state)
            .ok()
            .and_then(|i| EtatDEcritureDeDecompte::ALL.get(i).copied())
            .ok_or_else(|| {
                DbError::Invariant(format!(
                    "écriture de décompte {} : état illisible {}",
                    self.entry_id, self.state
                ))
            })?;
        Ok((
            self.entry_id,
            EcritureDeDecompte {
                vat_return: self.reference.lue()?,
                state,
            },
        ))
    }
}

/// Les écritures de décompte de la société datées de `du` à `au` (bornes
/// incluses), par identifiant d'écriture (Story tva4b-2, AC-1) — l'ensemble D :
///
/// - **vivante** (`live`) : désignée par `vat_returns.settlement_entry_id`, quels
///   que soient la sorte (`initial`, `correction`, `annual`) et le statut du
///   décompte (`filed`, `reopened`, `superseded`) ;
/// - **annulée** (`cancelled`) : nommée par
///   `vat_return_settlement_cancellations.journal_entry_id` (C-0-11) ;
/// - **inverse** (`reversal`) : sa contre-passation, nommée par
///   `vat_return_settlement_cancellations.reversal_entry_id`.
///
/// Chacune porte son décompte ([`ReferenceDeDecompte`]). **Une** requête, trois
/// branches réunies (voir `BRANCHES_DES_ECRITURES_DE_DECOMPTE`), filtre de
/// société sur chaque table. Les rôles des comptes et la juridiction ne s'y
/// écrivent pas : la règle de la ligne est celle de `kesh-core`. Ce module
/// n'écrit jamais `vat_return_settlement_cancellations` (tva4b-1 seule).
///
/// **Invariant** : une écriture n'est rendue qu'**une fois**. Rendue deux fois
/// — vivante et annulée, annulée et inverse (le schéma ne l'interdit pas : deux
/// `UNIQUE` distincts), ou désignée par deux décomptes (interdit par
/// `uq_vat_returns_settlement_entry` ; défense en profondeur) —, c'est un
/// [`DbError::Invariant`] qui nomme l'écriture et les deux décomptes, jamais un
/// choix silencieux (`inserer_sans_collision`, C-2-14).
pub async fn ecritures_de_decompte<'e, E>(
    executor: E,
    company_id: i64,
    du: NaiveDate,
    au: NaiveDate,
) -> Result<HashMap<i64, EcritureDeDecompte>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let sql = requete_des_ecritures_de_decompte();
    let mut requete =
        sqlx::query_as::<_, EcritureDeDecompteBrute>(sqlx::AssertSqlSafe(sql.as_str()));
    for _ in BRANCHES_DES_ECRITURES_DE_DECOMPTE {
        requete = requete.bind(company_id).bind(du).bind(au);
    }
    let lignes = requete.fetch_all(executor).await.map_err(map_db_error)?;
    let mut ensemble = HashMap::with_capacity(lignes.len());
    for l in lignes {
        let (entry_id, ecriture) = l.lue()?;
        inserer_sans_collision(&mut ensemble, entry_id, ecriture)?;
    }
    Ok(ensemble)
}

/// Insère l'écriture de décompte `entry_id` ; si elle y est déjà, la carte
/// garde la première et rend un [`DbError::Invariant`] qui nomme l'écriture et
/// les deux décomptes avec leurs états (C-2-14).
fn inserer_sans_collision(
    ensemble: &mut HashMap<i64, EcritureDeDecompte>,
    entry_id: i64,
    ecriture: EcritureDeDecompte,
) -> Result<(), DbError> {
    match ensemble.entry(entry_id) {
        Entry::Vacant(v) => {
            v.insert(ecriture);
            Ok(())
        }
        Entry::Occupied(o) => Err(DbError::Invariant(format!(
            "journal_entries {entry_id} : écriture de décompte rendue deux fois \
             (décompte {} {}, décompte {} {})",
            o.get().vat_return.vat_return_id,
            o.get().state,
            ecriture.vat_return.vat_return_id,
            ecriture.state
        ))),
    }
}

#[cfg(test)]
mod tests {
    //! Tests sans base (11 bis de la fiche tva4b-2) ; la lecture elle-même est
    //! éprouvée dans `tests/vat_concordance_repository.rs`.
    use super::*;

    fn ecriture(vat_return_id: i64, state: EtatDEcritureDeDecompte) -> EcritureDeDecompte {
        let jour = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        EcritureDeDecompte {
            vat_return: ReferenceDeDecompte {
                vat_return_id,
                year: 2026,
                period: 1,
                periodicity: VatPeriodicity::Quarterly,
                kind: VatReturnKind::Initial,
                revision: 1,
                period_start: jour,
                period_end: jour,
            },
            state,
        }
    }

    /// Test 11 bis (M11) : les trois formes de collision.
    #[test]
    fn collision_dans_l_ensemble_est_un_invariant() {
        use EtatDEcritureDeDecompte::*;
        for (premiere, seconde) in [
            (ecriture(1, Live), ecriture(1, Cancelled)),
            (ecriture(1, Cancelled), ecriture(1, Reversal)),
            (ecriture(1, Live), ecriture(2, Live)),
        ] {
            let mut carte = HashMap::new();
            inserer_sans_collision(&mut carte, 10, premiere.clone()).unwrap();
            inserer_sans_collision(&mut carte, 11, seconde.clone()).unwrap();
            let Err(DbError::Invariant(m)) =
                inserer_sans_collision(&mut carte, 10, seconde.clone())
            else {
                panic!("collision non signalée");
            };
            assert!(m.contains("journal_entries 10"), "{m}");
            assert!(
                m.contains(&format!(
                    "décompte {} {}",
                    premiere.vat_return.vat_return_id, premiere.state
                )) && m.contains(&format!(
                    "décompte {} {}",
                    seconde.vat_return.vat_return_id, seconde.state
                )),
                "{m}"
            );
            assert_eq!(carte[&10], premiere, "la première entrée reste");
        }
    }

    /// La requête : trois branches, trois paramètres chacune, filtre de société
    /// sur chaque table jointe (M6).
    #[test]
    fn la_requete_porte_ses_filtres() {
        let sql = requete_des_ecritures_de_decompte();
        assert_eq!(
            sql.matches('?').count(),
            3 * BRANCHES_DES_ECRITURES_DE_DECOMPTE.len()
        );
        assert_eq!(sql.matches(" UNION ALL ").count(), 2);
        assert_eq!(sql.matches("vr.company_id = je.company_id").count(), 3);
        assert_eq!(sql.matches("c.company_id = je.company_id").count(), 2);
        assert_eq!(sql.matches("WHERE je.company_id = ?").count(), 3);
        for (rang, etat) in EtatDEcritureDeDecompte::ALL.iter().enumerate() {
            assert!(
                BRANCHES_DES_ECRITURES_DE_DECOMPTE
                    .iter()
                    .any(|(e, _)| e == etat),
                "{etat} sans branche"
            );
            assert!(sql.contains(&format!("CAST({rang} AS SIGNED) AS state")));
        }
    }
}
