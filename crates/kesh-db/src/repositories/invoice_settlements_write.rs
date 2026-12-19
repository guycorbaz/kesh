//! Enregistrement manuel d'un règlement client — Story 24-3 (#372).
//!
//! ⛔ **Le gabarit est `supplier_invoices::pay_in_tx`**, comme pour la 24-2, et
//! son étape la moins évidente reste la même : le compte de créance se lit **sur
//! l'écriture de vente**, jamais sur les réglages. C'est ce qui garantit que le
//! compte se solde exactement, quoi qu'il soit arrivé à la configuration entre
//! l'émission de la facture et son règlement.
//!
//! ⚠️ **Le mode de règlement est indifférent au traitement comptable.** Espèces,
//! poste, compensation, virement : seule change la contrepartie. La distinction
//! « virement → écriture / espèces → simple marquage » n'est pas comptablement
//! fondée — ce que l'import CAMT automatise, c'est la *détection* du paiement,
//! pas son *enregistrement*.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::{MySql, MySqlPool, Transaction};

use crate::entities::NewAuditLogEntry;
use crate::entities::audit_log::Acteur;
use crate::entities::invoice::{Invoice, InvoiceLine};
use crate::entities::{
    BankAccountKind, Journal, NewInvoiceSettlement, NewJournalEntry, SettlementChoice,
    SettlementKind, SettlementWriteOffNature,
};
use crate::errors::{
    ClaimSide, DbError, NonPostableAccount, SettlementCancelBlocker, map_db_error,
};
use crate::repositories::invoice_settlements::{
    ClaimSubject, FeeLine, GapAccountRole, PaymentAgainstDue,
};
use crate::repositories::journal_entries::{CancellationDating, ReversalAuthority};
use crate::repositories::letterings::{self, Actor};
use crate::repositories::settlement_cancellation::{
    SettlementCancelHit, settlement_entry_cancel_blocker,
};
use crate::repositories::{
    audit_log, company_dunning_settings, company_invoice_settings, fiscal_years, invoice_reminders,
    invoice_settlements, invoices, journal_entries, solde_tva,
};

/// Ce que rend un règlement enregistré : l'écriture créée, le résiduel après, et
/// la facture telle que le commit l'écrit.
///
/// ⛔ **`invoice`, `lines` et `amount_settled` sont lus DANS la transaction**, après
/// la dernière écriture et avant le commit (Story 33-6, #450) : l'appelant n'a plus
/// de seconde lecture à faire, donc plus de 404 ni de 500 qui annonceraient en échec
/// un règlement réussi, et qu'on rejouerait. Une défaillance de cette lecture fait
/// échouer et annule la transaction : **pas de commit sans réponse**.
#[derive(Debug, Clone)]
pub struct SettlementOutcome {
    pub journal_entry_id: i64,
    pub amount_due_after: Decimal,
    /// `true` ssi le résiduel est tombé à zéro — c'est ce qui pose `paid_at`.
    pub fully_settled: bool,
    pub invoice: Invoice,
    pub lines: Vec<InvoiceLine>,
    pub amount_settled: Decimal,
}

/// La facture, ses lignes et le réglé, lus dans la transaction d'une écriture de
/// règlement, pour la réponse de celle-ci (Story 33-6, #450). À appeler après la
/// dernière écriture et avant le commit. La ligne `invoices` est sous `FOR UPDATE`
/// depuis le début du geste, et une transaction voit ses propres écritures.
async fn read_after_write_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    invoice_id: i64,
) -> Result<(Invoice, Vec<InvoiceLine>, Decimal), DbError> {
    let (invoice, lines) = invoices::find_with_lines_in_tx(&mut *tx, company_id, invoice_id)
        .await?
        .ok_or_else(|| {
            DbError::Invariant(format!(
                "facture {invoice_id} introuvable dans la transaction de son règlement"
            ))
        })?;
    let settled = invoice_settlements::amount_settled(&mut **tx, invoice_id).await?;
    Ok((invoice, lines, settled))
}

