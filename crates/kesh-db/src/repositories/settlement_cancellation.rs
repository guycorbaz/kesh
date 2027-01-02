//! Ce qui empêche d'annuler une pièce en contre-passant son écriture — la
//! **queue commune** (Story 25-3-a-1, #414).
//!
//! ⛔ **Pourquoi un module à part.** Annuler un règlement contre-passe son
//! écriture ; ce qui peut l'empêcher tient pour l'essentiel à cette **écriture**
//! — son exercice, son rapprochement bancaire, ses comptes, l'exercice du jour
//! où la contre-passation serait datée —, et non à la pièce qui la possède. Le
//! règlement client (ligne `invoice_settlements`), le règlement fournisseur
//! (colonnes de `supplier_invoices`, Story 25-3-a-2), le dé-rapprochement
//! (Story 25-3-b) **et l'annulation d'une facture fournisseur, sur son
//! écriture d'ACHAT** (Story 25-3-c, #454) ont chacun leur **tête** propre,
//! mais partagent **cette** queue. Une seconde précédence pour le même socle
//! divergerait : la spec a déjà dû corriger une fois l'ordre des deux derniers
//! rangs. ⚠️ Le nom du module et de la fonction disent « règlement » par
//! histoire : la queue ne lit rien de la pièce.

use chrono::NaiveDate;
use sqlx::MySqlConnection;

use crate::errors::{DbError, ReversalBlocker, SettlementCancelBlocker, map_db_error};
use crate::repositories::journal_entries::{CancellationDating, ReversalDateVerdict};
use crate::repositories::{fiscal_years, journal_entries, letterings};

/// Un motif d'annulation refusée : le motif, l'identifiant de la pièce qui le
/// porte (la transaction bancaire au rang 3), et son étiquette lisible (le
/// numéro du compte archivé au rang 4).
pub type SettlementCancelHit = (SettlementCancelBlocker, Option<i64>, Option<String>);

