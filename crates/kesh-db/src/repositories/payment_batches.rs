//! Repository des lots de paiement pain.001 (mode virement) — Story 12.3 (#191).
//!
//! Flux deux temps :
//! - [`create_batch`] : valide chaque facture (pattern batch `FailedProposal`),
//!   verrouille (`SELECT … FOR UPDATE` sur `supplier_invoices`), persiste le lot
//!   `generated` + ses items. AUCUNE écriture comptable. Génère le fichier
//!   pain.001 à la demande via [`generate_pain001_xml`].
//! - [`confirm_batch`] : poste les écritures de règlement de TOUTES les factures
//!   du lot dans UNE transaction atomique (réutilise `supplier_invoices::pay_in_tx`,
//!   guard-free), passe le lot `confirmed`. Pré-check du compte source archivé.
//! - [`cancel_batch`] : passe le lot `cancelled` (items conservés), déverrouille.

use rust_decimal::Decimal;
use sqlx::MySqlPool;

use crate::entities::{
    NewAuditLogEntry, NewPaymentBatch, PaymentBatch, PaymentBatchItem, SettlementChoice,
};
use crate::errors::{ClaimSide, DbError, SettlementBatchContext, map_db_error};
use crate::repositories::invoice_settlements::{self, ClaimSubject};
use crate::repositories::{audit_log, supplier_invoices};

/// Échec per-facture lors de la génération d'un lot (pattern `FailedProposal`).
#[derive(Debug, Clone)]
pub struct PaymentBatchFailedItem {
    pub supplier_invoice_id: i64,
    pub error_code: String,
    pub details: Option<serde_json::Value>,
}

/// Lot + ses items (résultat de lecture / création).
#[derive(Debug, Clone)]
pub struct PaymentBatchWithItems {
    pub batch: PaymentBatch,
    pub items: Vec<PaymentBatchItem>,
}

/// Résultat de `create_batch` : le lot créé (si au moins une facture acceptée)
/// + la liste des factures refusées per-facture.
#[derive(Debug, Clone)]
pub struct CreateBatchOutcome {
    pub batch: Option<PaymentBatchWithItems>,
    pub failed: Vec<PaymentBatchFailedItem>,
}

const BATCH_COLS: &str = "id, company_id, bank_account_id, status, requested_execution_date, \
    total_amount, msg_id, payment_info_id, confirmed_at, version, created_at, updated_at";
const ITEM_COLS: &str = "id, payment_batch_id, supplier_invoice_id, position, end_to_end_id, \
    amount, created_at";

/// Coordonnées d'une facture acceptée, retenues pour l'INSERT des items.
struct Accepted {
    supplier_invoice_id: i64,
    amount: Decimal,
}

async fn fetch_items(pool: &MySqlPool, batch_id: i64) -> Result<Vec<PaymentBatchItem>, DbError> {
    sqlx::query_as::<_, PaymentBatchItem>(&format!(
        "SELECT {ITEM_COLS} FROM payment_batch_items WHERE payment_batch_id = ? ORDER BY position"
    ))
    .bind(batch_id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)
}

/// Le verrouillage de tête de [`create_batch`] pour `n` factures (`n ≥ 1`) :
/// `n` marqueurs pour les identifiants, puis la société — public pour le test
/// de son plan (`EXPLAIN`, Story 30-1a, T-a12).
///
/// ⛔ **Les verrous InnoDB suivent l'ordre du PARCOURS, pas l'`ORDER BY`** : le
/// plan voulu est un parcours de la clé primaire (`range` sur `PRIMARY`), qui
/// verrouille dans l'ordre croissant des identifiants. **Épinglé par
/// `FORCE INDEX (PRIMARY)`** : sans lui, l'optimiseur de MariaDB 10.11 choisit
/// un index **couvrant** de la société (`idx_supplier_invoices_company_date`,
/// qui porte `id`) — constaté au développement sur quatre factures —, qui
/// verrouillerait toutes les factures de la société, dans un autre ordre. Le
/// test du plan (T-a12) le vérifie.
pub fn lock_invoices_sql(n: usize) -> String {
    format!(
        "SELECT id FROM supplier_invoices FORCE INDEX (PRIMARY) \
         WHERE id IN ({}) AND company_id = ? ORDER BY id FOR UPDATE",
        vec!["?"; n].join(", ")
    )
}