/// Enregistre un règlement manuel et passe son écriture.
///
/// ⛔ **Le trop-perçu est refusé, jamais écrit** : sinon le compte de créance
/// passerait créditeur, une anomalie que le grand livre signalerait — mais après
/// coup.
///
/// ⛔ **Un règlement ne vise pas le compte qu'il solde** (Story 15-6b, #474) : ni
/// la contrepartie (compte interne choisi, ou compte du grand livre du compte
/// bancaire) ni le compte d'arrondi ne peuvent être la créance lue sur la vente
/// — l'écriture serait `D 1100 / C 1100`, équilibrée, et le reste dû baisserait
/// sans que rien ne bouge au grand livre.
///
/// ⛔ **Un second envoi du même règlement sans relecture est refusé** (Story
/// 34-5, #951) : `expected_version` est la version de la facture que l'appelant a
/// lue. Elle est comparée **sous le verrou** de l'étape (1), et tout règlement
/// l'incrémente, partiel compris : un renvoi aveugle après une réponse perdue, un
/// second onglet ou la relance d'une intégration portent l'ancienne version et
/// sont refusés en `OptimisticLockConflict`, sans rien écrire. Un envoi à la
/// version relue est un nouveau règlement, accepté. Un envoi concurrent attend le
/// verrou du premier, puis lit la version qu'il a validée. Le rejeu sur
/// interblocage reste sûr : une tentative annulée laisse la version intacte. Le
/// refus du trop-perçu, lui, reste le garde de la **somme** de règlements
/// successifs et légitimes, chacun à la version rendue par le précédent.
///
/// **Ordre des refus**, celui des lectures : facture inconnue ou d'une autre
/// société (`NotFound`, lue par le même verrou) ; statut ; **version** ; date ;
/// créance (lue sur la vente) ; **contrepartie** — par virement : compte
/// bancaire inconnu, d'une autre société ou archivé (404), clos
/// (`BANK_ACCOUNT_CLOSED`), carte de crédit (`SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`,
/// Story 34-11a2), sans compte lié (`CONFIGURATION_REQUIRED`) ; compte interne archivé ou
/// inconnu (`INACTIVE_OR_INVALID_ACCOUNTS`), non imputable
/// (`ACCOUNT_NOT_POSTABLE`), **puis** contrepartie = créance
/// (`SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`, `role: counterparty`) ;
/// **trop-perçu** ; **compte d'arrondi** — `ROUNDING_ACCOUNT_NOT_CONFIGURED`,
/// puis compte d'arrondi = créance (`role: rounding`). Trop-perçu et écart
/// d'arrondi sont exclusifs. Le montant non positif est refusé avant la
/// transaction. Aucun de ces refus n'écrit rien, et la version reste inchangée.
#[allow(clippy::too_many_arguments)]
pub async fn settle_invoice(
    pool: &MySqlPool,
    user_id: i64,
    company_id: i64,
    invoice_id: i64,
    choice: SettlementChoice,
    amount: Decimal,
    settled_on: NaiveDate,
    expected_version: i32,
) -> Result<SettlementOutcome, DbError> {
    if amount <= Decimal::ZERO {
        return Err(DbError::InvalidInput("amountMustBePositive".into()));
    }

    let mut tx = pool.begin().await.map_err(map_db_error)?;

    // (1) Verrou facture + gardes : statut, puis version (Story 34-5, #951).
    //     La version est lue DANS la lecture verrouillante : lue avant, par une
    //     lecture ordinaire, deux envois simultanés liraient tous deux l'ancienne
    //     et passeraient l'un après l'autre.
    let (status, sale_entry_id, project_id, invoice_number, invoice_date, version): (
        String,
        Option<i64>,
        Option<i64>,
        Option<String>,
        NaiveDate,
        i32,
    ) = sqlx::query_as(
        "SELECT status, journal_entry_id, project_id, invoice_number, date, version \
         FROM invoices WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .bind(invoice_id)
    .bind(company_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(map_db_error)?
    .ok_or(DbError::NotFound)?;

    if status != "validated" {
        return Err(DbError::IllegalStateTransition(format!(
            "seule une facture validée peut être réglée (statut actuel : '{status}')"
        )));
    }
    if version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    let sale_entry_id = sale_entry_id
        .ok_or_else(|| DbError::Invariant("facture validée sans écriture de vente".into()))?;

    // (1 bis) Story 67-1a (M5) — les rappels, APRÈS la facture (même ordre que
    //     l'annulation d'un rappel) : les frais non annulés (`F`) se lisent sous ce
    //     verrou, si bien qu'un rappel annulé ou émis entre-temps est vu ou attendu.
    //     Ce qu'un paiement peut encaisser : les frais NON ENCAISSÉS (`F − Σ
    //     fee_amount`, D27), non `F`.
    invoice_reminders::lock_for_invoice_in_tx(&mut tx, company_id, invoice_id).await?;
    let dunning_fees = invoice_reminders::unpaid_fees(&mut *tx, company_id, invoice_id).await?;

    // ⛔ Un règlement ne PRÉCÈDE pas sa facture. Règle héritée de `mark_as_paid`,
    // que cette fonction remplace — et la seule de ses gardes qui reste vraie.
    //
    // ⚠️ La tolérance d'UN JOUR n'est pas de la complaisance : `settled_on` est
    // une date de valeur bancaire tandis que `invoice.date` est une date métier
    // locale, et l'écart de fuseau suffit à faire apparaître un règlement
    // « la veille » d'une facture émise le même jour.
    if settled_on < invoice_date - chrono::Duration::days(1) {
        return Err(DbError::InvalidInput("settledOnBeforeInvoiceDate".into()));
    }

    // (2) ⛔ Le compte de créance vient de l'écriture de vente. Miroir strict de
    //     l'étape (2) de `pay_in_tx`, qui lit la ligne de CRÉDIT de l'achat.
    //     Lecteur partagé (Story 15-6a) : la règle et l'ordre des lignes sont à
    //     son doc-comment.
    let receivable_account_id: i64 =
        invoice_settlements::sale_receivable_account(&mut tx, company_id, sale_entry_id)
            .await?
            .ok_or_else(|| DbError::Invariant("écriture de vente sans ligne de débit".into()))?;

    // (3) Contrepartie selon le mode.
    let counterparty_account_id = match choice {
        SettlementChoice::BankTransfer { bank_account_id } => {
            // Story 28-4a (#642, W8, AC6-bis) — `closed_on` et `archived` lus
            // DANS l'instruction verrouillée qui existait au sol (élargie de
            // colonnes, aucun verrou ajouté) : elle lit la dernière version
            // commitée, sans fenêtre. Ordre : absent, autre société ou archivé
            // → `NotFound` ; clos → `BankAccountClosed` ; sans compte lié →
            // `ConfigurationRequired`.
            //
            // Story 34-11a2 (#972, C-e341-41) — `account_kind` lu dans la même
            // instruction : une carte de crédit → `SettlementAccountIsCreditCard`,
            // après « clos » (un client ne paie pas sur la carte du titulaire).
            // ⚠️ Angle mort assumé : l'acceptation d'une proposition « facture »
            // par la réconciliation d'une transaction de carte ne passe pas ici
            // (un remboursement reçu sur la carte peut solder une facture).
            //
            // Story 38-11b (AC-3) — `provider` lu dans la même instruction : un
            // compte PayPal → `BankAccountIsProvider`, après « clos » et la carte.
            // L'acceptation d'une proposition « facture » ne passe pas ici, mais
            // elle est refusée en amont pour un compte de prestataire (Story
            // 74-1, #1468 : pré-vol de `post_accept` et rejugement sous verrou
            // en fin de lot) ; l'angle mort ci-dessus ne vaut plus que pour la
            // carte.
            #[allow(clippy::type_complexity)]
            let row: Option<(
                Option<i64>,
                Option<NaiveDate>,
                bool,
                BankAccountKind,
                Option<String>,
            )> = sqlx::query_as(
                "SELECT journal_account_id, closed_on, archived, account_kind, provider FROM bank_accounts \
                 WHERE id = ? AND company_id = ? FOR UPDATE",
            )
            .bind(bank_account_id)
            .bind(company_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?;
            let (journal_account_id, closed_on, archived, kind, provider) =
                row.ok_or(DbError::NotFound)?;
            if archived {
                return Err(DbError::NotFound);
            }
            if closed_on.is_some() {
                return Err(DbError::BankAccountClosed { bank_account_id });
            }
            if kind == BankAccountKind::CreditCard {
                return Err(DbError::SettlementAccountIsCreditCard { bank_account_id });
            }
            if provider.is_some() {
                return Err(DbError::BankAccountIsProvider { bank_account_id });
            }
            journal_account_id.ok_or_else(|| {
                DbError::ConfigurationRequired("bank_account.journal_account_id".into())
            })?
        }
        SettlementChoice::InternalAccount { account_id } => {
            // ⚠️ N'importe quel compte du plan — caisse, poste, compensation —
            // mais il doit être ACTIF **et IMPUTABLE**.
            //
            // `active` : régler sur un compte archivé produirait une écriture
            // qu'aucun écran ne montre plus.
            //
            // `postable` : ce flux passe `enforce_postable = false` plus bas, si
            // bien que la garde de la Story 14-3b ne s'applique PAS ici — c'est
            // donc ce SELECT, et lui seul, qui tient la promesse. Sans lui, un
            // compte de regroupement, le 2979 *Résultat de l'exercice* ou un
            // compte de clôture 9000/9100/9200 (Story 24-5) peut recevoir une
            // écriture : le choix vient du client, et l'écran le proposait.
            //
            // ⛔ Relevé en passe 3 de revue de code de la Story 24-5 (#375),
            // finding P3-1 — CRITICAL. Le défaut que la 24-5 ferme était
            // rouvert ICI, et par un geste ORDINAIRE : « Enregistrer un
            // règlement » → « Compte interne » → 9000. Ce n'était donc pas le
            // trou « API seulement » que le manuel décrivait. Les flux de
            // rapprochement (manuel, ventilé, propositions ventilées et par
            // règle) gardent désormais leur compte **client** en amont, dans
            // leurs handlers (Story 15-5b, #427).
            let account: Option<(bool, bool, String)> = sqlx::query_as(
                "SELECT active, postable, number FROM accounts \
                 WHERE id = ? AND company_id = ? FOR UPDATE",
            )
            .bind(account_id)
            .bind(company_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?;
            // Story 15-5a — ordre des refus : (a) inconnu, autre société ou
            // archivé → `InactiveOrInvalidAccounts` ; (b) sinon, non imputable
            // → `AccountsNotPostable`, qui nomme le compte.
            match account {
                Some((true, true, _)) => {
                    // Story 37-3a (AC-5) — un compte en devise est refusé
                    // (400 `ACCOUNT_IN_FOREIGN_CURRENCY`) : le règlement s'écrit
                    // en CHF.
                    super::accounts::refuse_foreign_currency_accounts_in_tx(
                        &mut tx,
                        company_id,
                        &[account_id],
                    )
                    .await?;
                    account_id
                }
                Some((true, false, number)) => {
                    return Err(DbError::accounts_not_postable([NonPostableAccount {
                        account_id,
                        account_number: number,
                    }]));
                }
                _ => return Err(DbError::InactiveOrInvalidAccounts),
            }
        }
    };

    // (3 bis) ⛔ Story 15-6b (#474) — la contrepartie n'est pas la créance.
    //         Comparée aussitôt résolue, donc après ses propres refus et avant
    //         le trop-perçu : un montant excessif sur 1100 rend ce refus-ci, le
    //         défaut de fond. Aucune relecture, sauf le numéro à l'échec.
    invoice_settlements::refuse_if_claim_account(
        &mut tx,
        company_id,
        counterparty_account_id,
        receivable_account_id,
        ClaimSubject::Counterparty(ClaimSide::Receivable),
    )
    .await?;

    // (4) ⛔ Le trop-perçu est refusé AVANT toute écriture — à DOUBLE BORNE
    //     (Story 25-4-c3-b, AC 3) : un paiement égal au reste arrondi au centime
    //     solde la facture, l'écart passant en écriture ; au-delà du brut, tout le
    //     reste est un trop-perçu, y compris entre le brut et l'arrondi.
    let due_before = invoice_settlements::amount_due(&mut *tx, invoice_id).await?;
    let (settled_amount, rounding_account_id, fee_line) =
        match invoice_settlements::classify_payment(amount, due_before, dunning_fees) {
            PaymentAgainstDue::Overpayment => {
                return Err(DbError::InvalidInput(format!(
                    "overpayment: amountDue={due_before}, amount={amount}"
                )));
            }
            PaymentAgainstDue::Ordinary => (amount, None, None),
            // (4ter) Story 67-1a — règlement avec frais : le compte de produit est
            //        relu au moment d'écrire (D2, M4) et comparé à la créance ; le
            //        compte d'arrondi n'est exigé que s'il reste un écart (règle 4).
            PaymentAgainstDue::SettlesWithFees { settled, fee } => {
                let fee_account =
                    company_dunning_settings::fee_income_account_for_write(&mut tx, company_id)
                        .await?;
                invoice_settlements::refuse_if_claim_account(
                    &mut tx,
                    company_id,
                    fee_account,
                    receivable_account_id,
                    ClaimSubject::Designated(GapAccountRole::DunningFeeIncome),
                )
                .await?;
                let rounding = if (amount - settled - fee).is_zero() {
                    None
                } else {
                    let rounding = company_invoice_settings::rounding_account_for_write(
                        &mut tx,
                        company_id,
                        crate::errors::RoundingContext::Payment,
                    )
                    .await?;
                    invoice_settlements::refuse_if_claim_account(
                        &mut tx,
                        company_id,
                        rounding,
                        receivable_account_id,
                        ClaimSubject::Designated(GapAccountRole::Rounding),
                    )
                    .await?;
                    Some(rounding)
                };
                (
                    settled,
                    rounding,
                    Some(FeeLine {
                        account_id: fee_account,
                        amount: fee,
                    }),
                )
            }
            // (4bis) Le compte d'arrondi n'est exigé QUE s'il y a un écart, et il
            //        est revérifié ici, au moment d'écrire (AC 4) — puis comparé
            //        à la créance (Story 15-6b, AC3 bis) : son type, contrôlé, ne
            //        suffit pas, celui d'un compte qui porte des écritures se
            //        change avec confirmation.
            PaymentAgainstDue::SettlesWithRounding { raw_due } => {
                let rounding = company_invoice_settings::rounding_account_for_write(
                    &mut tx,
                    company_id,
                    crate::errors::RoundingContext::Payment,
                )
                .await?;
                invoice_settlements::refuse_if_claim_account(
                    &mut tx,
                    company_id,
                    rounding,
                    receivable_account_id,
                    ClaimSubject::Designated(GapAccountRole::Rounding),
                )
                .await?;
                (raw_due, Some(rounding), None)
            }
        };
    let fee_amount = fee_line.map_or(Decimal::ZERO, |f| f.amount);

    // (5) Exercice OUVERT couvrant la date de règlement.
    let fy = fiscal_years::find_open_covering_date(&mut tx, company_id, settled_on)
        .await?
        .ok_or(DbError::FiscalYearInvalid)?;

    // (6) `D contrepartie (payé) / C créance (réglé)`, plus l'écart d'arrondi
    //     s'il y en a un.
    let label = invoice_number.unwrap_or_else(|| invoice_id.to_string());
    let journal = match choice {
        SettlementChoice::BankTransfer { .. } => Journal::Banque,
        // ⚠️ Le journal Caisse ne vaut que pour la caisse ; un compte interne
        // quelconque (compensation) relève des opérations diverses. On ne peut
        // pas le deviner du seul `account_id`, donc OD — neutre et exact.
        SettlementChoice::InternalAccount { .. } => Journal::OD,
    };
    let je = journal_entries::create_in_tx(
        &mut tx,
        fy.id,
        // Story 35-8a2 (#431) : au nom de l'utilisateur (`AConvertir`, Epic 36).
        Acteur::utilisateur(user_id),
        NewJournalEntry {
            company_id,
            entry_date: settled_on,
            journal,
            description: format!("Règlement facture {label}"),
            project_id,
            lines: invoice_settlements::settlement_journal_lines(
                counterparty_account_id,
                receivable_account_id,
                amount,
                settled_amount,
                rounding_account_id,
                fee_line,
            )?,
        },
        // Flux automatique : garde de postabilité désactivée (14-3b, D-A0).
        false,
    )
    .await?;

    // (7) La liaison — au montant RÉGLÉ : le reste brut quand le paiement solde
    //     avec un écart, sans quoi le reste dû resterait à ±0.0050.
    invoice_settlements::create_in_tx(
        &mut tx,
        NewInvoiceSettlement {
            company_id,
            invoice_id,
            journal_entry_id: je.entry.id,
            // Règlement unitaire : toute la créance de l'écriture (Story 43-1a).
            journal_entry_line_id: None,
            amount: settled_amount,
            fee_amount,
            settled_on,
            kind: crate::entities::SettlementKind::Choice(choice),
        },
    )
    .await?;

    // (8) ⛔ `paid_at` est la PROJECTION du résiduel à zéro, pas un drapeau.
    //
    // ⛔ **`version` bouge À CHAQUE règlement, partiel compris** (Story 25-4-c2,
    // #480). C'est l'invariant dont dépend le verrou optimiste de l'acceptation
    // d'un rapprochement (`accept_one_invoice`, `UPDATE invoices … AND version = ?`) :
    // **tout écrit qui change le reste dû d'une facture incrémente `version` dans
    // la même transaction.** L'acceptation lit le reste dû sur son instantané ;
    // un règlement partiel validé depuis, qui n'incrémentait pas `version`,
    // passait sous son contrôle — la facture finissait réglée deux fois. Les
    // autres écrivains le tiennent déjà : l'acceptation elle-même, l'annulation
    // d'un règlement (`cancel_settlement_in_tx`, les deux branches), l'émission
    // d'un avoir (`credit_notes::create_credit_note`) et la dévalidation
    // (`invoices::unvalidate`). Un nouvel écrivain qui y manquerait rouvrirait
    // la course.
    let due_after = invoice_settlements::amount_due(&mut *tx, invoice_id).await?;
    let fully_settled = due_after <= Decimal::ZERO;
    let paid_at =
        fully_settled.then(|| settled_on.and_hms_opt(0, 0, 0).expect("minuit est valide"));
    let marked = sqlx::query(
        "UPDATE invoices SET paid_at = ?, version = version + 1, updated_at = NOW(3) \
         WHERE id = ? AND company_id = ? AND status = 'validated'",
    )
    .bind(paid_at)
    .bind(invoice_id)
    .bind(company_id)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?;
    // Le verrou de l'étape (1) rend ce cas impossible aujourd'hui ; s'il se
    // produisait, le règlement serait écrit SANS incrémenter `version` et
    // l'invariant ci-dessus serait rompu en silence : on refuse tout.
    if marked.rows_affected() != 1 {
        return Err(DbError::Invariant(
            "règlement : la facture n'a pas pu être marquée modifiée (version)".into(),
        ));
    }

    // (8 bis) Le lettrage de la pièce (Story 15-1a2-i, P4) : une facture soldée
    //     est lettrée `document` avec ses règlements. L'exercice tenu est celui
    //     de l'écriture de règlement, verrouillé en (5). ⛔ Un règlement n'est
    //     jamais refusé à cause du lettrage : la synchronisation s'abstient plutôt que
    //     de refuser (compte non lettrable, périodes closes).
    letterings::sync_invoice_in_tx(
        &mut tx,
        company_id,
        invoice_id,
        fy.id,
        Actor {
            user_id,
            api_key_id: None,
        },
    )
    .await?;

    // (9) ⛔ L'audit, dans la MÊME transaction. Un règlement est un fait
    //     comptable : s'il s'enregistre sans laisser de trace, la piste d'audit
    //     ment par omission — et l'action est nommée d'après son EFFET RÉEL, un
    //     règlement partiel n'étant pas `invoice.paid`.
    let action = if fully_settled {
        "invoice.paid"
    } else {
        "invoice.partially_settled"
    };
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::user(
            user_id,
            action,
            "invoice",
            invoice_id,
            Some(serde_json::json!({
                "paid_via": "manual_settlement",
                "settlement_type": choice.type_str(),
                "settlement_journal_entry_id": je.entry.id,
                "settled_amount": settled_amount,
                "paid_amount": amount,
                "dunning_fee_amount": fee_amount,
                "rounding_difference": amount - settled_amount - fee_amount,
                "settled_on": settled_on,
                "amount_due_after": due_after,
                "fully_settled": fully_settled,
            })),
        ),
    )
    .await?;

    let (invoice, lines, amount_settled) =
        read_after_write_in_tx(&mut tx, company_id, invoice_id).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(SettlementOutcome {
        journal_entry_id: je.entry.id,
        amount_due_after: due_after,
        fully_settled,
        invoice,
        lines,
        amount_settled,
    })
}

// ---------------------------------------------------------------------------
// Story 25-4-d2a (#384, #490) — solder le reste d'une facture
// ---------------------------------------------------------------------------

/// Un reste d'arrondi reste **sous** l'unité de 5 centimes : à partir de 0.05,
/// la nature `rounding` est refusée (Story 25-4-d2a, AC 4).
const ROUNDING_WRITE_OFF_LIMIT: Decimal = Decimal::from_parts(5, 0, 0, false, 2);

/// Ce que rend un solde : l'écriture créée, le montant soldé (le reste exact), et
/// la facture telle que le commit l'écrit, lue dans la transaction (cf.
/// [`SettlementOutcome`], Story 33-6, #450).
#[derive(Debug, Clone)]
pub struct WriteOffOutcome {
    pub journal_entry_id: i64,
    pub amount: Decimal,
    pub invoice: Invoice,
    pub lines: Vec<InvoiceLine>,
    pub amount_settled: Decimal,
    pub amount_due: Decimal,
}

/// Solde **tout** le reste dû d'une facture validée, en l'imputant au compte de
/// sa nature (Story 25-4-d2a, #384, #490). Patron : [`settle_invoice`].
///
/// - Le montant n'est pas fourni : c'est le reste **exact** (brut), si bien que
///   la créance tombe à zéro. La garde contre un écran périmé ou une tentative
///   rejouée est `expected_version` — la facture verrouillée doit la porter.
/// - Escompte et perte corrigent la TVA au prorata des taux de la facture
///   (`write_off_vat_shares`), débitée sur le compte de TVA due **courant**
///   (comme l'avoir) ; frais bancaires et reste d'arrondi, non.
/// - ⛔ **Tant qu'un solde existe, la facture est payée** : il éteint tout le
///   reste, et aucun autre règlement ne s'annule avant lui
///   (`SettlementCancelBlocker::WriteOffExists`).
/// - ⛔ **Aucun compte d'écart n'est la créance** (Story 15-6b, #474, AC3 bis) :
///   le compte de la nature, celui du reste d'arrondi et celui de TVA due sont
///   comparés par **identifiant** à la créance lue sur la vente — le contrôle de
///   type des comptes désignés ne suffit pas (un compte qui porte des écritures
///   change de type avec confirmation, et une créance retypée en passif passe
///   le type de la TVA due). Chaque comparaison suit la lecture de son compte
///   et celle de la créance ; l'ordre des refus est donc celui des lectures :
///   **nature** (`role: write_off_nature`, ou `rounding` pour la nature
///   `rounding`), **reste d'arrondi** (`role: rounding` — même colonne de
///   réglage), **TVA due** (`role: vat_payable`). Le premier égal est nommé ;
///   une nature égale à la créance précède les refus de configuration du reste
///   d'arrondi et de la TVA due, et le refus de type de celle-ci.
/// - ⛔ **La TVA due doit rester un passif** (Story 36-9, #1044) : son accesseur
///   ([`company_invoice_settings::vat_payable_account_for_write`]) refuse, sous
///   son verrou, un compte retypé depuis sa désignation —
///   `DesignatedAccountsWrongType`, le refus de la validation d'une facture
///   (Story 35-3) —, après l'absent ou l'archivé et avant le non imputable
///   (tous deux `ConfigurationRequired`). Ce refus précède la comparaison de la
///   TVA due à la créance : une TVA due désignée sur la créance qui n'est pas un
///   passif (restée un actif, ou retypée en charge ou en produit) est nommée par
///   son type.
#[allow(clippy::too_many_arguments)]
pub async fn write_off_invoice(
    pool: &MySqlPool,
    user_id: i64,
    company_id: i64,
    invoice_id: i64,
    nature: SettlementWriteOffNature,
    settled_on: NaiveDate,
    expected_version: i32,
) -> Result<WriteOffOutcome, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    // (1) Verrou facture + gardes : statut, déjà payée, version, date.
    #[allow(clippy::type_complexity)]
    let (
        status,
        sale_entry_id,
        project_id,
        invoice_number,
        invoice_date,
        paid_at,
        version,
        rounding_amount,
    ): (
        String,
        Option<i64>,
        Option<i64>,
        Option<String>,
        NaiveDate,
        Option<chrono::NaiveDateTime>,
        i32,
        Decimal,
    ) = sqlx::query_as(
        "SELECT status, journal_entry_id, project_id, invoice_number, date, paid_at, version, \
                rounding_amount \
         FROM invoices WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .bind(invoice_id)
    .bind(company_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(map_db_error)?
    .ok_or(DbError::NotFound)?;

    if status != "validated" {
        return Err(DbError::IllegalStateTransition(format!(
            "seule une facture validée peut être soldée (statut actuel : '{status}')"
        )));
    }
    // ⛔ Une facture réglée avant l'existence de `invoice_settlements` porte
    // `paid_at` SANS aucune ligne : son reste dû vaudrait tout son TTC
    // (`invoices.rs`, garde de dévalidation). L'avoir pose la même garde.
    if paid_at.is_some() {
        return Err(DbError::InvalidInput("invoiceAlreadyPaid".into()));
    }
    if version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    let sale_entry_id = sale_entry_id
        .ok_or_else(|| DbError::Invariant("facture validée sans écriture de vente".into()))?;
    // Même tolérance d'un jour que `settle_invoice`.
    if settled_on < invoice_date - chrono::Duration::days(1) {
        return Err(DbError::InvalidInput("settledOnBeforeInvoiceDate".into()));
    }

    // (2) Le reste exact.
    let amount = invoice_settlements::amount_due(&mut *tx, invoice_id).await?;
    if amount <= Decimal::ZERO {
        return Err(DbError::InvalidInput("nothingToWriteOff".into()));
    }
    // (3) Un reste d'arrondi reste sous l'unité de 5 centimes.
    if nature == SettlementWriteOffNature::Rounding && amount >= ROUNDING_WRITE_OFF_LIMIT {
        return Err(DbError::InvalidInput("writeOffRoundingTooLarge".into()));
    }

    // (4) Le compte de la nature, relu et revérifié au moment d'écrire ; la
    //     créance, lue sur l'écriture de vente par le lecteur partagé
    //     (Story 15-6a).
    let nature_account_id =
        company_invoice_settings::write_off_account_for_write(&mut tx, company_id, nature).await?;
    let receivable_account_id: i64 =
        invoice_settlements::sale_receivable_account(&mut tx, company_id, sale_entry_id)
            .await?
            .ok_or_else(|| DbError::Invariant("écriture de vente sans ligne de débit".into()))?;
    // (4 bis) Story 15-6b — le compte de la nature n'est pas la créance, comparé
    //         aussitôt la créance lue (la nature a été lue avant elle ; aucun
    //         refus métier ne les sépare, et aucune lecture ne s'avance). La
    //         nature `rounding` lit la colonne du compte d'arrondi : son rôle est
    //         `rounding`.
    invoice_settlements::refuse_if_claim_account(
        &mut tx,
        company_id,
        nature_account_id,
        receivable_account_id,
        ClaimSubject::Designated(if nature == SettlementWriteOffNature::Rounding {
            GapAccountRole::Rounding
        } else {
            GapAccountRole::WriteOffNature
        }),
    )
    .await?;

    // (5) La TVA corrigée, au prorata des taux (escompte, perte), et les taux
    //     attendus de la facture — la suite des lignes de TVA due de son
    //     écriture de vente, que la décision de codage apparie (correctif #2167).
    let (shares, attendus) = if nature.corrects_vat() {
        // Story 49-1a (AC10 c) : les lignes chiffrées seules. Une ligne neutre
        // ne changerait rien (`vat_breakdown_by_rate` écarte le taux 0) ; le
        // filtre dit l'intention.
        let lines: Vec<(Decimal, Decimal)> = sqlx::query_as(
            "SELECT line_total, vat_rate FROM invoice_lines \
             WHERE invoice_id = ? AND line_type = 'priced'",
        )
        .bind(invoice_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let total_ttc = kesh_core::accounting::vat::invoice_total_ttc_rounded(
            lines.iter().copied(),
            rounding_amount,
        );
        let attendus = solde_tva::taux_attendus(&lines);
        (
            kesh_core::accounting::vat::write_off_vat_shares(lines, total_ttc, amount),
            attendus,
        )
    } else {
        (Vec::new(), Vec::new())
    };
    // (5 bis) La fraction de centime d'un reste exact à quatre décimales va au
    //         compte de différences d'arrondi (convention du règlement au centime) ;
    //         la nature `rounding` l'y impute déjà tout entière.
    //         Ordre des verrous de ce flux (Story 15-5e1) : compte de la nature
    //         (étape 4), puis compte d'arrondi (ici), puis compte de TVA due, puis
    //         exercice (étape 6) — l'ordre « arrondi, puis TVA » suit celui de la
    //         validation d'une facture arrondie. Ce n'est PAS une absence de cycle :
    //         le règlement client par compte interne verrouille `FOR UPDATE` le
    //         compte qu'on lui désigne, TVA due comprise, et l'insertion des lignes
    //         de l'écriture reprend ces comptes (verrous partagés, `fk_jel_account`)
    //         APRÈS l'exercice. Un interblocage reste donc possible ; la route est
    //         rejouée (`write_off_invoice_handler`, enveloppe `retry_on_deadlock`),
    //         cf. la règle au doc-comment de `invoices::validate_invoice`.
    //         Depuis la Story 15-5d, la validation verrouille elle aussi la TVA
    //         due (et la créance), EN PARTAGÉ, après le compte d'arrondi et AVANT
    //         l'exercice — le même ordre « arrondi, puis TVA due » que ce flux ; un
    //         interblocage restant entre eux est rejoué par les deux routes.
    let rounding_account_id = if nature == SettlementWriteOffNature::Rounding {
        Some(nature_account_id)
    } else if amount != invoice_settlements::amount_due_to_centime(amount) {
        let rounding = company_invoice_settings::write_off_account_for_write(
            &mut tx,
            company_id,
            SettlementWriteOffNature::Rounding,
        )
        .await?;
        // Story 15-6b — le compte du reste d'arrondi n'est pas la créance.
        invoice_settlements::refuse_if_claim_account(
            &mut tx,
            company_id,
            rounding,
            receivable_account_id,
            ClaimSubject::Designated(GapAccountRole::Rounding),
        )
        .await?;
        Some(rounding)
    } else {
        None
    };

    let vat_account_id = if shares.is_empty() {
        None
    } else {
        let vat =
            company_invoice_settings::vat_payable_account_for_write(&mut tx, company_id).await?;
        // Story 15-6b — la TVA due n'est pas la créance. Depuis la Story 36-9
        // (#1044), l'accesseur refuse une TVA due qui n'est plus un passif ; mais
        // une créance retypée en passif puis désignée TVA due passe ce contrôle :
        // cette comparaison reste la garde contre `D 1100 / C 1100`.
        invoice_settlements::refuse_if_claim_account(
            &mut tx,
            company_id,
            vat,
            receivable_account_id,
            ClaimSubject::Designated(GapAccountRole::VatPayable),
        )
        .await?;
        Some(vat)
    };

    // (6) Exercice ouvert, puis l'écriture au journal OD.
    let fy = fiscal_years::find_open_covering_date(&mut tx, company_id, settled_on)
        .await?
        .ok_or(DbError::FiscalYearInvalid)?;
    let label = invoice_number.unwrap_or_else(|| invoice_id.to_string());
    // (6 bis) Correctif #2167 — la décision de codage (AC-1), après les verrous
    //         du flux (comptes, TVA due, exercice) et avant `create_in_tx` :
    //         version codée si l'écriture de vente est codée taux par taux, que
    //         les contrôles de fond ne la refusent pas et que la date n'est pas
    //         dans une période de TVA déposée ; sinon le repli, l'écriture de la
    //         0.27.0. Les frais bancaires, le reste d'arrondi et un escompte dont
    //         toutes les parts s'arrondissent à zéro (`shares` vide) ne lisent
    //         rien de plus. Aucun verrou exclusif : comptes et `vat_returns` en
    //         partagé, dans l'ordre de `create_in_tx` (module `solde_tva`).
    let share_vat = if shares.is_empty() {
        None
    } else {
        solde_tva::decider_codage_du_solde(
            &mut tx,
            company_id,
            invoice_id,
            sale_entry_id,
            settled_on,
            &attendus,
            &shares,
            |attrs| {
                invoice_settlements::write_off_journal_lines_with_vat(
                    nature_account_id,
                    receivable_account_id,
                    vat_account_id,
                    rounding_account_id,
                    amount,
                    &shares,
                    Some(attrs),
                )
            },
        )
        .await?
    };
    let je = journal_entries::create_in_tx(
        &mut tx,
        fy.id,
        // Story 35-8a2 (#431) : au nom de l'utilisateur (`AConvertir`, Epic 36).
        Acteur::utilisateur(user_id),
        NewJournalEntry {
            company_id,
            entry_date: settled_on,
            journal: Journal::OD,
            description: format!("Solde facture {label} — {}", nature.entry_label()),
            project_id,
            lines: invoice_settlements::write_off_journal_lines_with_vat(
                nature_account_id,
                receivable_account_id,
                vat_account_id,
                rounding_account_id,
                amount,
                &shares,
                share_vat.as_deref(),
            )?,
        },
        // Flux automatique : garde de postabilité désactivée (14-3b, D-A0) ; le
        // compte de la nature a été revérifié imputable en (4).
        false,
    )
    .await?;

    // (7) La ligne de solde, par le même `create_in_tx` que les règlements.
    let vat_json = invoice_settlements::write_off_vat_json(&shares);
    invoice_settlements::create_in_tx(
        &mut tx,
        NewInvoiceSettlement {
            company_id,
            invoice_id,
            journal_entry_id: je.entry.id,
            // Solde unitaire : toute la créance de l'écriture (Story 43-1a).
            journal_entry_line_id: None,
            amount,
            fee_amount: Decimal::ZERO,
            settled_on,
            kind: SettlementKind::WriteOff {
                nature,
                account_id: nature_account_id,
                vat: vat_json.clone(),
            },
        },
    )
    .await?;

    // (8) La facture est payée ; `version` bouge (invariant de `settle_invoice`).
    let paid_at = settled_on.and_hms_opt(0, 0, 0).expect("minuit est valide");
    let marked = sqlx::query(
        "UPDATE invoices SET paid_at = ?, version = version + 1, updated_at = NOW(3) \
         WHERE id = ? AND company_id = ? AND status = 'validated'",
    )
    .bind(paid_at)
    .bind(invoice_id)
    .bind(company_id)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?;
    if marked.rows_affected() != 1 {
        return Err(DbError::Invariant(
            "solde : la facture n'a pas pu être marquée modifiée (version)".into(),
        ));
    }

    // (8 bis) Le lettrage de la pièce (Story 15-1a2-i, P4) : le solde éteint la
    //     facture, qui est lettrée `document` avec ses règlements et son solde.
    //     Exercice tenu : celui de l'écriture de solde, verrouillé en (6).
    letterings::sync_invoice_in_tx(
        &mut tx,
        company_id,
        invoice_id,
        fy.id,
        Actor {
            user_id,
            api_key_id: None,
        },
    )
    .await?;

    // (9) L'audit, dans la même transaction.
    let vat_corrected: Decimal = shares.iter().map(|s| s.vat_amount).sum();
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::user(
            user_id,
            "invoice.written_off",
            "invoice",
            invoice_id,
            Some(serde_json::json!({
                "write_off_nature": nature.as_str(),
                "written_off_amount": amount,
                "vat_corrected": vat_corrected,
                "write_off_vat": vat_json,
                "settlement_journal_entry_id": je.entry.id,
                "settled_on": settled_on,
            })),
        ),
    )
    .await?;

    let (invoice, lines, amount_settled) =
        read_after_write_in_tx(&mut tx, company_id, invoice_id).await?;
    let amount_due = invoice_settlements::amount_due(&mut *tx, invoice_id).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(WriteOffOutcome {
        journal_entry_id: je.entry.id,
        amount,
        invoice,
        lines,
        amount_settled,
        amount_due,
    })
}

// ---------------------------------------------------------------------------
// Story 25-3-a-1 (#414) — annuler un règlement client
// ---------------------------------------------------------------------------

/// Ce qui empêche d'annuler le règlement `settlement_id` — la **tête** client
/// (rang 1, puis rang 1 bis : un solde existe — Story 25-4-d2a), puis la queue
/// commune sur son écriture (rangs 2 à 5, dont le 2 bis — Story 15-1a2-0).
///
/// ⛔ **Une seule fonction pour lire et pour écrire** : `GET …/settlements`
/// l'appelle pour masquer le bouton avant le clic, [`cancel_settlement_in_tx`]
/// pour refuser. Une lecture qui divergerait de l'écriture afficherait un
/// bouton qui échoue.
///
/// `dating` (Story 53-6a) : celle que la contre-passation recevra —
/// `OriginDate` depuis la fiche ([`cancel_settlement`], Story 63-1, #1752) comme
/// pour le dé-rapprochement ; `Today(jour)` n'est plus passé que par les tests
/// de la queue (#1759).
///
/// Règlement introuvable (ou d'une autre société) → [`DbError::NotFound`].
pub async fn settlement_cancel_blocker(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    settlement_id: i64,
    dating: CancellationDating,
) -> Result<Option<SettlementCancelHit>, DbError> {
    settlement_cancel_blocker_unlinking(conn, company_id, settlement_id, None, dating).await
}

/// [`settlement_cancel_blocker`], avec l'**exemption étroite** du rang 3 pour
/// la transaction bancaire `unlinking` que l'on dé-rapproche (Story 25-3-b) —
/// cf. [`settlement_entry_cancel_blocker`]. ⛔ Le rang 1 n'est écrit qu'ici :
/// le dé-rapprochement d'un règlement client l'appelle, il ne le recopie pas.
pub async fn settlement_cancel_blocker_unlinking(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    settlement_id: i64,
    unlinking: Option<i64>,
    dating: CancellationDating,
) -> Result<Option<SettlementCancelHit>, DbError> {
    let (entry_id, head) = settlement_cancel_head(conn, company_id, settlement_id).await?;
    if head.is_some() {
        return Ok(head);
    }
    settlement_entry_cancel_blocker(conn, company_id, entry_id, unlinking, dating).await
}

/// La **tête** client des motifs d'annulation d'un règlement — rang 1
/// (facture créditée) et rang 1 bis (un solde existe) —, et l'écriture du
/// règlement. Extraite de [`settlement_cancel_blocker_unlinking`], qui
/// l'appelle avant la queue commune ; le dé-rapprochement d'un règlement
/// groupé (Story 43-1a, revue P1 B-5) l'appelle pour **chaque** facture, puis
/// la queue **une fois** pour l'écriture commune. ⛔ Les rangs 1 et 1 bis ne
/// sont écrits qu'ici.
pub(crate) async fn settlement_cancel_head(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    settlement_id: i64,
) -> Result<(i64, Option<SettlementCancelHit>), DbError> {
    // Story 25-4-d2a : un solde existe-t-il sur la facture, et ce règlement
    // en est-il un ?
    let row: Option<(i64, String, String, bool)> = sqlx::query_as(
        "SELECT s.journal_entry_id, i.status, s.settlement_type, \
                EXISTS (SELECT 1 FROM invoice_settlements w \
                        WHERE w.invoice_id = s.invoice_id AND w.company_id = s.company_id \
                          AND w.settlement_type = 'write_off') \
         FROM invoice_settlements s \
         JOIN invoices i ON i.id = s.invoice_id AND i.company_id = s.company_id \
         WHERE s.id = ? AND s.company_id = ?",
    )
    .bind(settlement_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let (entry_id, status, settlement_type, write_off_exists) = row.ok_or(DbError::NotFound)?;

    // Rang 1. ⚠️ Une facture qui porte un règlement ne peut être que
    // `validated` ou `cancelled` : l'encaissement exige `validated`, la
    // dévalidation refuse une facture réglée, et `cancelled` ne naît en
    // production que de l'avoir. Hors `validated`, c'est donc un avoir.
    // ⚠️ Depuis la Story 25-4-a (#456), l'avoir est refusé sur une facture
    // réglée : ce rang ne se déclenche plus que sur un état HÉRITÉ — des données
    // antérieures à la 0.12.1 (la 0.12.0 acceptait cet avoir), restaurées ou
    // mises à jour sur place.
    if status != "validated" {
        return Ok((
            entry_id,
            Some((SettlementCancelBlocker::InvoiceCredited, None, None)),
        ));
    }
    // Rang 1 bis (Story 25-4-d2a) : annuler d'abord le solde. Le solde lui-même
    // reste annulable.
    if write_off_exists && settlement_type != "write_off" {
        return Ok((
            entry_id,
            Some((SettlementCancelBlocker::WriteOffExists, None, None)),
        ));
    }
    Ok((entry_id, None))
}

/// Retire **toutes** les lignes `invoice_settlements` d'une écriture de
/// règlement groupé (Story 43-1a, #823, AC7 étape 4) — le seul `DELETE` des
/// règlements hors de [`cancel_settlement_in_tx`], tenu dans ce module comme
/// l'exige l'inventaire des écrivains (`letterings_lexical.rs`, AC8 de la
/// 15-1a2-i).
///
/// ⛔ À n'appeler que par `grouped_settlements::cancel_in_tx`, **après** le
/// délettrage de chaque facture du groupe et **avant** la contre-passation de
/// l'écriture devenue sans propriétaire (D4) ; rend le nombre de lignes
/// retirées.
pub(crate) async fn delete_grouped_settlements_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    entry_id: i64,
) -> Result<u64, DbError> {
    Ok(
        sqlx::query(
            "DELETE FROM invoice_settlements WHERE company_id = ? AND journal_entry_id = ?",
        )
        .bind(company_id)
        .bind(entry_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?
        .rows_affected(),
    )
}

/// Ce que rend une annulation de règlement.
#[derive(Debug, Clone)]
pub struct SettlementCancellation {
    /// L'écriture inverse, datée selon la datation reçue — en production,
    /// toujours de l'écriture de règlement, depuis la fiche (Story 63-1) comme
    /// pour le dé-rapprochement (Story 53-6a).
    pub reversal_journal_entry_id: i64,
    /// Le reste dû après l'annulation.
    pub amount_due_after: Decimal,
}

/// Annule un règlement client **dans une transaction fournie**, sans `BEGIN`
/// ni `COMMIT` (Story 25-3-a-1, #414).
///
/// Contre-passe l'écriture de règlement — datée selon `dating` (Story 53-6a,
/// #1674) : `OriginDate` depuis la fiche ([`cancel_settlement`], Story 63-1,
/// #1752) comme pour le dé-rapprochement ; `Today(jour)` ne sert plus qu'aux
/// tests de la queue (#1759) —, **retire** la ligne
/// `invoice_settlements` (arbitrage : retirée, non marquée annulée — le
/// résiduel se calcule depuis cette table), projette `paid_at` et journalise.
///
/// ⛔ **Forme `_in_tx` publique, et rien qui présuppose l'appelant HTTP** : le
/// dé-rapprochement (Story 25-3-b, `reconciliation_cancel::cancel_in_tx`)
/// l'appelle après avoir défait le lien bancaire dans la même transaction — ce
/// qui lève le rang 3 sans aucune exemption.
///
/// ⛔ **Qui refuse** : ce geste ne refuse lui-même que les rangs 1, 1 bis, 2 et
/// 2 bis — le lettrage de pièce figé par la période, Story 15-1a2-0
/// ([`DbError::SettlementNotCancellable`]) ; les rangs 3, 4, `PeriodLocked`
/// (sous `OriginDate`) et 5 sont refusés par la contre-passation, avec son
/// erreur canonique (409 `EntryNotReversable`, 400 qui nomme les comptes, 400
/// `PeriodLocked`, 400 `FiscalYearInvalid`). Une seule garde par motif : deux
/// gardes du même motif masqueraient chacune la mutation de l'autre.
///
/// `acteur` est l'auteur du geste, clé d'API comprise (Story 36-4, #1131) : le
/// délettrage de la pièce, la contre-passation (son lettrage compris) et
/// l'entrée `invoice.settlement_cancelled` le portent tous trois.
///
/// N'exécute **pas** de rollback : l'appelant, propriétaire de la transaction,
/// en est responsable.
pub async fn cancel_settlement_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    invoice_id: i64,
    settlement_id: i64,
    acteur: Acteur,
    dating: CancellationDating,
) -> Result<SettlementCancellation, DbError> {
    // (1) Verrou facture — même ordre que `settle_invoice`.
    let locked: Option<i64> =
        sqlx::query_scalar("SELECT id FROM invoices WHERE id = ? AND company_id = ? FOR UPDATE")
            .bind(invoice_id)
            .bind(company_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?;
    locked.ok_or(DbError::NotFound)?;

    // (2) Verrou sur la ligne de règlement, scopée par société ET facture : un
    //     règlement d'une autre facture n'existe pas pour cette route.
    //     Story 28-4a (#642, W25) : `settlement_bank_account_id` ajouté à cette
    //     instruction (même ligne, même clé primaire, verrou inchangé).
    //     Story 67-1a : `fee_amount` lu de même, pour l'audit (part de frais
    //     contre-passée avec l'écriture).
    let settlement: Option<(i64, Decimal, NaiveDate, Option<i64>, Decimal)> = sqlx::query_as(
        "SELECT journal_entry_id, amount, settled_on, settlement_bank_account_id, fee_amount \
         FROM invoice_settlements \
         WHERE id = ? AND company_id = ? AND invoice_id = ? FOR UPDATE",
    )
    .bind(settlement_id)
    .bind(company_id)
    .bind(invoice_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let (entry_id, amount, settled_on, settlement_bank_account_id, fee_amount) =
        settlement.ok_or(DbError::NotFound)?;

    // (2-bis) ⛔ Verrou sur l'EXERCICE de l'écriture de règlement — et sur
    //     l'écriture elle-même, jointe. Sans lui, le rang 2 serait une lecture
    //     sans verrou : une clôture (`fiscal_years::close`, un simple `UPDATE`)
    //     validée entre cette lecture et la contre-passation passerait
    //     inaperçue, et l'on annulerait un règlement d'exercice clos. Le socle
    //     ne le rattraperait pas : il verrouille bien l'exercice de l'origine,
    //     mais APRÈS cette lecture, et n'en relit jamais le statut.
    //     Patron : `journal_entries::delete_in_tx`, qui verrouille écriture et
    //     exercice dans la même requête. *(Passe 1 de revue de code.)*
    //
    //     ⚠️ La lecture du rang 2, plus bas, reste une lecture sans verrou — et
    //     elle voit l'état juste : la clôture concurrente attend désormais ce
    //     verrou, et l'instantané de lecture de la transaction ne se fige qu'à
    //     sa première lecture non verrouillante, qui vient APRÈS.
    //
    //     Sa valeur est GARDÉE (Story 15-1a2-i) : c'est l'exercice tenu de la
    //     dissolution de l'étape (3 bis).
    let settlement_fiscal_year_id: i64 = sqlx::query_scalar(
        "SELECT fy.id FROM journal_entries je \
         JOIN fiscal_years fy ON fy.id = je.fiscal_year_id \
         WHERE je.id = ? AND je.company_id = ? FOR UPDATE",
    )
    .bind(entry_id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?
    .ok_or(DbError::NotFound)?;

    // Story 28-4a (#642, W25) — règlement par virement vers un compte clos :
    // lecture non verrouillante APRÈS (2-bis), avant les motifs de (3) —
    // l'instantané « ne se fige qu'à sa première lecture non verrouillante,
    // qui vient APRÈS » le verrou (2-bis) (ci-dessus) ; règle de placement de
    // `bank_accounts::ensure_open_in_tx`. Ne lit pas `archived`. Revérifiée sous
    // verrou après l'étape (6) (Story 29-4b, #651).
    if let Some(bank_account_id) = settlement_bank_account_id {
        super::bank_accounts::ensure_open_in_tx(tx, company_id, bank_account_id).await?;
    }

    // (3) Les motifs du geste. Rangs 1, 1 bis, 2 et 2 bis : refusés ici.
    //     Rangs 3-5 : laissés au socle, qui les refuse avec son erreur
    //     canonique. ⛔ Le 2 bis (Story 15-1a2-0) est refusé ICI : le socle ne
    //     le connaît pas, et la contre-passation dissoudrait un lettrage figé.
    if let Some((
        blocker @ (SettlementCancelBlocker::InvoiceCredited
        | SettlementCancelBlocker::WriteOffExists
        | SettlementCancelBlocker::FiscalYearClosed
        | SettlementCancelBlocker::DocumentLetteringInClosedPeriods),
        _,
        _,
    )) = settlement_cancel_blocker(tx, company_id, settlement_id, dating).await?
    {
        return Err(DbError::SettlementNotCancellable { blocker });
    }

    // (3 bis) Le lettrage de la pièce se défait AVANT la contre-passation
    //     (Story 15-1a2-i, P4) — après les refus, pour que la cause rendue
    //     reste celle du refus (P5) : la contre-passation lettre ensuite le
    //     règlement avec son miroir (15-1a-ii R6), et la créance redevient
    //     ouverte. Aucun groupe (règlement partiel) → no-op. L'exercice tenu est
    //     celui de l'écriture de règlement, verrouillé en (2-bis) et ouvert
    //     (rang 2) ; le rang 2 bis garantit qu'une ligne du groupe est en
    //     période ouverte.
    letterings::dissolve_invoice_document_group_in_tx(
        tx,
        company_id,
        invoice_id,
        settlement_fiscal_year_id,
        // Story 36-4 (#1131) : l'acteur du geste, clé comprise.
        acteur,
    )
    .await?;

    // (4) La contre-passation, au titre de ce règlement et de lui seul.
    let reversal = journal_entries::reverse_owned_in_tx(
        tx,
        company_id,
        entry_id,
        // Story 36-4 (#1131) : l'acteur du geste, clé comprise.
        acteur,
        ReversalAuthority::ClientSettlement { settlement_id },
        dating,
    )
    .await?;

    // (5) Le retrait.
    sqlx::query("DELETE FROM invoice_settlements WHERE id = ? AND company_id = ?")
        .bind(settlement_id)
        .bind(company_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;

    // (6) ⛔ `paid_at` est la PROJECTION du résiduel : il retombe à `NULL` si
    //     le résiduel redevient positif, et seulement alors. Un résiduel resté
    //     ≤ 0 le laisse intact — branche défensive, que l'application ne
    //     produit pas (trop-perçu refusé ; facture créditée arrêtée au rang 1).
    //     ⚠️ `version` et `updated_at` bougent **toujours** : une annulation
    //     change toujours le reste dû (invariant de la Story 25-4-c2).
    //
    //     La comparaison reste au **brut**, et elle est juste (Story 25-4-c3-b,
    //     AC 6) : un règlement soldé avec écart a été enregistré au reste brut,
    //     son retrait rend donc exactement le reste brut d'avant — et la
    //     contre-passation de l'étape (4) retourne ses trois lignes, écart
    //     compris.
    let due_after = invoice_settlements::amount_due(&mut **tx, invoice_id).await?;
    let sql = if due_after > Decimal::ZERO {
        "UPDATE invoices SET paid_at = NULL, version = version + 1, updated_at = NOW(3) \
         WHERE id = ? AND company_id = ?"
    } else {
        "UPDATE invoices SET version = version + 1, updated_at = NOW(3) \
         WHERE id = ? AND company_id = ?"
    };
    let marked = sqlx::query(sql)
        .bind(invoice_id)
        .bind(company_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    // Même garde que `settle_invoice` (Story 25-4-c2) : une annulation qui ne
    // marquerait pas la facture romprait l'invariant de version.
    if marked.rows_affected() != 1 {
        return Err(DbError::Invariant(
            "annulation de règlement : la facture n'a pas pu être marquée modifiée (version)"
                .into(),
        ));
    }

    // (6 bis) Story 29-4b (#651, W25, AC6) — règlement par virement :
    //     revérification VERROUILLANTE du compte clos (`closed_on` seul, jamais
    //     `archived` : un archivé ne se rouvre pas), en DERNIÈRE acquisition de
    //     verrou — après la dernière écriture, avant l'audit. Posée plus tôt, elle
    //     tiendrait le compte avant `companies` (clé étrangère de la
    //     contre-passation), à rebours des routes de gestion du compte. Voir
    //     `bank_accounts::recheck_open_locked_in_tx` (dont son angle mort
    //     `innodb_snapshot_isolation`).
    if let Some(bank_account_id) = settlement_bank_account_id {
        super::bank_accounts::recheck_open_locked_in_tx(tx, company_id, bank_account_id).await?;
    }

    // (7) L'audit du GESTE. ⚠️ La contre-passation a déjà écrit
    //     `journal_entry.reversed` sur l'écriture : deux lignes, c'est voulu —
    //     l'une dit le fait comptable, l'autre le geste métier.
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            "invoice.settlement_cancelled",
            "invoice",
            invoice_id,
            Some(serde_json::json!({
                "settlementId": settlement_id,
                "settledAmount": amount,
                "feeAmount": fee_amount,
                "settledOn": settled_on,
                "settlementJournalEntryId": entry_id,
                "reversalJournalEntryId": reversal.entry.id,
                "amountDueAfter": due_after,
            })),
        ),
    )
    .await?;

    Ok(SettlementCancellation {
        reversal_journal_entry_id: reversal.entry.id,
        amount_due_after: due_after,
    })
}

/// Ce que rend [`cancel_settlement`] : l'annulation, et la facture telle que le
/// commit l'écrit, lue dans la transaction (cf. [`SettlementOutcome`], Story 33-6,
/// #450).
#[derive(Debug, Clone)]
pub struct CancelledSettlement {
    /// L'écriture inverse, datée du règlement (ou du solde), dans son exercice
    /// (Story 63-1, #1752).
    pub reversal_journal_entry_id: i64,
    /// Le reste dû après l'annulation.
    pub amount_due_after: Decimal,
    pub invoice: Invoice,
    pub lines: Vec<InvoiceLine>,
    pub amount_settled: Decimal,
}

/// Annule un règlement client (ou un solde), transaction comprise — enveloppe de
/// [`cancel_settlement_in_tx`], qui relit la facture avant le commit.
///
/// La lecture vit ici, non dans la forme `_in_tx` : le dé-rapprochement réemploie
/// celle-ci et n'a pas besoin de la facture (C-e334-9).
///
/// ⚠️ **Datée de l'écriture d'origine** (Story 63-1, #1752, D1) : la
/// contre-passation prend la date du règlement — ou du solde, sa correction de
/// TVA comprise —, dans son exercice ([`CancellationDating::OriginDate`]), et non
/// le jour : datée du jour, une annulation faite après la fin de l'exercice du
/// règlement faussait deux exercices. Une écriture sous la borne du verrou est
/// refusée par le socle (`DbError::PeriodLocked`, 400) ; la fiche l'annonce
/// d'avance ([`settlement_cancel_blocker`] sous la même datation). Aucune date du
/// jour n'est donc reçue.
///
/// `acteur` : l'auteur du geste, clé d'API comprise (Story 36-4, #1131).
pub async fn cancel_settlement(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    invoice_id: i64,
    settlement_id: i64,
) -> Result<CancelledSettlement, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let done = async {
        let done = cancel_settlement_in_tx(
            &mut tx,
            company_id,
            invoice_id,
            settlement_id,
            acteur,
            CancellationDating::OriginDate,
        )
        .await?;
        let (invoice, lines, amount_settled) =
            read_after_write_in_tx(&mut tx, company_id, invoice_id).await?;
        Ok::<_, DbError>(CancelledSettlement {
            reversal_journal_entry_id: done.reversal_journal_entry_id,
            amount_due_after: done.amount_due_after,
            invoice,
            lines,
            amount_settled,
        })
    }
    .await;
    match done {
        Ok(done) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(done)
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}