/// Les rangs 2 à 5 de [`SettlementCancelBlocker`], dont le 2 bis (Story
/// 15-1a2-0), évalués sur l'écriture
/// `entry_id` — celle d'un **règlement**, d'un **rapprochement**, ou l'écriture
/// d'**achat** d'une facture fournisseur qu'on annule (Story 25-3-c) — le
/// premier qui s'applique, ou `None`.
///
/// ⚠️ **Rang 2 bis — le lettrage de pièce figé par la période** (Story
/// 15-1a2-0, #518) : une ligne de l'écriture examinée appartient à un groupe
/// d'origine `document` dont aucune ligne n'est en période ouverte
/// ([`letterings::document_group_frozen_by_periods`]). Lu **sans verrou** (les
/// lignes du groupe, les exercices autres que celui de l'écriture examinée, la
/// borne) : un `lock_books`, ou la clôture d'un autre exercice du groupe ou
/// d'un exercice postérieur, validé entre cette lecture et le `COMMIT` laisse
/// passer l'annulation — la tolérance qu'a déjà une écriture créée pendant la
/// pose du verrou. **Dormant** tant qu'aucun groupe `document` n'existe
/// (15-1a2-i).
///
/// ⚠️ **Rangs 4 et 5 dans l'ordre RÉEL du socle** : `reverse_in_tx` contrôle
/// les comptes archivés (étape 3) avant l'exercice du jour (étape 4). Les
/// annoncer dans l'autre ordre ferait dire un motif à l'écran et en refuser un
/// autre au clic.
///
/// ⚠️ **Le verrou de période** (24-4c) dépend de la **datation** (Story 53-6a,
/// #1674, D5) :
/// - sous [`CancellationDating::OriginDate`] (le dé-rapprochement, et depuis la
///   Story 63-1 — #1752, #1753, #1754 — les gestes depuis la fiche : règlement,
///   solde, paiement et facture fournisseur), la
///   contre-passation est datée de l'écriture examinée : une écriture **sous la
///   borne** (seuil inclusif) est refusée — rang `PeriodLocked`, à la place du
///   rang 5, qui y est inatteignable (l'exercice de l'écriture, ouvert au rang
///   2, couvre sa date). La borne et la date sont lues **sans verrou**, même
///   tolérance que l'étape 0-bis du socle ; la borne voyage en étiquette.
///   Cette tolérance vaut désormais **pour une écriture du passé** : avant la
///   53-6a, la contre-passation du dé-rapprochement, datée du jour, ne tombait
///   jamais sous une borne (strictement antérieure au jour) ; datée de
///   l'écriture, elle peut entrer dans une période dont le verrou est posé dans
///   le même instant — la tolérance de toute saisie antidatée, sans remède
///   attendu (revue P1, L13) ;
/// - sous [`CancellationDating::Today`], il n'est **pas** évalué — limite
///   assumée : il se contrôle au clic (`PERIOD_LOCKED`, 400). Une borne ne peut
///   pas être future ; seule une borne égale au jour l'atteindrait.
///   ⚠️ **Inatteignable en production depuis la Story 63-1** (D7) : plus aucun
///   lecteur ni geste d'annulation ne passe `Today` à cette queue ; le bras et
///   le rang 5 restent pour l'exhaustivité des `match` et les tests de
///   précédence, leur retrait est l'issue #1759.
///
/// ⚠️ **Angle mort assumé — l'exercice de la contre-passation suivi d'un
/// exercice clos** (Story 15-12b, #543, C120 ; rang tracé par l'issue
/// **#568**). Le rang 5 (sous `Today`) contrôle qu'un exercice **ouvert** couvre
/// le jour où la contre-passation serait datée, et le rang 2 (sous
/// `OriginDate`) que l'exercice de l'écriture est ouvert ; ni l'un ni l'autre ne
/// contrôle qu'**aucun exercice postérieur à celui de la contre-passation n'est
/// clos**. Dans cet état hérité (sous `Today`, l'exercice du jour suivi d'un
/// exercice futur clôturé d'avance ; sous `OriginDate`, un exercice ouvert
/// suivi d'un exercice clos), ce prédicteur rend `None` — l'écran annonce
/// l'annulation possible — et le clic est refusé par le filet de
/// `journal_entries::create_in_tx_inner` (`400 LATER_FISCAL_YEAR_CLOSED`, dont
/// le message porte sa propre marche à suivre). Même nature que la limite
/// précédente : un refus du socle, au clic, que la lecture ne reproduit pas.
/// Fixé, pour chaque datation, par `predicteur_muet_sous_un_exercice_futur_clos`
/// et `…_a_la_date_de_l_origine` (`kesh-db/tests/filet_bilan_clos.rs`), qui
/// rougiront le jour où le rang sera ajouté.
///
/// **Lecture seule** : aucun verrou n'est posé ici. ⛔ **Un geste qui s'en sert
/// pour REFUSER doit donc verrouiller avant** — la pièce, puis l'écriture de
/// règlement **et son exercice** (`… JOIN fiscal_years … FOR UPDATE`) : sans ce
/// dernier verrou, une clôture validée entre la lecture du rang 2 et la
/// contre-passation passerait inaperçue, le socle ne verrouillant l'exercice de
/// l'origine qu'APRÈS (passe 1 de revue de code, 25-3-a-1). Patron :
/// `invoice_settlements_write::cancel_settlement_in_tx`, étape 2-bis.
///
/// ⛔ **L'exemption étroite du rang 3** (`unlinking`, Story 25-3-b) : le
/// dé-rapprochement de la transaction `unlinking` défait **ce** lien-là —
/// il ne peut donc pas en être empêché. Le rang 3 ne tient alors que si une
/// **autre** transaction pointe la même écriture, lue par une requête dédiée :
/// l'identifiant que rend `reversal_blockers` est le **plus petit** des
/// transactions qui pointent l'écriture (un seul par type, Story 15-1b-0), et
/// « c'est celui qu'on défait » ne prouverait pas qu'il n'y en a pas
/// d'autre. Les annulations de règlement passent `None` : leur comportement
/// est inchangé.
///
/// `dating` (Story 53-6a, #1674) : la datation que la contre-passation recevra
/// **aussi** — `OriginDate` (rang `PeriodLocked`, ci-dessus), seule employée en
/// production depuis la Story 63-1, ou `Today(jour)` (Story 35-5a0 : le rang 5
/// juge l'exercice du jour même où elle serait datée ; tests seulement, #1759).
///
/// Écriture introuvable (ou d'une autre société) → [`DbError::NotFound`].
pub async fn settlement_entry_cancel_blocker(
    conn: &mut MySqlConnection,
    company_id: i64,
    entry_id: i64,
    unlinking: Option<i64>,
    dating: CancellationDating,
) -> Result<Option<SettlementCancelHit>, DbError> {
    // Rang 2 — l'exercice de l'écriture EXAMINÉE (règlement, rapprochement ou
    // achat), non celui du jour.
    // Patron : `journal_entries::delete_in_tx`, qui lit `fy.status` joint par
    // `fiscal_year_id`. La date de l'écriture, même ligne, sans verrou de plus,
    // pour le rang `PeriodLocked` (Story 53-6a).
    let row: Option<(String, NaiveDate)> = sqlx::query_as(
        "SELECT fy.status, je.entry_date FROM journal_entries je \
         JOIN fiscal_years fy ON fy.id = je.fiscal_year_id \
         WHERE je.id = ? AND je.company_id = ?",
    )
    .bind(entry_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let (status, entry_date) = row.ok_or(DbError::NotFound)?;
    if status == "Closed" {
        return Ok(Some((
            SettlementCancelBlocker::FiscalYearClosed,
            None,
            None,
        )));
    }

    // Rang 2 bis — le lettrage de pièce figé par la période (Story 15-1a2-0) :
    // après le rang 2 (même remède, motif propre), avant le rang 3 (le
    // dé-rapprochement serait refusé par ce même rang).
    if letterings::document_group_frozen_by_periods(&mut *conn, company_id, entry_id)
        .await?
        .is_some()
    {
        return Ok(Some((
            SettlementCancelBlocker::DocumentLetteringInClosedPeriods,
            None,
            None,
        )));
    }

    // Rangs 3 et 4 — lus dans le recensement du socle, pour ne pas en écrire
    // un second. ⚠️ Les motifs de PROPRIÉTÉ (règlement, facture fournisseur…)
    // y figurent aussi : ils sont ignorés ici, c'est l'autorité du geste qui
    // les lève.
    let blockers = journal_entries::reversal_blockers(&mut *conn, company_id, entry_id).await?;
    let matched = match unlinking {
        None => blockers
            .iter()
            .find(|(b, _, _)| *b == ReversalBlocker::MatchedBankTransaction)
            .map(|(_, bank_transaction_id, _)| *bank_transaction_id),
        // Story 39-11c (amendement A-2) : une autre ligne du même paiement de
        // prestataire (paiement par carte Wise groupé) n'empêche pas — elle
        // revient en attente avec celle qu'on défait (`cancel_in_tx`, 5 bis).
        Some(unlinked) => sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!(
            "SELECT bt.id FROM bank_transactions bt \
             JOIN bank_accounts ba ON ba.id = bt.bank_account_id \
             WHERE bt.company_id = ? AND bt.matched_entry_id = ? AND bt.id <> ? \
               AND NOT (bt.status = 'reconciled' AND {}) ORDER BY bt.id LIMIT 1",
            super::reconciliation_cancel::PROVIDER_GROUP_SIBLING
        )))
        .bind(company_id)
        .bind(entry_id)
        .bind(unlinked)
        .bind(unlinked)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_db_error)?
        .map(Some),
    };
    if let Some(bank_transaction_id) = matched {
        return Ok(Some((
            SettlementCancelBlocker::MatchedBankTransaction,
            bank_transaction_id,
            None,
        )));
    }
    if let Some((_, _, account_number)) = blockers
        .iter()
        .find(|(b, _, _)| *b == ReversalBlocker::AccountArchived)
    {
        return Ok(Some((
            SettlementCancelBlocker::AccountArchived,
            None,
            account_number.clone(),
        )));
    }

    // Rang `VatPeriodFiled` (Story 85-5, revue de code P3, M1) — la
    // contre-passation recopie les attributs de TVA (`reverse_in_tx`) ; datée
    // d'une période de TVA déposée, le socle la refuserait (étape 1-tva). La
    // fonction même de la décision des diminutions, en lecture `Conseil` ; sans
    // ligne codée, rien n'est lu. Avant le verrou de période, comme dans le
    // socle ; après les comptes archivés par héritage de la queue (dans le
    // socle, l'étape 1-tva précède la validation des comptes : les deux refus
    // existent, seul celui qui parle le premier diffère).
    // Sous la datation de l'origine seulement, la seule que la production passe
    // à la queue depuis la Story 63-1 (D7). Sous la datation du jour (tests de
    // la queue seulement), le rang n'est pas annoncé ; il disparaîtra avec elle
    // (issue #1759).
    if dating == CancellationDating::OriginDate
        && let Some(hit) = rang_periode_tva_deposee(conn, company_id, entry_id, entry_date).await?
    {
        return Ok(Some(hit));
    }

    match dating {
        // Rang `PeriodLocked` (Story 53-6a, D5) — la contre-passation serait
        // datée de l'écriture examinée : sous la borne, le socle la refuserait
        // (`create_in_tx_inner`, étape 1-bis). Même règle, même seuil inclusif :
        // `journal_entries::cancellation_date_verdict`. Lecture ordinaire de la
        // borne, comme l'étape 0-bis du socle.
        CancellationDating::OriginDate => {
            let books_locked_through: Option<NaiveDate> =
                sqlx::query_scalar("SELECT books_locked_through FROM companies WHERE id = ?")
                    .bind(company_id)
                    .fetch_optional(&mut *conn)
                    .await
                    .map_err(map_db_error)?
                    .flatten();
            // L'exercice est ouvert (rang 2 passé) : le verdict ne peut plus
            // dire `FiscalYearClosed`.
            if let ReversalDateVerdict::PeriodLocked { locked_through, .. } =
                journal_entries::cancellation_date_verdict(
                    dating,
                    entry_date,
                    false,
                    books_locked_through,
                )
            {
                return Ok(Some((
                    SettlementCancelBlocker::PeriodLocked,
                    None,
                    Some(locked_through.to_string()),
                )));
            }
        }
        // Rang 5 — l'exercice où la contre-passation serait DATÉE : le jour,
        // comme dans le socle (la date reçue, Story 35-5a0). Inatteignable sous
        // `OriginDate` : l'exercice de l'écriture, ouvert, couvre sa date.
        // ⚠️ Inatteignable en production depuis la Story 63-1 (D7) : aucun
        // appelant ne passe plus `Today` ; gardé pour les tests (#1759).
        CancellationDating::Today(aujourd_hui) => {
            if !fiscal_years::has_open_covering_date(&mut *conn, company_id, aujourd_hui).await? {
                return Ok(Some((
                    SettlementCancelBlocker::NoOpenFiscalYearToday,
                    None,
                    None,
                )));
            }
        }
    }

    Ok(None)
}