/// Crée un lot de paiement (génération). Pattern batch : chaque facture est
/// validée indépendamment ; les valides forment le lot `generated`.
///
/// ⛔ **Story 30-1a (#686, AC-a9) — les factures d'abord, toutes, par
/// identifiant croissant, avant toute lecture.** Deux créations concurrentes
/// sur la même facture : sans ce verrou de tête, la seconde faisait sa lecture
/// ordinaire du compte (étape (0)) — sa vue naissait —, attendait la facture,
/// puis lisait son appartenance à un lot dans cette vue d'avant le commit de la
/// première : la facture entrait dans **deux** lots `generated`, deux fichiers
/// pain.001, un double paiement. Désormais la vue naît après le dernier verrou
/// de facture, et voit tout lot commité par un concurrent qui tenait l'une
/// d'elles. L'ordre croissant supprime aussi l'interblocage de deux lots aux
/// factures croisées. L'ordre des verrous reste facture → compte (clé
/// étrangère de l'`INSERT payment_batches`) → articles.
///
/// ⚠️ **Prix** : un identifiant **absent** pose un verrou d'intervalle sur la
/// clé primaire ; un identifiant **existant d'une autre société** pose un
/// verrou d'**enregistrement** sur sa ligne (parcours de `PRIMARY` en
/// `REPEATABLE READ`, le filtre de société s'appliquant après) — préexistant,
/// la lecture verrouillante par facture de la validation faisant de même.
///
/// ⚠️ La garde repose sur « une lecture postérieure au dernier verrou voit le
/// dernier état commité » : vrai en MariaDB 10.11 (`innodb_snapshot_isolation
/// = OFF`) ; l'angle mort 11.6+ est tracé par #669.
///
/// Une liste **vide** ne pose aucun verrou (`IN ()` est une erreur de syntaxe)
/// et garde sa sortie : aucun lot, aucun refus. La route borne la liste à
/// [`super::reconciliation::MAX_IN_CLAUSE_IDS`] identifiants ; au-delà de
/// 65 535, la limite des paramètres liés rendrait une erreur de protocole.
pub async fn create_batch(
    pool: &MySqlPool,
    new: NewPaymentBatch,
    user_id: i64,
) -> Result<CreateBatchOutcome, DbError> {
    let NewPaymentBatch {
        company_id,
        bank_account_id,
        requested_execution_date,
        supplier_invoice_ids,
    } = new;

    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        // (−1) Story 30-1a (#686, AC-a9) — toutes les factures demandées,
        //      dédoublonnées, verrouillées par identifiant croissant AVANT toute
        //      lecture ordinaire (doc ci-dessus). Liste vide : aucun verrou.
        let mut a_verrouiller = supplier_invoice_ids.clone();
        a_verrouiller.sort_unstable();
        a_verrouiller.dedup();
        if !a_verrouiller.is_empty() {
            let sql = lock_invoices_sql(a_verrouiller.len());
            let mut q = sqlx::query(&sql);
            for id in &a_verrouiller {
                q = q.bind(id);
            }
            q.bind(company_id)
                .fetch_all(&mut *tx)
                .await
                .map_err(map_db_error)?;
        }

        // (0) Compte bancaire source : existe, company-scoped, non archivé, non
        //     clos, journal lié. Story 28-4a (#642, W17) : `closed_on` ajouté à
        //     cette lecture non verrouillante existante (aucun verrou ajouté) —
        //     le refus précoce. C'est la PREMIÈRE lecture ordinaire de la
        //     transaction : la vue naît ici, après le verrouillage de tête des
        //     factures (Story 30-1a, AC-a9). Une clôture ou un archivage commité
        //     après la naissance de la vue est revérifié sous le verrou de clé
        //     étrangère, après l'`INSERT` du lot (Story 29-4, AC2), étape (2).
        //     Story 34-11a1 (#972, C-e341-18) — l'IBAN lu ici aussi : un compte
        //     sans IBAN (carte de crédit) ne peut pas débiter un `pain.001`, le
        //     lot est refusé avant toute écriture. Pas de revérification sous
        //     verrou : l'IBAN d'un compte ne devient jamais nul (un compte
        //     `bank` en exige un, `chk_bank_accounts_bank_has_iban`, et le type
        //     ne change pas).
        //     Story 38-11b (revue P1, M2) — `provider` lu ici aussi : le solde
        //     d'un prestataire (PayPal) ne paie pas de facture fournisseur (AC-3,
        //     limite (a)), IBAN ou non — refusé dès la création, après « clos »
        //     et avant l'IBAN (la vraie raison d'abord), au lieu d'un lot généré
        //     que la confirmation refuserait (`pay_in_tx`). Pas de
        //     revérification sous verrou : un compte devenu PayPal après la
        //     création du lot est refusé à la confirmation par `pay_in_tx`.
        #[allow(clippy::type_complexity)]
        let bank: Option<(
            Option<i64>,
            bool,
            Option<chrono::NaiveDate>,
            Option<String>,
            Option<String>,
        )> = sqlx::query_as(
            "SELECT journal_account_id, archived, closed_on, iban, provider FROM bank_accounts \
             WHERE id = ? AND company_id = ?",
        )
        .bind(bank_account_id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let (journal_account_id, archived, closed_on, iban, provider) =
            bank.ok_or(DbError::NotFound)?;
        if archived {
            return Err(DbError::IllegalStateTransition(
                "le compte bancaire source est archivé".into(),
            ));
        }
        if closed_on.is_some() {
            return Err(DbError::BankAccountClosed { bank_account_id });
        }
        if provider.is_some() {
            return Err(DbError::BankAccountIsProvider { bank_account_id });
        }
        if iban.is_none() {
            return Err(DbError::PaymentBatchAccountHasNoIban { bank_account_id });
        }
        let Some(bank_ledger_account_id) = journal_account_id else {
            return Err(DbError::ConfigurationRequired(
                "bank_account.journal_account_id".into(),
            ));
        };

        // (1) Valider chaque facture (FailedProposal per-facture).
        let mut accepted: Vec<Accepted> = Vec::new();
        let mut failed: Vec<PaymentBatchFailedItem> = Vec::new();
        let mut seen = std::collections::HashSet::new();

        for sid in supplier_invoice_ids {
            if !seen.insert(sid) {
                continue; // doublon dans la requête : ignoré silencieusement.
            }
            match validate_invoice_for_batch(
                &mut tx,
                company_id,
                sid,
                bank_account_id,
                bank_ledger_account_id,
            )
            .await?
            {
                Ok(acc) => accepted.push(acc),
                Err(f) => failed.push(f),
            }
        }

        if accepted.is_empty() {
            // Rien à payer → pas de lot. Rollback (les verrous tombent).
            return Ok(CreateBatchOutcome { batch: None, failed });
        }

        // (2) INSERT lot (msg_id/payment_info_id calculés depuis l'id, ≤35).
        // Story 75-1 (#822, D6) : le total du lot est la somme des montants **du
        // fichier**, chacun arrondi par la fonction même du fichier — il égale son
        // `CtrlSum`. Les lignes gardent le montant brut, que le fichier arrondit.
        let total: Decimal = accepted
            .iter()
            .map(|a| kesh_payment::pain001::instructed_amount(a.amount))
            .sum();
        let batch_id: i64 = sqlx::query(
            "INSERT INTO payment_batches \
             (company_id, bank_account_id, status, requested_execution_date, total_amount, \
              msg_id, payment_info_id) VALUES (?, ?, 'generated', ?, ?, '', '')",
        )
        .bind(company_id)
        .bind(bank_account_id)
        .bind(requested_execution_date)
        .bind(total)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?
        .last_insert_id() as i64;

        // Story 29-4a (#651, W17, AC2) — revérification verrouillante, archivé
        // puis clos, sous le verrou partagé que l'`INSERT` du lot vient de
        // poser sur la ligne du compte par sa clé étrangère (redemandé sans
        // verrou neuf ; lit le dernier état commité). Avant l'`UPDATE` du
        // `msg_id` et les articles. Conversion : après l'`INSERT` à clé
        // étrangère la ligne existe, et sa société a été contrôlée à l'étape
        // (0) — un `NotFound` n'y veut plus dire qu'« archivé », d'où le refus
        // même de l'étape (0).
        match super::bank_accounts::recheck_open_unarchived_locked_in_tx(
            &mut tx,
            company_id,
            bank_account_id,
        )
        .await
        {
            Err(DbError::NotFound) => {
                return Err(DbError::IllegalStateTransition(
                    "le compte bancaire source est archivé".into(),
                ));
            }
            r => r?,
        }

        let msg_id = format!("KESH-{batch_id:012}");
        let payment_info_id = format!("PMT-{batch_id:012}");
        sqlx::query("UPDATE payment_batches SET msg_id = ?, payment_info_id = ? WHERE id = ?")
            .bind(&msg_id)
            .bind(&payment_info_id)
            .bind(batch_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

        // (3) INSERT items (end_to_end_id ≤35, persisté pour reproduction fidèle).
        for (position, acc) in accepted.iter().enumerate() {
            let e2e = format!("PAY-{batch_id:08}-{:08}", acc.supplier_invoice_id);
            sqlx::query(
                "INSERT INTO payment_batch_items \
                 (payment_batch_id, supplier_invoice_id, position, end_to_end_id, amount) \
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(batch_id)
            .bind(acc.supplier_invoice_id)
            .bind(position as i32)
            .bind(&e2e)
            .bind(acc.amount)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        // (4) Relire + audit.
        let batch = sqlx::query_as::<_, PaymentBatch>(&format!(
            "SELECT {BATCH_COLS} FROM payment_batches WHERE id = ? AND company_id = ?"
        ))
        .bind(batch_id)
        .bind(company_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let items = sqlx::query_as::<_, PaymentBatchItem>(&format!(
            "SELECT {ITEM_COLS} FROM payment_batch_items WHERE payment_batch_id = ? ORDER BY position"
        ))
        .bind(batch_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(map_db_error)?;

        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::user(
                user_id,
                "payment_batch.generated".to_string(),
                "payment_batch".to_string(),
                batch_id,
                Some(serde_json::json!({
                    "bankAccountId": bank_account_id,
                    "nbOfTxs": items.len(),
                    "totalAmount": total.to_string(),
                })),
            ),
        )
        .await?;

        Ok(CreateBatchOutcome {
            batch: Some(PaymentBatchWithItems { batch, items }),
            failed,
        })
    }
    .await;

    match result {
        Ok(v) => {
            // Si un lot a été créé, commit ; sinon rollback (rien à persister).
            if v.batch.is_some() {
                tx.commit().await.map_err(map_db_error)?;
            } else {
                let _ = tx.rollback().await;
            }
            Ok(v)
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

/// Valide une facture pour inclusion dans un lot. Verrouille la facture
/// (`FOR UPDATE`, sérialise vs pay/cancel/autre lot) — depuis la Story 30-1a,
/// redemande d'un verrou déjà tenu par le verrouillage de tête de
/// [`create_batch`], qui seul fixe l'ordre. Retourne `Ok(Accepted)`
/// ou `Err(PaymentBatchFailedItem)` (échec métier per-facture), ou un `DbError`
/// (échec infra → propage).
///
/// ⛔ **Story 15-6b (#474) — la défense principale contre un lot inconfirmable** :
/// après ses refus existants, la dette lue sur l'écriture d'achat
/// (`supplier_invoices::purchase_payable_line`) est comparée au compte du grand
/// livre du compte bancaire source. Égalité → la facture va dans `failed[]`
/// (`SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`) : sa confirmation écrirait
/// `D 2000 / C 2000`, et le fichier pain.001, peut-être déjà déposé à la
/// banque, ne pourrait plus être confirmé. Une écriture d'achat sans ligne de
/// crédit est une donnée de CETTE facture (`SUPPLIER_INVOICE_PURCHASE_ENTRY_MALFORMED`),
/// pas une erreur globale. Une erreur SQL de la lecture du numéro, elle, est
/// propagée comme les autres `DbError`.
///
/// ⚠️ **« Principale » ne veut pas dire « définitive »** : le compte du grand
/// livre du compte bancaire est lu par `create_batch` **sans verrou** (la
/// lecture de `bank_accounts`, au début de la création, n'est pas un
/// `FOR UPDATE`, alors que `pay_in_tx` lit le même champ `FOR UPDATE`). Un
/// relien concurrent du compte bancaire entre la création et la confirmation
/// peut donc laisser entrer une facture que la confirmation refusera : c'est le
/// cas que la garde de seconde ligne de `confirm_batch` (refus intercepté et
/// contextualisé) est faite pour tenir. La garde de création est
/// **consultative** — elle évite le cas courant, elle ne le rend pas
/// impossible (revue de code P1, finding B-3).
async fn validate_invoice_for_batch(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    sid: i64,
    bank_account_id: i64,
    bank_ledger_account_id: i64,
) -> Result<Result<Accepted, PaymentBatchFailedItem>, DbError> {
    fn fail(sid: i64, code: &str) -> Result<Accepted, PaymentBatchFailedItem> {
        Err(PaymentBatchFailedItem {
            supplier_invoice_id: sid,
            error_code: code.to_string(),
            details: None,
        })
    }

    // (status, creditor_iban, creditor_qr_iban, payment_reference, total_amount,
    //  purchase_journal_entry_id)
    //
    // Story v017-4a (#849, AC-5 (4), C-v017-4-38) — l'écriture d'achat est
    // décodée en `Option` : un brouillon n'en a pas, et la décoder en entier
    // AVANT le contrôle de statut rendait un `500` pour tout le lot. Elle n'est
    // extraite qu'après le statut ; un brouillon reçoit `SUPPLIER_INVOICE_NOT_OPEN`
    // dans `failed[]` (§ Pattern batch).
    type InvoiceCoordsRow = (
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Decimal,
        Option<i64>,
    );
    let row: Option<InvoiceCoordsRow> = sqlx::query_as(
        "SELECT status, creditor_iban, creditor_qr_iban, payment_reference, total_amount, \
                purchase_journal_entry_id \
             FROM supplier_invoices WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .bind(sid)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;

    let Some((status, iban, qr_iban, _reference, total_amount, purchase_entry_id)) = row else {
        return Ok(fail(sid, "SUPPLIER_INVOICE_NOT_FOUND"));
    };
    if status != "open" {
        return Ok(fail(sid, "SUPPLIER_INVOICE_NOT_OPEN"));
    }
    let purchase_entry_id = purchase_entry_id.ok_or_else(|| {
        DbError::Invariant("facture fournisseur validée sans écriture d'achat".into())
    })?;
    if iban.is_none() && qr_iban.is_none() {
        return Ok(fail(sid, "NO_PAYMENT_COORDINATES"));
    }

    // Déjà dans un lot `generated` ?
    let in_batch: Option<i64> = sqlx::query_scalar(
        "SELECT pbi.id FROM payment_batch_items pbi \
         JOIN payment_batches pb ON pb.id = pbi.payment_batch_id \
         WHERE pbi.supplier_invoice_id = ? AND pb.status = 'generated' LIMIT 1",
    )
    .bind(sid)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if in_batch.is_some() {
        return Ok(fail(sid, "ALREADY_IN_GENERATED_BATCH"));
    }

    // Validation des coordonnées (kesh-qrbill). Préférence QR-IBAN si présent.
    if let Some(qr) = &qr_iban {
        if kesh_qrbill::validation::validate_qr_iban(qr).is_err() {
            return Ok(fail(sid, "INVALID_QR_IBAN"));
        }
    } else if let Some(ib) = &iban
        && kesh_qrbill::validation::validate_iban(ib).is_err()
    {
        return Ok(fail(sid, "INVALID_IBAN"));
    }

    // Story 15-6b — la dette, lue sur l'écriture d'achat, n'est pas le compte de
    // banque du lot.
    let Some((payable_account_id, _ttc)) =
        supplier_invoices::purchase_payable_line(tx, company_id, purchase_entry_id).await?
    else {
        return Ok(Err(PaymentBatchFailedItem {
            supplier_invoice_id: sid,
            error_code: "SUPPLIER_INVOICE_PURCHASE_ENTRY_MALFORMED".to_string(),
            details: Some(serde_json::json!({
                "reason": "no_credit_line_on_purchase_entry",
                "purchaseEntryId": purchase_entry_id,
            })),
        }));
    };
    if let Err(refusal) = invoice_settlements::refuse_if_claim_account(
        tx,
        company_id,
        bank_ledger_account_id,
        payable_account_id,
        ClaimSubject::Counterparty(ClaimSide::Payable),
    )
    .await
    {
        return match &refusal {
            // Le refus métier devient un item de `failed[]`, `details` par le
            // helper commun (mêmes clés que le rapprochement et le mapping HTTP).
            DbError::SettlementCounterpartyIsClaimAccount {
                account_id,
                account_number,
                claim,
                role,
                ..
            } => Ok(Err(PaymentBatchFailedItem {
                supplier_invoice_id: sid,
                error_code: refusal.error_code().to_string(),
                details: Some(invoice_settlements::claim_account_refusal_details(
                    *account_id,
                    account_number.as_deref(),
                    *claim,
                    *role,
                    Some(bank_account_id),
                )),
            })),
            // Erreur SQL de la lecture du numéro : échec infra de toute la création.
            _ => Err(refusal),
        };
    }

    Ok(Ok(Accepted {
        supplier_invoice_id: sid,
        amount: total_amount,
    }))
}

/// Confirme un lot `generated` : poste les règlements de toutes les factures
/// dans UNE transaction atomique. Pré-check du compte source archivé.
///
/// ⛔ **Story 15-6b (#474) — deux contrôles, et pourquoi le second subsiste.** La
/// création du lot refuse déjà une facture dont le compte créanciers est le
/// compte de banque du lot. Mais le compte bancaire a pu être **relié** entre la
/// création et la confirmation : la garde de `pay_in_tx` refuse alors le
/// règlement, et la confirmation entière échoue (transaction atomique, le lot
/// reste `generated`, rien d'écrit). Le refus est **intercepté** pour porter le
/// lot et la facture (`SettlementBatchContext`, numéro de facture relu ici) :
/// le remède n'est pas celui du règlement unitaire. **Deux issues** : relier le
/// compte bancaire à son propre compte de banque puis confirmer de nouveau, ou
/// annuler le lot (`cancel_batch` — les factures redeviennent réglables à
/// l'unité) et régler la facture depuis sa fiche.
pub async fn confirm_batch(
    pool: &MySqlPool,
    company_id: i64,
    batch_id: i64,
    payment_date: chrono::NaiveDate,
    user_id: i64,
) -> Result<PaymentBatchWithItems, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        // (1) Verrou lot + garde statut.
        let batch = sqlx::query_as::<_, PaymentBatch>(&format!(
            "SELECT {BATCH_COLS} FROM payment_batches WHERE id = ? AND company_id = ? FOR UPDATE"
        ))
        .bind(batch_id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?
        .ok_or(DbError::NotFound)?;
        if batch.status != "generated" {
            return Err(DbError::IllegalStateTransition(format!(
                "seul un lot généré peut être confirmé (statut actuel : '{}')",
                batch.status
            )));
        }

        // (2) Pré-check compte source archivé (pay_in_tx ne le porte pas) [M-FRESH-1].
        //     Story 28-4a (#642, W20) : `closed_on` ajouté à cette lecture
        //     existante — refus précoce ; la garde de chaque facture est celle de
        //     `pay_in_tx` (W27, sous verrou).
        let bank: Option<(bool, Option<chrono::NaiveDate>)> = sqlx::query_as(
            "SELECT archived, closed_on FROM bank_accounts WHERE id = ? AND company_id = ?",
        )
        .bind(batch.bank_account_id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;
        match bank {
            None => return Err(DbError::NotFound),
            Some((true, _)) => {
                return Err(DbError::IllegalStateTransition(
                    "le compte bancaire source est archivé".into(),
                ));
            }
            Some((false, Some(_))) => {
                return Err(DbError::BankAccountClosed {
                    bank_account_id: batch.bank_account_id,
                });
            }
            Some((false, None)) => {}
        }

        // (3) Régler chaque facture du lot (atomique, pay_in_tx GUARD-FREE).
        let items = sqlx::query_as::<_, PaymentBatchItem>(&format!(
            "SELECT {ITEM_COLS} FROM payment_batch_items WHERE payment_batch_id = ? ORDER BY position"
        ))
        .bind(batch_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(map_db_error)?;

        for item in &items {
            let paid = supplier_invoices::pay_in_tx(
                &mut tx,
                company_id,
                item.supplier_invoice_id,
                SettlementChoice::BankTransfer {
                    bank_account_id: batch.bank_account_id,
                },
                payment_date,
                user_id,
            )
            .await;
            match paid {
                Ok(_) => {}
                // Story 15-6b — le refus « contrepartie = dette », reconstruit avec
                // son lot. La transaction reste utilisable : c'est un refus métier,
                // aucune erreur SQL ne l'a précédé.
                Err(DbError::SettlementCounterpartyIsClaimAccount {
                    account_id,
                    account_number,
                    claim,
                    role,
                    batch: None,
                }) => {
                    let numeros: Option<(Option<String>, Option<String>)> = sqlx::query_as(
                        "SELECT internal_number, supplier_invoice_number FROM supplier_invoices \
                         WHERE id = ? AND company_id = ?",
                    )
                    .bind(item.supplier_invoice_id)
                    .bind(company_id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(map_db_error)?;
                    let supplier_invoice_label = numeros.and_then(|(interne, fournisseur)| {
                        kesh_core::invoice_format::supplier_invoice_short_label(
                            interne.as_deref(),
                            fournisseur.as_deref(),
                        )
                    });
                    return Err(DbError::SettlementCounterpartyIsClaimAccount {
                        account_id,
                        account_number,
                        claim,
                        role,
                        batch: Some(SettlementBatchContext {
                            payment_batch_id: batch_id,
                            supplier_invoice_id: item.supplier_invoice_id,
                            supplier_invoice_label,
                        }),
                    });
                }
                Err(e) => return Err(e),
            }
        }

        // (4) Lot → confirmed.
        let rows = sqlx::query(
            "UPDATE payment_batches SET status = 'confirmed', confirmed_at = CURRENT_TIMESTAMP(3), \
             version = version + 1 WHERE id = ? AND company_id = ? AND version = ? AND status = 'generated'",
        )
        .bind(batch_id)
        .bind(company_id)
        .bind(batch.version)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();
        if rows == 0 {
            return Err(DbError::OptimisticLockConflict);
        }

        let updated = sqlx::query_as::<_, PaymentBatch>(&format!(
            "SELECT {BATCH_COLS} FROM payment_batches WHERE id = ? AND company_id = ?"
        ))
        .bind(batch_id)
        .bind(company_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::user(
                user_id,
                "payment_batch.confirmed".to_string(),
                "payment_batch".to_string(),
                batch_id,
                Some(serde_json::json!({ "nbOfTxs": items.len() })),
            ),
        )
        .await?;

        Ok(PaymentBatchWithItems {
            batch: updated,
            items,
        })
    }
    .await;

    match result {
        Ok(v) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(v)
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

/// Annule un lot `generated` (items conservés pour l'historique ; le guard ne
/// matche que `status='generated'`, donc les factures sont déverrouillées).
pub async fn cancel_batch(
    pool: &MySqlPool,
    company_id: i64,
    batch_id: i64,
    user_id: i64,
) -> Result<PaymentBatchWithItems, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        let batch = sqlx::query_as::<_, PaymentBatch>(&format!(
            "SELECT {BATCH_COLS} FROM payment_batches WHERE id = ? AND company_id = ? FOR UPDATE"
        ))
        .bind(batch_id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?
        .ok_or(DbError::NotFound)?;
        if batch.status != "generated" {
            return Err(DbError::IllegalStateTransition(format!(
                "seul un lot généré peut être annulé (statut actuel : '{}')",
                batch.status
            )));
        }

        let rows = sqlx::query(
            "UPDATE payment_batches SET status = 'cancelled', version = version + 1 \
             WHERE id = ? AND company_id = ? AND version = ? AND status = 'generated'",
        )
        .bind(batch_id)
        .bind(company_id)
        .bind(batch.version)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();
        if rows == 0 {
            return Err(DbError::OptimisticLockConflict);
        }

        let updated = sqlx::query_as::<_, PaymentBatch>(&format!(
            "SELECT {BATCH_COLS} FROM payment_batches WHERE id = ? AND company_id = ?"
        ))
        .bind(batch_id)
        .bind(company_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let items = sqlx::query_as::<_, PaymentBatchItem>(&format!(
            "SELECT {ITEM_COLS} FROM payment_batch_items WHERE payment_batch_id = ? ORDER BY position"
        ))
        .bind(batch_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(map_db_error)?;

        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::user(
                user_id,
                "payment_batch.cancelled".to_string(),
                "payment_batch".to_string(),
                batch_id,
                None,
            ),
        )
        .await?;

        Ok(PaymentBatchWithItems {
            batch: updated,
            items,
        })
    }
    .await;

    match result {
        Ok(v) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(v)
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

/// Les numéros des factures d'un lot (Story 33-1b, #926, C-e331-26) :
/// `facture → (numéro interne, numéro du fournisseur)`, scopés société. Une seule lecture,
/// pour toutes les réponses ; `PaymentBatchItem`, ses lectures et l'export ne changent pas.
pub async fn invoice_numbers(
    pool: &MySqlPool,
    company_id: i64,
    supplier_invoice_ids: &[i64],
) -> Result<std::collections::HashMap<i64, (Option<String>, Option<String>)>, DbError> {
    if supplier_invoice_ids.is_empty() {
        return Ok(Default::default());
    }
    let marqueurs = vec!["?"; supplier_invoice_ids.len()].join(", ");
    let sql = format!(
        "SELECT id, internal_number, supplier_invoice_number FROM supplier_invoices \
         WHERE company_id = ? AND id IN ({marqueurs})"
    );
    let mut q = sqlx::query_as::<_, (i64, Option<String>, Option<String>)>(&sql).bind(company_id);
    for id in supplier_invoice_ids {
        q = q.bind(*id);
    }
    let lignes = q.fetch_all(pool).await.map_err(map_db_error)?;
    Ok(lignes
        .into_iter()
        .map(|(id, interne, fournisseur)| (id, (interne, fournisseur)))
        .collect())
}

/// Récupère un lot + ses items (scopé company). `None` si introuvable.
pub async fn get(
    pool: &MySqlPool,
    company_id: i64,
    batch_id: i64,
) -> Result<Option<PaymentBatchWithItems>, DbError> {
    let batch = sqlx::query_as::<_, PaymentBatch>(&format!(
        "SELECT {BATCH_COLS} FROM payment_batches WHERE id = ? AND company_id = ?"
    ))
    .bind(batch_id)
    .bind(company_id)
    .fetch_optional(pool)
    .await
    .map_err(map_db_error)?;
    let Some(batch) = batch else {
        return Ok(None);
    };
    let items = fetch_items(pool, batch_id).await?;
    Ok(Some(PaymentBatchWithItems { batch, items }))
}

/// Liste paginée des lots d'une company (les plus récents d'abord).
pub async fn list(
    pool: &MySqlPool,
    company_id: i64,
    limit: i64,
    offset: i64,
) -> Result<(Vec<PaymentBatch>, i64), DbError> {
    let total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM payment_batches WHERE company_id = ?")
            .bind(company_id)
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
    let items = sqlx::query_as::<_, PaymentBatch>(&format!(
        "SELECT {BATCH_COLS} FROM payment_batches WHERE company_id = ? \
         ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?"
    ))
    .bind(company_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)?;
    Ok((items, total))
}

/// Assemble et génère le fichier pain.001 d'un lot (scopé company).
pub async fn generate_pain001_xml(
    pool: &MySqlPool,
    company_id: i64,
    batch_id: i64,
) -> Result<String, DbError> {
    use kesh_payment::pain001::{
        CreditorAccount, Pain001Batch, Pain001Tx, PaymentReference, generate_pain001,
    };

    let Some(PaymentBatchWithItems { batch, items }) = get(pool, company_id, batch_id).await?
    else {
        return Err(DbError::NotFound);
    };

    // Débiteur : compte bancaire source. Story 34-11a1 (#972) — l'IBAN se lit
    // en `Option` : un compte sans IBAN rend le refus nommé, et non un échec de
    // décodage (500). Un tel lot n'est atteignable que forgé en base
    // (`create_batch` le refuse).
    let (debtor_iban,): (Option<String>,) =
        sqlx::query_as("SELECT iban FROM bank_accounts WHERE id = ? AND company_id = ?")
            .bind(batch.bank_account_id)
            .bind(company_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?
            .ok_or(DbError::NotFound)?;
    let debtor_iban = debtor_iban.ok_or(DbError::PaymentBatchAccountHasNoIban {
        bank_account_id: batch.bank_account_id,
    })?;
    // Société : nom (partie initiatrice + débiteur).
    let (company_name,): (String,) = sqlx::query_as("SELECT name FROM companies WHERE id = ?")
        .bind(company_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?
        .ok_or(DbError::NotFound)?;

    let mut transactions = Vec::with_capacity(items.len());
    for item in &items {
        let inv: (String, Option<String>, Option<String>, Option<String>) = sqlx::query_as(
            "SELECT COALESCE((SELECT name FROM contacts WHERE id = si.contact_id), ''), \
                    si.creditor_iban, si.creditor_qr_iban, si.payment_reference \
             FROM supplier_invoices si WHERE si.id = ? AND si.company_id = ?",
        )
        .bind(item.supplier_invoice_id)
        .bind(company_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?
        .ok_or(DbError::NotFound)?;
        let (creditor_name, iban, qr_iban, reference) = inv;

        // Préférence QR-IBAN (M2-1).
        let (creditor_account, payment_reference) = if let Some(qr) = qr_iban {
            (
                CreditorAccount::QrIban(qr),
                PaymentReference::Qrr(reference.unwrap_or_default()),
            )
        } else {
            (
                CreditorAccount::Iban(iban.unwrap_or_default()),
                PaymentReference::Unstructured(reference.unwrap_or_default()),
            )
        };

        transactions.push(Pain001Tx {
            end_to_end_id: item.end_to_end_id.clone(),
            amount: item.amount,
            creditor_name,
            creditor_account,
            reference: payment_reference,
        });
    }

    let pain = Pain001Batch {
        msg_id: batch.msg_id.clone(),
        payment_info_id: batch.payment_info_id.clone(),
        creation_dt: batch.created_at,
        initiating_party: company_name.clone(),
        debtor_name: company_name,
        debtor_iban,
        requested_execution_date: batch.requested_execution_date,
        transactions,
    };

    generate_pain001(&pain).map_err(|e| DbError::Invariant(format!("génération pain.001 : {e}")))
}

// ---------------------------------------------------------------------------
// Story 25-5-a (#386) — lecture exhaustive pour l'export de souveraineté
// ---------------------------------------------------------------------------

/// Le lot **confirmé le plus récent** qui contient la facture fournisseur —
/// `(id, confirmed_at)`, ou `None` (Story 25-3-a-2).
///
/// ⛔ **Un fait HISTORIQUE, jamais l'origine du règlement courant.**
/// `payment_batch_items` ne relie aucune ligne à une écriture de règlement, et
/// ses lignes survivent à toute annulation : après « lot confirmé → annulation
/// → règlement direct », ce lot n'a **pas** produit le règlement courant. Il
/// sert à dire, avant d'annuler, que la banque a peut-être déjà exécuté un
/// ordre pour cette facture — et donc à prévenir un double paiement.
///
/// ⚠️ **La facture ET le lot sont bornés à la société** : `create_batch` ne
/// met dans un lot que des factures de sa société, mais la lecture ne s'en
/// remet pas à cet invariant d'écriture.
pub async fn last_confirmed_batch_for_invoice<'e, E>(
    executor: E,
    company_id: i64,
    supplier_invoice_id: i64,
) -> Result<Option<(i64, Option<chrono::NaiveDateTime>)>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as(
        "SELECT pb.id, pb.confirmed_at FROM payment_batch_items pbi \
         JOIN payment_batches pb ON pb.id = pbi.payment_batch_id \
         JOIN supplier_invoices si ON si.id = pbi.supplier_invoice_id \
         WHERE pbi.supplier_invoice_id = ? AND pb.company_id = ? AND si.company_id = ? \
           AND pb.status = 'confirmed' \
         ORDER BY pb.confirmed_at DESC, pb.id DESC LIMIT 1",
    )
    .bind(supplier_invoice_id)
    .bind(company_id)
    .bind(company_id)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// Tous les lots de paiement d'une société (Story 25-5-a, #386).
pub async fn list_all_by_company(
    pool: &MySqlPool,
    company_id: i64,
) -> Result<Vec<PaymentBatch>, DbError> {
    sqlx::query_as::<_, PaymentBatch>(&format!(
        "SELECT {BATCH_COLS} FROM payment_batches WHERE company_id = ? ORDER BY id"
    ))
    .bind(company_id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)
}

/// Tous les items de lots de paiement d'une société (Story 25-5-a, #386).
///
/// ⚠️ Scoping par jointure : `payment_batch_items` n'a pas de `company_id`.
pub async fn list_all_items_by_company(
    pool: &MySqlPool,
    company_id: i64,
) -> Result<Vec<PaymentBatchItem>, DbError> {
    sqlx::query_as::<_, PaymentBatchItem>(
        "SELECT pbi.id, pbi.payment_batch_id, pbi.supplier_invoice_id, pbi.position, \
         pbi.end_to_end_id, pbi.amount, pbi.created_at \
         FROM payment_batch_items pbi \
         JOIN payment_batches pb ON pbi.payment_batch_id = pb.id \
         WHERE pb.company_id = ? \
         ORDER BY pbi.payment_batch_id, pbi.position",
    )
    .bind(company_id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)
}