/// Rang `VatPeriodFiled` de la queue (Story 85-5, revue de code P3, M1) :
/// l'écriture porte-t-elle une ligne codée, et la date de sa contre-passation
/// (`date`, celle de l'écriture) tombe-t-elle dans une période de TVA déposée ?
/// Jugé par **la fonction du refus** (`refuser_si_periode_tva_deposee`), en
/// lecture `Conseil` : la lecture de `cancellable` et le refus au clic lisent le
/// même gel. La période (`AAAA-MM-JJ/AAAA-MM-JJ`) voyage en étiquette.
async fn rang_periode_tva_deposee(
    conn: &mut MySqlConnection,
    company_id: i64,
    entry_id: i64,
    date: NaiveDate,
) -> Result<Option<SettlementCancelHit>, DbError> {
    let lignes_codees: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE jel.entry_id = ? AND je.company_id = ? AND jel.vat_code_id IS NOT NULL",
    )
    .bind(entry_id)
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let codee = lignes_codees > 0;
    match journal_entries::refuser_si_periode_tva_deposee(
        &mut *conn,
        company_id,
        date,
        &[],
        codee,
        journal_entries::Lecture::Conseil,
    )
    .await
    {
        Ok(()) => Ok(None),
        Err(DbError::VatPeriodFiled {
            period_start,
            period_end,
            ..
        }) => Ok(Some((
            SettlementCancelBlocker::VatPeriodFiled,
            None,
            Some(format!("{period_start}/{period_end}")),
        ))),
        Err(e) => Err(e),
    }
}
