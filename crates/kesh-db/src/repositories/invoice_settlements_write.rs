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
use kesh_core::accounting::VatRounding;
use kesh_core::accounting::vat;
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
use crate::repositories::diminutions_tva;
use crate::repositories::invoice_settlements::{
    ClaimSubject, FeeLine, GapAccountRole, PartDeSolde, PaymentAgainstDue,
};
use crate::repositories::journal_entries::{CancellationDating, ReversalAuthority};
use crate::repositories::letterings;
use crate::repositories::reconciliation::{
    InvoiceDateAllowance, InvoiceDateWindow, rent_advance_allowed,
};
use crate::repositories::settlement_cancellation::{
    SettlementCancelHit, settlement_entry_cancel_blocker,
};
use crate::repositories::{
    audit_log, company_dunning_settings, company_invoice_settings, fiscal_years, invoice_reminders,
    invoice_settlements, invoices, journal_entries, solde_tva, vat_transfert,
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
    acteur: Acteur,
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
    //
    // Story 116-1 (#223) — un loyer sans TVA s'encaisse jusqu'à un mois d'avance.
    // La borne est celle du rapprochement ; la condition se lit sous le verrou de
    // la facture, et seulement quand la borne ordinaire est dépassée.
    let window = InvoiceDateWindow::for_payment_date(settled_on);
    let allowance = InvoiceDateAllowance {
        rent_advance: invoice_date > window.latest_invoice_date
            && rent_advance_allowed(&mut *tx, company_id, invoice_id).await?,
        // Ce geste ne lit que la borne haute : l'ancienneté n'y a jamais borné.
        ..InvoiceDateAllowance::default()
    };
    if window.payment_is_too_early(invoice_date, allowance) {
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
            // La réconciliation applique la même règle (Story 111-9, #1033) :
            // `accept_one_invoice` et `settle_invoices_in_tx` refusent une
            // transaction de carte avec le même code.
            //
            // Story 38-11b (AC-3) — `provider` lu dans la même instruction : un
            // compte PayPal → `BankAccountIsProvider`, après « clos » et la carte.
            // L'acceptation d'une proposition « facture » ne passe pas ici, mais
            // elle est refusée en amont pour un compte de prestataire (Story
            // 74-1, #1468 : pré-vol de `post_accept` et rejugement sous verrou
            // en fin de lot).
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

    // (4 quinquies) Story 87-2a (AC-11 S1) — le transfert de la TVA différée
    //     d'une facture écrite en contre-prestations reçues, au prorata du
    //     montant RÉGLÉ sur le reste dû lu en (4), sous le verrou de la facture :
    //     après tous les refus existants qui précèdent l'exercice, avant lui
    //     (AC-12). Une facture sans ligne différée (convenu) ne lit rien de plus
    //     et garde l'écriture et l'audit d'avant (AC-7).
    let transfert = vat_transfert::transfert_du_reglement_in_tx(
        &mut tx,
        company_id,
        vat_transfert::PieceRef::Invoice(invoice_id),
        settled_on,
        settled_amount,
        due_before,
        kesh_core::accounting::vat_transfert::Issue::Encaissee,
        receivable_account_id,
        1,
        &mut vat_transfert::ComptesTva::default(),
    )
    .await?;

    // (5) Exercice OUVERT couvrant la date de règlement.
    let fy = fiscal_years::find_open_covering_date(&mut tx, company_id, settled_on)
        .await?
        .ok_or(DbError::FiscalYearInvalid)?;

    // (6) `D contrepartie (payé) / C créance (réglé)`, plus l'écart d'arrondi
    //     s'il y en a un ; les lignes de transfert À LA FIN (AC-9).
    let mut entry_lines = invoice_settlements::settlement_journal_lines(
        counterparty_account_id,
        receivable_account_id,
        amount,
        settled_amount,
        rounding_account_id,
        fee_line,
    )?;
    entry_lines.extend(transfert.lignes.iter().cloned());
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
        acteur,
        NewJournalEntry {
            company_id,
            entry_date: settled_on,
            journal,
            description: format!("Règlement facture {label}"),
            project_id,
            lines: entry_lines,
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
    letterings::sync_invoice_in_tx(&mut tx, company_id, invoice_id, fy.id, acteur).await?;

    // (9) ⛔ L'audit, dans la MÊME transaction. Un règlement est un fait
    //     comptable : s'il s'enregistre sans laisser de trace, la piste d'audit
    //     ment par omission — et l'action est nommée d'après son EFFET RÉEL, un
    //     règlement partiel n'étant pas `invoice.paid`.
    let action = if fully_settled {
        "invoice.paid"
    } else {
        "invoice.partially_settled"
    };
    let mut details = serde_json::json!({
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
    });
    // Story 87-2a (AC-13) : `vat_transfer`, seulement quand un transfert est écrit.
    vat_transfert::avec_transfert(&mut details, &transfert);
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(acteur, action, "invoice", invoice_id, Some(details)),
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
    /// Les avertissements de document du solde (Story 85-5, AC-1, AC-7 :
    /// `VAT_DOCUMENT_NOT_CODED`), vides si rien.
    pub warnings: Vec<serde_json::Value>,
}

/// Solde **tout** le reste dû d'une facture validée, en l'imputant au compte de
/// sa nature (Story 25-4-d2a, #384, #490). Patron : [`settle_invoice`].
///
/// - Le montant n'est pas fourni : c'est le reste **exact** (brut), si bien que
///   la créance tombe à zéro. La garde contre un écran périmé ou une tentative
///   rejouée est `expected_version` — la facture verrouillée doit la porter.
/// - Escompte et perte corrigent la TVA au prorata des taux de la facture
///   (`write_off_vat_shares`), débitée sur le compte de TVA **que la vente a
///   crédité** pour chaque taux (lu sur l'écriture de vente, Story 85-1, #1198 :
///   comme l'avoir, jamais le réglage du moment) ; frais bancaires et reste
///   d'arrondi, non.
/// - ⛔ **Tant qu'un solde existe, la facture est payée** : il éteint tout le
///   reste, et aucun autre règlement ne s'annule avant lui
///   (`SettlementCancelBlocker::WriteOffExists`).
/// - ⛔ **Aucun compte d'écart n'est la créance** (Story 15-6b, #474, AC3 bis) :
///   le compte de la nature et celui du reste d'arrondi sont comparés par
///   **identifiant** à la créance lue sur la vente — le contrôle de type des
///   comptes désignés ne suffit pas (un compte qui porte des écritures change de
///   type avec confirmation). Chaque comparaison suit la lecture de son compte
///   et celle de la créance ; l'ordre des refus est donc celui des lectures :
///   **nature** (`role: write_off_nature`, ou `rounding` pour la nature
///   `rounding`), puis **reste d'arrondi** (`role: rounding` — même colonne de
///   réglage). Une ligne de TVA **de la vente** sur la créance n'est pas une
///   ligne de TVA (écriture retouchée) : `SALE_VAT_NOT_FOUND`.
/// - ⛔ **Les comptes de TVA se lisent sur la vente, pas dans les réglages**
///   (Story 85-1, #1198) : si une part de TVA est à corriger, les lignes de TVA
///   de l'écriture de vente sont lues par
///   [`invoice_settlements::sale_vat_lines`] (recoupées avec la TVA attendue et
///   l'arrondi figé), chaque part allant au compte de la ligne de **son** taux.
///   Ces comptes se verrouillent en partage, par identifiant ; un compte archivé
///   ou absent refuse `InactiveOrInvalidAccounts`. Le **type** du compte
///   n'est plus contrôlé (le refus `DesignatedAccountsWrongType` de la Story
///   36-9 est levé) : « mêmes comptes que l'origine, seule l'inactivité bloque ».
#[allow(clippy::too_many_arguments)]
pub async fn write_off_invoice(
    pool: &MySqlPool,
    acteur: Acteur,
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
        vat_rounding,
    ): (
        String,
        Option<i64>,
        Option<i64>,
        Option<String>,
        NaiveDate,
        Option<chrono::NaiveDateTime>,
        i32,
        Decimal,
        String,
    ) = sqlx::query_as(
        "SELECT status, journal_entry_id, project_id, invoice_number, date, paid_at, version, \
                rounding_amount, vat_rounding \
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

    // (1 bis) Story 87-7c (AC-1) — aucun solde daté d'avant la dernière transition
    //         vivante de la facture, quelle que soit la nature.
    super::vat_mode_transitions::refuser_si_date_avant_transition_in(
        &mut tx,
        company_id,
        vat_transfert::PieceRef::Invoice(invoice_id),
        settled_on,
    )
    .await?;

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

    // (5) La TVA corrigée, au prorata du pied (escompte, perte).
    //
    // Story 85-5 (AC-1, AC-5) : si la nature corrige la TVA et qu'une entrée au
    // moins a une base non nulle au prorata, le solde passe par la décision de
    // codage (étape 4, après l'exercice (6)) ; les lignes de l'écriture de vente
    // sont lues ici, UNE fois. Deux ventilations par la même fonction : par code
    // (version codée, écriture de vente ET document codés) et par taux (le repli,
    // lignes d'avant).
    //
    // Story 87-2a (AC-11 S2) — PRÉSÉANCE du transfert sur la ventilation de 85-5 :
    // les restes différés de la facture sont lus ICI, pour toute nature, avant la
    // ventilation. Une facture à reste non nul (écrite en contre-prestations
    // reçues) prend le chemin du transfert — sans `VentilationDuSolde`, sans
    // lecture de la TVA de la vente, sans décision de codage, sans bases C-5-21
    // ni `untaxed_part`, sauf une part déjà déclarée d'une facture transitionnée
    // (87-7b2, AC-2) ; des restes vides (convenu) laissent 85-5 inchangé. Les
    // refus de la lecture (`several_deferred_accounts`, `wrong_side`) sont rendus
    // ici, avant le compte d'arrondi (ordre propre à S2, AC-12). Un reste nul
    // d'une facture transitionnée suit 85-5, sur les comptes de sa part déjà
    // déclarée (87-7b2, AC-1).
    let piece = vat_transfert::PieceRef::Invoice(invoice_id);
    let restes = vat_transfert::restes_de_la_piece_in_tx(&mut tx, company_id, piece).await?;
    let differe = restes.a_un_reste();
    // Story 87-7b2 (AC-1, AC-2) — la part du reste dû déjà déclarée, sur ses comptes
    // de TVA, quand une transition vivante porte sur la facture (art. 106 OTVA) ;
    // `None` sinon : rien ne change.
    let ordinaires = if nature.corrects_vat() {
        super::vat_mode_transitions::facture_sous_transition_in(
            &mut tx,
            company_id,
            invoice_id,
            sale_entry_id,
        )
        .await?
        .map(|(p, _)| kesh_core::accounting::vat_mode_transition::parts_ordinaires(&p))
    } else {
        None
    };
    let mut expected_vat = std::collections::BTreeMap::new();
    let mut ventilation: Option<VentilationDuSolde> = None;
    let mut lignes_facture: Vec<InvoiceLine> = Vec::new();
    let shares = if nature.corrects_vat() && !differe {
        // Story 49-1a (AC10 c) : les lignes chiffrées seules. Une ligne neutre
        // ne changerait rien (le prorata écarte le taux 0) ; le filtre dit
        // l'intention.
        let lines: Vec<InvoiceLine> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {} FROM invoice_lines WHERE invoice_id = ? AND line_type = 'priced'",
            crate::repositories::invoices::LINE_COLUMNS
        )))
        .bind(invoice_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(map_db_error)?;
        // Story 85-3 (AC-8, AC-11) : le pied de la facture, selon SA règle,
        // arrondi figé compris — le total du prorata et la TVA attendue.
        let regle = VatRounding::try_from(vat_rounding)
            .map_err(|e| DbError::Invariant(format!("règle d'arrondi de la facture : {e}")))?;
        let pied = crate::repositories::invoices::pied_des_lignes(
            &lines
                .iter()
                .map(crate::repositories::invoices::ligne_pied_de_facture)
                .collect::<Vec<_>>(),
            regle,
            kesh_core::accounting::pied::ArrondiPied::Fige(rounding_amount),
        )?;
        // La TVA que l'écriture de vente a écrite (Story 85-1, projection du
        // pied par 85-3) : le lecteur recoupe les lignes de TVA de la vente avec elle.
        expected_vat = pied.tva_attendue_par_taux();
        let par_taux = vat::entrees_par_taux(&pied.par_taux);
        // Portée de la décision (AC-1) : une base non nulle au prorata (les
        // bases sont les mêmes par taux et par code).
        if vat::une_base_non_nulle(&par_taux, pied.total, amount) {
            let lignes_vente =
                invoice_settlements::sale_entry_lines(&mut tx, company_id, sale_entry_id).await?;
            // Story 86-4a (AC-13, AC-15) : la forme de la vente, lue sur son
            // écriture ; une vente en TDFN n'a aucune TVA à corriger ni à relire
            // (`expected` vide, mutation 12 ; jamais la ventilation par taux,
            // mutation 18).
            let forme_vente =
                diminutions_tva::forme_de_la_vente(&mut tx, company_id, &lignes_vente).await?;
            // Le statut TVA de la date du solde, lu UNE fois (la décision de
            // l'étape 4 le reçoit). La ventilation TDFN vaut pour le cas (a) — date
            // en TDFN — et pour le cas (c) — vente à TVA comprise, code d'activité
            // ou non (Story 86-4c, AC-8) — ; une vente sans TVA comprise (bases à
            // codes sans catégorie : exportations, prestations exonérées) à une date
            // effective suit l'Epic 85.
            let statut =
                crate::repositories::vat_settings::status_at_on(&mut tx, company_id, settled_on)
                    .await?;
            let tdfn = diminutions_tva::cas_de_la_forme(
                kesh_core::accounting::vat_lines::service_documents_codes(&statut),
                forme_vente,
            )
            .sans_tva_separee();
            if tdfn {
                expected_vat = std::collections::BTreeMap::new();
            }
            // Document codé (définitions) : chaque ligne chiffrée porte un code.
            let chiffrees: Vec<&InvoiceLine> = lines
                .iter()
                .filter(|l| crate::repositories::sale_documents_vat::est_chiffree(l))
                .collect();
            let document_code =
                !chiffrees.is_empty() && chiffrees.iter().all(|l| l.vat_code_id.is_some());
            let par_code =
                (!tdfn && document_code && diminutions_tva::ecriture_de_vente_codee(&lignes_vente))
                    .then(|| vat::entrees_par_code(&pied.par_taux));
            let (parts_codees, sans_tva) = match &par_code {
                Some(e) => (
                    vat::write_off_vat_shares(e, pied.total, amount),
                    vat::parts_sans_tva(e, pied.total, amount),
                ),
                None => (Vec::new(), Vec::new()),
            };
            // Revue de code P1 (H1, C-5-21) : la base d'une part sans TVA s'écrit
            // en ligne de base codée au débit du compte de la nature, sauf si
            // celui-ci est une charge (un code de vente au débit d'une charge est
            // refusé, `VAT_SALE_CODE_ON_EXPENSE_DEBIT`) : alors l'avertissement
            // `untaxed_part`. Type lu sous le verrou de l'étape (4).
            let nature_est_une_charge = if sans_tva.is_empty() && !tdfn {
                false
            } else {
                crate::repositories::accounts::roles_types_by_ids(
                    &mut tx,
                    company_id,
                    &[nature_account_id],
                    crate::repositories::journal_entries::Lecture::Verrouillante,
                )
                .await?
                .first()
                .is_some_and(|(_, _, typ)| typ == "Expense")
            };
            // Story 86-4a (AC-14) : en TDFN, la ventilation par code au prorata
            // TVA comprise ; aucune sur un compte de nature de type charge.
            let bases_tdfn = if tdfn && !nature_est_une_charge {
                bases_tdfn_du_solde(
                    &lignes_vente,
                    invoice_settlements::amount_due_to_centime(amount),
                )?
            } else {
                Vec::new()
            };
            ventilation = Some(VentilationDuSolde {
                lignes_vente,
                document_code,
                tva_par_code: par_code
                    .as_deref()
                    .map(tva_du_pied_par_code)
                    .unwrap_or_default(),
                parts_codees,
                sans_tva,
                nature_est_une_charge,
                forme_vente,
                bases_tdfn,
                ventilation_tdfn: tdfn,
                statut,
            });
        }
        // Story 86-4a (AC-11) : les lignes de la facture soldée, pour la position
        // des avertissements du taux net (aucune lecture de plus).
        lignes_facture = lines;
        if ventilation.as_ref().is_some_and(|v| v.ventilation_tdfn) {
            // Story 86-4a (C-4-7) : aucune TVA corrigée, `write_off_vat` = `[]`.
            Vec::new()
        } else {
            vat::write_off_vat_shares(&par_taux, pied.total, amount)
        }
    } else {
        Vec::new()
    };
    // (5 bis) La fraction de centime d'un reste exact à quatre décimales va au
    //         compte de différences d'arrondi (convention du règlement au centime) ;
    //         la nature `rounding` l'y impute déjà tout entière.
    //         Ordre des verrous de ce flux (Story 15-5e1) : compte de la nature
    //         (étape 4), puis compte d'arrondi (ici), puis comptes de TVA de la
    //         vente (Story 85-1), puis exercice (étape 6) — l'ordre « arrondi, puis TVA » suit celui de la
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

    // (5 bis-2) Story 87-2a (AC-11 S2, AC-12) — le transfert d'une facture
    //           différée, après le compte d'arrondi et avant l'exercice. Le solde
    //           est toujours le dernier règlement (`regle = du_avant = amount`) :
    //           escompte et perte ÉTEIGNENT le différé (`Eteinte`, rien n'est
    //           déclaré, aucun compte de TVA due lu) ; frais bancaires et reste
    //           d'arrondi le font NAÎTRE (`Encaissee`, la créance est réputée
    //           reçue, C-2a-5).
    let transfert = if differe {
        let issue = if nature.corrects_vat() {
            kesh_core::accounting::vat_transfert::Issue::Eteinte
        } else {
            kesh_core::accounting::vat_transfert::Issue::Encaissee
        };
        Some(
            vat_transfert::transfert_des_restes_in_tx(
                &mut tx,
                company_id,
                piece,
                &restes,
                amount,
                amount,
                issue,
                receivable_account_id,
                1,
                &mut vat_transfert::ComptesTva::default(),
            )
            .await?,
        )
    } else {
        None
    };
    // Les parts éteintes passent à `write_off_journal_lines` comme `PartDeSolde`
    // (compte différé, `tax_deferred` à base déclarée, groupe propre) : le débit
    // de la nature est alors `montant − Σ impôt éteint` (AC-11 S2).
    let parts_eteintes: Vec<PartDeSolde> = match &transfert {
        Some(t) => {
            parts_de_solde_eteintes(&mut tx, company_id, invoice_id, invoice_date, t).await?
        }
        None => Vec::new(),
    };

    // (5 ter) Story 85-1 (#1198) — les comptes de TVA de la VENTE, lus sur son
    //         écriture : seulement s'il y a une part de TVA à corriger (C-1-9 :
    //         un solde sans TVA, ou dont la part arrondit à zéro, ne lit pas la
    //         vente). Chaque part va au compte de la ligne de son taux — la
    //         vente est écrite par taux croissant, les parts par taux
    //         décroissant, d'où l'appariement par taux et non par position.
    //
    //         Story 85-5 (AC-5) : deux appariements, celui du repli (par taux,
    //         ci-dessus) et celui de la version codée (chaque part à la ligne de
    //         TVA de la vente de SON code, ce qui lève la limite « un seul compte
    //         de TVA » de 85-1). La vente est lue une fois ; un défaut de
    //         recoupement (`SALE_VAT_NOT_FOUND`) ne remonte que pour le chemin que
    //         la décision retient. Les comptes des deux appariements se
    //         verrouillent ensemble, avant l'exercice.
    let parts_codees: &[vat::VatRateShare] = ventilation
        .as_ref()
        .map_or(&[], |v| v.parts_codees.as_slice());
    let mut vat_lines: Option<Vec<invoice_settlements::SaleVatLine>> =
        if shares.is_empty() && parts_codees.is_empty() {
            None
        } else {
            match invoice_settlements::sale_vat_lines(
                &mut tx,
                company_id,
                sale_entry_id,
                &expected_vat,
                rounding_amount,
            )
            .await
            {
                Ok(l) => Some(l),
                Err(DbError::SaleVatNotFound { .. }) => None,
                Err(e) => return Err(e),
            }
        };
    // Story 87-7b2 (AC-1) — une facture sous transition vivante au différé nul :
    // chaque ligne de TVA codée va au compte où sa TVA se trouve (rôle `tax`), code
    // par code ; montants, codes et groupes restent ceux de la vente. Un code sans
    // part se retire (l'appariement refuse s'il en demande une) ; un code à deux
    // comptes : `SALE_VAT_NOT_FOUND`, rien d'écrit. Une vente à lignes différées
    // soldées sans transition vivante n'a pas de compte à corriger : même refus. Une
    // vente au convenu, elle, garde ses lignes : sa TVA y est, transition
    // contre-passée comprise (dont les lignes différées s'annulent).
    if !differe {
        vat_lines = match (&ordinaires, vat_lines.take()) {
            (Some(parts), Some(l)) => aux_comptes_ordinaires(l, parts),
            (None, Some(l))
                if restes.est_nul()
                    && l.iter()
                        .any(|x| x.vat_role.is_some_and(|r| r.is_deferred())) =>
            {
                None
            }
            (_, l) => l,
        };
    }
    let not_found = || DbError::SaleVatNotFound {
        sale_entry_id,
        expected: expected_vat.iter().map(|(r, a)| (*r, *a)).collect(),
    };
    let appariement_repli: Result<Vec<PartDeSolde>, ()> =
        apparier_par_taux(&shares, vat_lines.as_deref(), receivable_account_id);
    // Les groupes de l'écriture du solde : un par code écrit (parts taxées, et
    // bases des parts sans TVA quand elles s'écrivent), codes croissants.
    let groupes: Vec<(i64, bool)> = match &ventilation {
        Some(v) => v.groupes(),
        None => Vec::new(),
    };
    let appariement_code: Result<Vec<PartDeSolde>, ()> = match &ventilation {
        Some(v) if !v.parts_codees.is_empty() => apparier_par_code(
            &v.parts_codees,
            &v.tva_par_code,
            vat_lines.as_deref(),
            receivable_account_id,
            &groupes,
        ),
        Some(_) | None => Ok(Vec::new()),
    };
    let bases_codees: Vec<invoice_settlements::BaseDeSolde> = match &ventilation {
        Some(v) => v.bases_codees(&groupes)?,
        None => Vec::new(),
    };
    // Story 87-7b2 (AC-2) — l'état mêlé : la part déjà déclarée, en plus de la part
    // éteinte.
    let melees = match (&transfert, &ordinaires) {
        (Some(_), Some(parts)) => parts_de_solde_ordinaires(
            &mut tx,
            company_id,
            invoice_id,
            invoice_date,
            parts,
            parts_eteintes.len(),
            nature_account_id,
        )
        .await?
        .ok_or_else(not_found)?,
        _ => PartsMelees::default(),
    };
    // Verrou partagé, par identifiant croissant (patron de l'avoir) ; un compte
    // archivé ou absent refuse comme `create_in_tx` une créance archivée.
    let mut ids: Vec<i64> = appariement_repli
        .iter()
        .chain(appariement_code.iter())
        .flatten()
        .chain(&melees.parts)
        .map(|p| p.account_id)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    if !ids.is_empty() {
        let locked =
            company_invoice_settings::lock_designated_accounts_in_tx(&mut tx, company_id, &ids)
                .await?;
        if locked.accounts().len() != ids.len() || locked.accounts().iter().any(|a| !a.active) {
            return Err(DbError::InactiveOrInvalidAccounts);
        }
    }

    // (6) Exercice ouvert, puis l'écriture au journal OD.
    let fy = fiscal_years::find_open_covering_date(&mut tx, company_id, settled_on)
        .await?
        .ok_or(DbError::FiscalYearInvalid)?;

    // (6 bis) Story 85-5 (AC-1) — la DÉCISION de codage, à la position de
    //         l'étape 4 : après l'exercice, juste avant l'écriture. Seulement
    //         dans la portée (escompte, perte, base non nulle) ; sinon
    //         l'écriture d'avant, sans avertissement (frais bancaires, reste
    //         d'arrondi, M9).
    let lignes = |parts: Vec<PartDeSolde>, bases: &[invoice_settlements::BaseDeSolde]| {
        invoice_settlements::write_off_journal_lines(
            nature_account_id,
            receivable_account_id,
            rounding_account_id,
            amount,
            &parts,
            bases,
        )
    };
    let lignes_repli = |parts: Vec<PartDeSolde>| lignes(parts, &[]);
    let (entry_lines, parts_ecrites, mut warnings) = match (&transfert, &ventilation) {
        // Story 87-2a (AC-11 S2) — une facture différée : aucune décision de
        // codage ni avertissement ; extinction par les `PartDeSolde`, naissance
        // par les lignes de transfert ajoutées à la fin (AC-9). Story 87-7b2 (AC-2) :
        // la part déjà déclarée d'une facture transitionnée suit la part éteinte.
        (Some(t), _) => {
            let parts: Vec<PartDeSolde> = parts_eteintes
                .iter()
                .chain(&melees.parts)
                .cloned()
                .collect();
            let ecrites = parts.iter().map(|p| p.share.clone()).collect();
            let mut l = lignes(parts, &melees.bases)?;
            l.extend(t.lignes.iter().cloned());
            (l, ecrites, melees.avertissements.clone())
        }
        // Hors portée de la décision (reprise de la v0.29.0, règle a du solde) : le
        // repli simple, sans code, jamais recodé — la reprise des codes de la vente
        // (#2167) ne se décide que dans le bras suivant, en année servie.
        //
        // Quand ce bras porte une TVA : `ventilation` est `None` si la nature ne
        // corrige pas la TVA (`shares` vide), ou si aucune base n'est non nulle
        // au prorata. Dans ce second cas, une part de TVA non nulle suppose une
        // TVA supérieure à sa base : un taux de plus de 50 % sur des bases de
        // moins d'un centime. Aucun taux suisse n'y mène, mais un taux propre à
        // la société va jusqu'à 100 % (`routes/vat.rs`, `validate_rate`) ; test
        // `solde_sans_ventilation_jamais_recode_en_annee_non_servie`.
        (None, None) => (
            lignes_repli(appariement_repli.map_err(|()| not_found())?)?,
            shares.clone(),
            Vec::new(),
        ),
        (None, Some(v)) => {
            let contexte = diminutions_tva::ContexteDecision {
                lignes_vente: &v.lignes_vente,
                document_code: v.document_code,
                statut: &v.statut,
                forme_vente: v.forme_vente,
                invoice_id,
            };
            let tdfn = v.ventilation_tdfn;
            let codees = appariement_code.clone();
            let decision = diminutions_tva::decider_codage_diminution(
                &mut tx,
                company_id,
                settled_on,
                &contexte,
                &diminutions_tva::ETAPES,
                || {
                    if tdfn {
                        // Story 86-4a (AC-14) : la nature par code, TVA comprise.
                        lignes(Vec::new(), &v.bases_tdfn)
                    } else {
                        lignes(codees.map_err(|()| not_found())?, &bases_codees)
                    }
                },
            )
            .await?;
            // Fusion de la release 0.29.0 (correctif #2167 dans l'Epic 85, règle
            // décidée par le Project Lead le 2026-12-23) : un document **non
            // codé** dont l'écriture de vente a été recodée reprend les codes de
            // la vente, taux par taux ([`solde_tva::decider_codage_du_solde`]),
            // **seulement si** l'année de la date du solde est servie ; on ne
            // retire alors que l'avertissement `origin_not_coded`. Un document
            // codé garde la décision de 85-5 ci-dessus. Depuis 87-1a (AC-8), une
            // année en contre-prestations reçues est servie (méthode effective) ;
            // une facture à reste différé n'atteint pas ce bras (transfert, 87-2a).
            // Une ventilation TDFN (86-4a) ne porte aucune TVA : `shares` est vide,
            // #2167 ne la touche pas.
            let recodage: Option<Vec<crate::entities::LineVat>> =
                match (&decision, &appariement_repli) {
                    (
                        diminutions_tva::DecisionDiminution::Coder(_)
                        | diminutions_tva::DecisionDiminution::MiroirSansCode(_),
                        _,
                    )
                    | (_, Err(())) => None,
                    (_, Ok(parts_repli)) => {
                        // Story 87-6a1 (AC-7) — défense en profondeur, doublée par
                        // les contrôles de fond de `decider_codage_du_solde` (rangs
                        // 3 et 5 : `NotRegistered`, `TaxLineNotAllowed`), sans cas
                        // réaliste propre : une année non servie y replie déjà.
                        // Témoin positif : `t7_quater` (`vat_write_off_e2e.rs`),
                        // que la mutation `servi = false` fait rougir.
                        let servi = matches!(
                            kesh_core::accounting::vat_lines::service_documents_codes(&v.statut),
                            kesh_core::accounting::vat_lines::ServiceDocumentsCodes::Servi
                        );
                        if servi
                            && !shares.is_empty()
                            && !v.document_code
                            && diminutions_tva::ecriture_de_vente_codee(&v.lignes_vente)
                        {
                            // Les taux attendus : la TVA du pied par taux (85-3),
                            // taux croissants, sans taux ni TVA nuls.
                            let attendus: Vec<(Decimal, Decimal)> =
                                expected_vat.iter().map(|(r, a)| (*r, *a)).collect();
                            solde_tva::decider_codage_du_solde(
                                &mut tx,
                                company_id,
                                invoice_id,
                                sale_entry_id,
                                settled_on,
                                &attendus,
                                &shares,
                                |attrs| {
                                    lignes(
                                        solde_tva::parts_avec_attributs(parts_repli, attrs)?,
                                        &[],
                                    )
                                },
                            )
                            .await?
                        } else {
                            None
                        }
                    }
                };
            // Story 86-4a (AC-15, mutation 18) : le repli d'une vente en TDFN porte
            // la nature au montant entier, sans code ni TVA ; jamais la
            // ventilation par taux.
            let repli_simple = || {
                if tdfn {
                    lignes_repli(Vec::new())
                } else {
                    lignes_repli(appariement_repli.clone().map_err(|()| not_found())?)
                }
            };
            // La version recodée d'un repli : les parts du repli, chacune avec
            // les attributs de la ligne de TVA de la vente de son taux ;
            // `origin_not_coded` seul retiré des avertissements.
            let recoder = |attrs: &[crate::entities::LineVat],
                           avertissements: Vec<serde_json::Value>| {
                let parts = solde_tva::parts_avec_attributs(
                    appariement_repli.as_deref().map_err(|()| not_found())?,
                    attrs,
                )?;
                let ecrites: Vec<vat::VatRateShare> =
                    parts.iter().map(|p| p.share.clone()).collect();
                let restants: Vec<serde_json::Value> = avertissements
                    .into_iter()
                    .filter(|a| a["details"]["reason"] != "origin_not_coded")
                    .collect();
                Ok::<_, DbError>((lignes(parts, &[])?, ecrites, restants))
            };
            // `match` exhaustif, sans bras par défaut (C-5-15 : la variante de
            // 86-4a fait rougir ce site). `untaxed_part` ne s'ajoute jamais à un
            // repli (AC-7).
            match decision {
                diminutions_tva::DecisionDiminution::Coder(ecrites) => (
                    ecrites,
                    v.parts_codees.clone(),
                    // `untaxed_part` : la nature est une charge, la base des parts
                    // sans TVA n'a pas pu s'écrire codée (C-5-21). Story 86-4a
                    // (AC-14, C-4-11) : en TDFN, `expense_nature_account`.
                    if tdfn && v.nature_est_une_charge {
                        vec![diminutions_tva::avertissement_nature_de_charge()]
                    } else if v.nature_est_une_charge && !v.sans_tva.is_empty() {
                        let codes: Vec<i64> = v.sans_tva.iter().map(|(c, _)| *c).collect();
                        vec![diminutions_tva::avertissement_part_sans_tva(&codes)]
                    } else {
                        Vec::new()
                    },
                ),
                // Un repli codé par #2167 n'est plus « non codé » : sans
                // `origin_not_coded`, seul avertissement qu'il retire (M1).
                diminutions_tva::DecisionDiminution::ReplierSignale(avertissement) => {
                    match &recodage {
                        Some(attrs) => recoder(attrs, vec![avertissement])?,
                        None => (repli_simple()?, shares.clone(), vec![avertissement]),
                    }
                }
                diminutions_tva::DecisionDiminution::ReplierSansAvertissement => match &recodage {
                    Some(attrs) => recoder(attrs, Vec::new())?,
                    None => (repli_simple()?, shares.clone(), Vec::new()),
                },
                // Story 86-4a (AC-15 cas (c)) : aucune correction de TVA, la
                // nature au montant entier sans code, `write_off_vat` = `[]`.
                diminutions_tva::DecisionDiminution::MiroirSansCode(avertissement) => (
                    lignes_repli(Vec::new())?,
                    Vec::new(),
                    avertissement.into_iter().collect(),
                ),
            }
        }
    };

    let label = invoice_number.unwrap_or_else(|| invoice_id.to_string());
    let code_du_groupe = crate::repositories::sale_documents_vat::code_du_groupe(&entry_lines);
    let je = journal_entries::create_in_tx(
        &mut tx,
        fy.id,
        acteur,
        NewJournalEntry {
            company_id,
            entry_date: settled_on,
            journal: Journal::OD,
            description: format!("Solde facture {label} — {}", nature.entry_label()),
            project_id,
            lines: entry_lines,
        },
        // Flux automatique : garde de postabilité désactivée (14-3b, D-A0) ; le
        // compte de la nature a été revérifié imputable en (4).
        false,
    )
    .await?;
    // Story 86-4a (AC-11, C-4a-8, C-4a-9) : les avertissements du taux net de
    // l'écriture (eux seuls, C-5-8), `line` = position de la première ligne
    // chiffrée de la facture soldée portant le code du groupe.
    warnings.extend(
        crate::repositories::sale_documents_vat::avertissements_de_taux_net(
            &je.vat_warnings,
            &code_du_groupe,
            &lignes_facture,
        ),
    );

    // (7) La ligne de solde, par le même `create_in_tx` que les règlements.
    // Story 85-5 (AC-8) : la ventilation écrite (par code si codée).
    let shares = parts_ecrites;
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
    letterings::sync_invoice_in_tx(&mut tx, company_id, invoice_id, fy.id, acteur).await?;

    // (9) L'audit, dans la même transaction.
    // Story 85-5 (AC-1) : les avertissements de la décision en `vatWarnings`
    // (principe 5), non ceux, base × taux, de l'écriture (C-5-8).
    let vat_corrected: Decimal = shares.iter().map(|s| s.vat_amount).sum();
    let mut details = serde_json::json!({
        "write_off_nature": nature.as_str(),
        "written_off_amount": amount,
        "vat_corrected": vat_corrected,
        "write_off_vat": vat_json,
        "settlement_journal_entry_id": je.entry.id,
        "settled_on": settled_on,
    });
    crate::repositories::sale_documents_vat::avec_avertissements(&mut details, &warnings);
    // Story 87-2a (AC-13) : `vat_transfer`, seulement quand un transfert est écrit.
    if let Some(t) = &transfert {
        vat_transfert::avec_transfert(&mut details, t);
    }
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            acteur,
            "invoice.written_off",
            "invoice",
            invoice_id,
            Some(details),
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
        warnings,
    })
}

/// Story 87-6a1 (AC-3) — le taux d'une part éteinte : le taux lu `lu`, ou, s'il
/// manque, celui que portent ses montants (`impôt / base × 100`, deux
/// décimales) ; `0` pour une base nulle seulement.
///
/// Limite (revue P1, L-4) : sur une petite part, le taux déduit n'est pas un taux
/// légal (0,06 sur 0,70 → 8,57) ; il n'est pas arrondi au taux légal le plus
/// proche, qui serait deviné. Seul `ratePercent` de la ventilation en dépend, et
/// seulement si la catégorie du code n'a aucun taux à la date de la facture.
fn taux_de_la_part(lu: Option<Decimal>, base: Decimal, impot: Decimal) -> Decimal {
    match lu {
        Some(t) => t,
        None if base.is_zero() => Decimal::ZERO,
        None => (impot * Decimal::ONE_HUNDRED / base).round_dp(2),
    }
}

/// Story 87-2a (AC-11 S2) — les parts **éteintes** d'un escompte ou d'une perte
/// d'une facture différée, en [`PartDeSolde`] pour `write_off_journal_lines` :
/// compte = le compte différé de la part, attributs `tax_deferred` du code, base
/// déclarée = la base éteinte, groupe propre (1, 2… dans l'ordre des parts, comme
/// `vat_transfert::lignes_de_transfert`) ; `VatRateShare` au **taux de la ligne
/// de facture du code** (le premier, la facture n'en porte qu'un par code), base
/// et TVA éteintes — les mêmes parts alimentent `write_off_vat` (une seule
/// construction). Vide pour une naissance (`Encaissee`).
///
/// Story 87-3a (reprise croisée) — un code sans ligne de facture codée (pièce
/// dont seule l'écriture a été codée, puis transitionnée convenu → reçu) prend
/// **le** taux du code à la date de la facture (`vat_lines::taux_du_code`), non
/// plus un taux nul. Story 87-6a1 (AC-3) — lu tel qu'il était (taux désactivé
/// compris), ou déduit de la part ([`taux_de_la_part`]).
async fn parts_de_solde_eteintes(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    invoice_id: i64,
    invoice_date: chrono::NaiveDate,
    transfert: &vat_transfert::TransfertEcrit,
) -> Result<Vec<PartDeSolde>, DbError> {
    use kesh_core::accounting::vat_lines::VatLineRole;
    use kesh_core::accounting::vat_transfert::Issue;
    let parts: Vec<PartACorriger> = transfert
        .transferts
        .iter()
        .filter(|(_, t)| t.issue == Issue::Eteinte)
        .flat_map(|(_, t)| t.parts_imposees.iter())
        .map(|p| PartACorriger {
            code_id: p.code_id,
            compte_id: p.compte_differe_id,
            role: VatLineRole::TaxDeferred,
            impot: p.impot,
            base: p.base,
        })
        .collect();
    parts_de_solde(tx, company_id, invoice_id, invoice_date, &parts, 0).await
}

/// Une part de TVA qu'un solde corrige : son code, son compte et son rôle.
struct PartACorriger {
    code_id: i64,
    compte_id: i64,
    role: kesh_core::accounting::vat_lines::VatLineRole,
    impot: Decimal,
    base: Decimal,
}

/// Les [`PartDeSolde`] de `parts`, dans l'ordre : ligne de TVA à base déclarée,
/// groupe propre à la suite de `groupes_pris`, `VatRateShare` au taux du code (voir
/// [`parts_de_solde_eteintes`]).
async fn parts_de_solde(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    invoice_id: i64,
    invoice_date: chrono::NaiveDate,
    parts: &[PartACorriger],
    groupes_pris: usize,
) -> Result<Vec<PartDeSolde>, DbError> {
    use kesh_core::accounting::vat_lines::LineVat;
    if parts.is_empty() {
        return Ok(Vec::new());
    }
    let taux: Vec<(i64, Decimal)> = sqlx::query_as(
        "SELECT vat_code_id, vat_rate FROM invoice_lines \
         WHERE invoice_id = ? AND vat_code_id IS NOT NULL ORDER BY position, id",
    )
    .bind(invoice_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let mut sortie = Vec::with_capacity(parts.len());
    for (i, p) in parts.iter().enumerate() {
        let group = groupe_du_solde(groupes_pris + i)?;
        // Story 87-6a1 (AC-3) — le taux ne sert que la ventilation figée du solde
        // (`write_off_vat`, `ratePercent`) ; base et impôt portent les montants.
        // Le code d'une ligne différée existe toujours (clé étrangère `RESTRICT`
        // de `journal_entry_lines.vat_code_id`) : son absence est un invariant
        // rompu. Le taux se lit **tel qu'il était** à la date de la facture,
        // taux désactivé compris ; à défaut (catégorie sans taux à cette date),
        // il se déduit de la part, jamais `0`.
        let rate_percent = match taux.iter().find(|(c, _)| *c == p.code_id) {
            Some((_, t)) => *t,
            None => {
                let code = super::vat_lines::code_lu_de_la_societe(tx, company_id, p.code_id)
                    .await?
                    .ok_or_else(|| {
                        DbError::Invariant(format!(
                            "solde : code TVA {} d'une ligne de TVA introuvable",
                            p.code_id
                        ))
                    })?;
                let lu = match code.rate_category.as_deref() {
                    Some(categorie) => {
                        crate::repositories::vat_rates::find_for_category_at_date_historique(
                            &mut **tx,
                            company_id,
                            code.jurisdiction,
                            categorie,
                            invoice_date,
                        )
                        .await?
                        .map(|r| r.rate)
                    }
                    None => None,
                };
                taux_de_la_part(lu, p.base, p.impot)
            }
        };
        sortie.push(PartDeSolde {
            share: vat::VatRateShare {
                rate_percent,
                base_ht: p.base,
                vat_amount: p.impot,
                vat_code_id: Some(p.code_id),
            },
            account_id: p.compte_id,
            vat: Some(LineVat {
                code_id: p.code_id,
                role: p.role,
                group,
                base_amount: Some(p.base),
                activity_id: None,
            }),
        });
    }
    Ok(sortie)
}

/// Le numéro du groupe de rang `rang` (0-based) d'une écriture de solde.
fn groupe_du_solde(rang: usize) -> Result<i16, DbError> {
    i16::try_from(rang + 1)
        .ok()
        .filter(|g| *g <= 999)
        .ok_or_else(|| DbError::Invariant("solde : trop de parts de TVA".into()))
}

/// Story 87-7b2 (AC-1) — les lignes de TVA de la vente, chacune portée au compte où
/// se trouve la TVA de son code (`parts`, rôle `tax`) ; une ligne sans code ne change
/// pas, une ligne d'un code sans part se retire. `None` : un code sur deux comptes.
fn aux_comptes_ordinaires(
    lignes: Vec<invoice_settlements::SaleVatLine>,
    parts: &[kesh_core::accounting::vat_mode_transition::PartOrdinaire],
) -> Option<Vec<invoice_settlements::SaleVatLine>> {
    let mut sortie = Vec::with_capacity(lignes.len());
    for mut l in lignes {
        if let Some(code) = l.vat_code_id {
            let mut comptes = parts
                .iter()
                .filter(|p| p.code_id == code && !p.impot.is_zero())
                .map(|p| p.compte_id);
            let Some(compte) = comptes.next() else {
                continue;
            };
            if comptes.next().is_some() {
                return None;
            }
            l.account_id = compte;
            l.vat_role = Some(kesh_core::accounting::vat_lines::VatLineRole::Tax);
        }
        sortie.push(l);
    }
    Some(sortie)
}

/// Story 87-7b2 (AC-2) — ce qu'un solde écrit pour la part déjà déclarée d'une
/// facture dont l'autre part est au compte différé.
#[derive(Default)]
struct PartsMelees {
    parts: Vec<PartDeSolde>,
    bases: Vec<invoice_settlements::BaseDeSolde>,
    avertissements: Vec<serde_json::Value>,
}

/// Story 87-7b2 (AC-2) — les parts ordinaires en lignes de solde, leurs groupes à la
/// suite des `eteintes` ; un code sans impôt réduit sa base, sauf sur une nature de
/// type charge, où l'avertissement `untaxed_part` le dit (C-5-21). `None` : un code
/// sur deux comptes de TVA.
async fn parts_de_solde_ordinaires(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    invoice_id: i64,
    invoice_date: chrono::NaiveDate,
    ordinaires: &[kesh_core::accounting::vat_mode_transition::PartOrdinaire],
    eteintes: usize,
    nature_account_id: i64,
) -> Result<Option<PartsMelees>, DbError> {
    use kesh_core::accounting::vat_lines::{LineVat, VatLineRole};
    let mut imposees: Vec<PartACorriger> = Vec::new();
    // La base d'un code sans impôt, tous comptes de produit confondus.
    let mut sans_tva: std::collections::BTreeMap<i64, Decimal> = std::collections::BTreeMap::new();
    for p in ordinaires {
        if p.impot.is_zero() {
            *sans_tva.entry(p.code_id).or_default() += p.base;
        } else if imposees.iter().any(|x| x.code_id == p.code_id) {
            return Ok(None);
        } else {
            imposees.push(PartACorriger {
                code_id: p.code_id,
                compte_id: p.compte_id,
                role: VatLineRole::Tax,
                impot: p.impot,
                base: p.base,
            });
        }
    }
    let parts = parts_de_solde(
        tx,
        company_id,
        invoice_id,
        invoice_date,
        &imposees,
        eteintes,
    )
    .await?;
    let mut melees = PartsMelees {
        parts,
        ..PartsMelees::default()
    };
    if sans_tva.is_empty() {
        return Ok(Some(melees));
    }
    let charge = crate::repositories::accounts::roles_types_by_ids(
        tx,
        company_id,
        &[nature_account_id],
        crate::repositories::journal_entries::Lecture::Verrouillante,
    )
    .await?
    .first()
    .is_some_and(|(_, _, typ)| typ == "Expense");
    if charge {
        let codes: Vec<i64> = sans_tva.into_keys().collect();
        melees.avertissements = vec![diminutions_tva::avertissement_part_sans_tva(&codes)];
        return Ok(Some(melees));
    }
    for (i, (code_id, montant)) in sans_tva.into_iter().enumerate() {
        melees.bases.push(invoice_settlements::BaseDeSolde {
            montant,
            vat: LineVat {
                code_id,
                role: VatLineRole::Base,
                group: groupe_du_solde(eteintes + melees.parts.len() + i)?,
                base_amount: None,
                activity_id: None,
            },
        });
    }
    Ok(Some(melees))
}

/// Story 85-5 — ce que la ventilation d'un solde dans la portée de la décision
/// (AC-1) emporte jusqu'à l'étape 4 : les lignes de la vente (lues une fois), le
/// caractère codé du document, la ventilation par code et ses parts sans TVA.
struct VentilationDuSolde {
    lignes_vente: Vec<invoice_settlements::SaleEntryLine>,
    document_code: bool,
    /// La TVA du pied par code (somme des entrées du code), pour le recoupement
    /// avec les lignes de TVA de la vente de ce code (AC-5).
    tva_par_code: std::collections::BTreeMap<i64, Decimal>,
    /// Les parts codées (TVA non nulle), vides si la vente ou le document n'est
    /// pas codé.
    parts_codees: Vec<vat::VatRateShare>,
    /// Les parts sans TVA à base non nulle, `(code, base)` (AC-7 ; revue de code
    /// P1, H1).
    sans_tva: Vec<(i64, Decimal)>,
    /// Le compte de la nature est une charge : la base des parts sans TVA ne
    /// s'écrit pas codée (refus du rang 8), `untaxed_part` le dit (C-5-21) ;
    /// Story 86-4a (AC-14) : en TDFN, la ligne de nature reste sans code,
    /// `expense_nature_account`.
    nature_est_une_charge: bool,
    /// Story 86-4a (AC-13) — la forme de la vente, lue sur son écriture.
    forme_vente: diminutions_tva::FormeVente,
    /// Story 86-4a (AC-14) — en TDFN, les lignes de nature par code (TVA
    /// comprise, au prorata) ; vides hors TDFN et pour une nature de charge.
    bases_tdfn: Vec<invoice_settlements::BaseDeSolde>,
    /// Story 86-4a — la ventilation TDFN s'applique (cas (a) ou (c)) : aucune
    /// TVA corrigée ; sinon la ventilation de l'Epic 85.
    ventilation_tdfn: bool,
    /// Le statut TVA de la date du solde, lu une fois.
    statut: kesh_core::accounting::vat_settings::StatutTva,
}

/// Story 86-4a (AC-14, C-4a-4, test 5) — la ventilation d'un solde d'une vente
/// en TDFN : `total` (le montant soldé au centime) réparti entre les **codes**
/// de la vente au prorata de leur montant TVA comprise, **relu sur les lignes de
/// base de l'écriture de la vente** (somme par code), par
/// `repartir_au_plus_fort_reste` de 85-3 (aucune seconde fonction de
/// répartition) ; une ligne de base par code au montant non nul, groupes
/// numérotés par code croissant. Un `Err` de la répartition est un défaut de
/// construction → [`DbError::Invariant`].
pub(crate) fn bases_tdfn_du_solde(
    lignes_vente: &[invoice_settlements::SaleEntryLine],
    total: Decimal,
) -> Result<Vec<invoice_settlements::BaseDeSolde>, DbError> {
    use kesh_core::accounting::pied::repartir_au_plus_fort_reste;
    use kesh_core::accounting::vat_lines::{LineVat, VatLineRole, groupes_des_codes};
    let mut bruts: std::collections::BTreeMap<i64, Decimal> = std::collections::BTreeMap::new();
    for l in lignes_vente {
        if let Some(v) = l.vat.as_ref().filter(|v| !v.role.is_tax()) {
            *bruts.entry(v.code_id).or_default() += l.credit - l.debit;
        }
    }
    bruts.retain(|_, m| *m > Decimal::ZERO);
    let somme: Decimal = bruts.values().copied().sum();
    if somme <= Decimal::ZERO {
        return Ok(Vec::new());
    }
    let exactes: Vec<(i64, Decimal)> = bruts
        .iter()
        .map(|(code, brut)| (*code, total * *brut / somme))
        .collect();
    let parts = repartir_au_plus_fort_reste(total, &exactes).map_err(|e| {
        tracing::error!(?e, %total, "solde TDFN : répartition incohérente");
        DbError::Invariant(format!("solde TDFN : répartition incohérente ({e:?})"))
    })?;
    let parts: Vec<(i64, Decimal)> = parts
        .into_iter()
        .filter(|(_, m)| *m > Decimal::ZERO)
        .collect();
    let groupes = groupes_des_codes(parts.iter().map(|(code, _)| *code));
    Ok(parts
        .into_iter()
        .map(|(code, montant)| invoice_settlements::BaseDeSolde {
            montant,
            vat: LineVat {
                code_id: code,
                role: VatLineRole::Base,
                group: groupes.get(&code).copied().unwrap_or(1),
                base_amount: None,
                activity_id: None,
            },
        })
        .collect())
}

impl VentilationDuSolde {
    /// Les groupes de la version codée : `(code, base)` — `base = false` pour la
    /// ligne de TVA d'une part taxée, `true` pour la ligne de base d'une part sans
    /// TVA (si la nature n'est pas une charge) —, codes croissants, la TVA avant la
    /// base d'un même code. Le rang (1-based) est le groupe dans l'écriture du
    /// solde. Revue de code P2 (L-2) : un code à la fois taxé et sans TVA a **deux**
    /// groupes, pour que la base déclarée de sa ligne de TVA compte au formulaire
    /// (elle ne compte que dans un groupe sans ligne de base, C-1-20 de l'Epic 83).
    fn groupes(&self) -> Vec<(i64, bool)> {
        let mut groupes: Vec<(i64, bool)> = self
            .parts_codees
            .iter()
            .filter_map(|p| p.vat_code_id.map(|c| (c, false)))
            .collect();
        if !self.nature_est_une_charge {
            groupes.extend(self.sans_tva.iter().map(|(c, _)| (*c, true)));
        }
        groupes.sort_unstable();
        groupes.dedup();
        groupes
    }

    /// Les lignes de base codées des parts sans TVA (revue de code P1, H1) :
    /// rôle `base`, code de la vente, groupe `(code, base)` ; vides pour une
    /// nature de type charge.
    fn bases_codees(
        &self,
        groupes: &[(i64, bool)],
    ) -> Result<Vec<invoice_settlements::BaseDeSolde>, DbError> {
        use kesh_core::accounting::vat_lines::{LineVat, VatLineRole};
        if self.nature_est_une_charge {
            return Ok(Vec::new());
        }
        self.sans_tva
            .iter()
            .map(|(code, base)| {
                let rang = groupes
                    .iter()
                    .position(|g| *g == (*code, true))
                    .ok_or_else(|| {
                        DbError::Invariant(format!("solde : code {code} sans groupe"))
                    })?;
                let group = i16::try_from(rang + 1)
                    .map_err(|_| DbError::Invariant("solde : groupe hors bornes".into()))?;
                Ok(invoice_settlements::BaseDeSolde {
                    montant: *base,
                    vat: LineVat {
                        code_id: *code,
                        role: VatLineRole::Base,
                        group,
                        base_amount: None,
                        activity_id: None,
                    },
                })
            })
            .collect()
    }
}

/// La TVA du pied par code (Story 85-5, AC-5) : somme des entrées d'un même
/// code ; les entrées non codées sont ignorées.
fn tva_du_pied_par_code(
    entrees: &[vat::EntreeVentilation],
) -> std::collections::BTreeMap<i64, Decimal> {
    let mut m = std::collections::BTreeMap::new();
    for e in entrees {
        if let Some(c) = e.code_id {
            *m.entry(c).or_insert(Decimal::ZERO) += e.tva;
        }
    }
    m
}

/// L'appariement du **repli** (Story 85-1) : chaque part par taux au compte de
/// la ligne de TVA de la vente de son taux (vente non codée), ou au compte
/// unique d'une vente codée. `Err(())` : la vente ne se retrouve pas
/// (`SALE_VAT_NOT_FOUND` chez l'appelant). Aucune part : `Ok(vide)`, sans lecture.
fn apparier_par_taux(
    shares: &[vat::VatRateShare],
    vat_lines: Option<&[invoice_settlements::SaleVatLine]>,
    receivable_account_id: i64,
) -> Result<Vec<PartDeSolde>, ()> {
    if shares.is_empty() {
        return Ok(Vec::new());
    }
    let vat_lines = vat_lines.ok_or(())?;
    // Une ligne de TVA sur la créance n'est pas une ligne de TVA de la vente.
    if vat_lines
        .iter()
        .any(|l| l.account_id == receivable_account_id)
    {
        return Err(());
    }
    let mut paired = Vec::with_capacity(shares.len());
    for share in shares {
        let account_id = if vat_lines.iter().all(|l| l.rate_percent.is_none()) {
            // Vente codée en repli : un seul compte, toutes les parts y vont
            // (limite de 85-1, levée par la version codée).
            let first = vat_lines.first().ok_or(())?.account_id;
            if vat_lines.iter().any(|l| l.account_id != first) {
                return Err(());
            }
            first
        } else {
            vat_lines
                .iter()
                .find(|l| l.rate_percent == Some(share.rate_percent))
                .ok_or(())?
                .account_id
        };
        paired.push(PartDeSolde {
            share: share.clone(),
            account_id,
            vat: None,
        });
    }
    Ok(paired)
}

/// L'appariement de la **version codée** (Story 85-5, AC-5, AC-6) : chaque part
/// à la ligne de TVA de la vente de **son code** (forme codée de
/// `sale_vat_lines`), dont elle reprend le compte et le rôle (lu, jamais écrit en
/// littéral) ; la TVA du pied par code doit se retrouver au centime sur les
/// lignes de ce code, toutes sur un même compte. Groupe : le rang de `(code,
/// false)` parmi les groupes de l'écriture du solde ([`VentilationDuSolde::groupes`]) ;
/// base déclarée : la base de la part (strictement positive). `Err(())` sinon.
fn apparier_par_code(
    parts: &[vat::VatRateShare],
    tva_par_code: &std::collections::BTreeMap<i64, Decimal>,
    vat_lines: Option<&[invoice_settlements::SaleVatLine]>,
    receivable_account_id: i64,
    groupes: &[(i64, bool)],
) -> Result<Vec<PartDeSolde>, ()> {
    use kesh_core::accounting::vat_lines::LineVat;
    let vat_lines = vat_lines.ok_or(())?;
    if vat_lines
        .iter()
        .any(|l| l.account_id == receivable_account_id || l.vat_code_id.is_none())
    {
        return Err(());
    }
    let mut sortie = Vec::with_capacity(parts.len());
    for part in parts {
        let code = part.vat_code_id.ok_or(())?;
        let du_code: Vec<&invoice_settlements::SaleVatLine> = vat_lines
            .iter()
            .filter(|l| l.vat_code_id == Some(code))
            .collect();
        let premiere = du_code.first().ok_or(())?;
        let total: Decimal = du_code.iter().map(|l| l.amount).sum();
        if Some(&total) != tva_par_code.get(&code)
            || du_code.iter().any(|l| l.account_id != premiere.account_id)
            || part.base_ht <= Decimal::ZERO
        {
            return Err(());
        }
        let role = premiere.vat_role.ok_or(())?;
        let groupe = groupes.iter().position(|g| *g == (code, false)).ok_or(())? + 1;
        sortie.push(PartDeSolde {
            share: part.clone(),
            account_id: premiere.account_id,
            vat: Some(LineVat {
                code_id: code,
                role,
                group: i16::try_from(groupe).map_err(|_| ())?,
                base_amount: Some(part.base_ht),
                activity_id: None,
            }),
        });
    }
    Ok(sortie)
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
    /// Ce que l'annulation dit des transitions de TVA (Story 87-6a1, revue P1, M-3 ;
    /// calculé ici depuis la Story 87-6c, pour que la fiche et le dé-rapprochement le
    /// reçoivent) : une régularisation contre-passée avec elle, la TVA remise au
    /// différé, une transition à confirmer de nouveau ; vide sinon.
    pub transition_notices: Vec<super::vat_mode_transitions::AvisAnnulation>,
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

    // La régularisation de ce règlement, si une transition de TVA lui en a écrit une,
    // part avec lui (même date, même transaction) ; avant la revérification du compte.
    let regularisations = super::vat_mode_transitions::contre_passer_les_regularisations_in_tx(
        tx, company_id, entry_id, acteur,
    )
    .await?;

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

    // Story 87-6c (AC-1) — lecture seule, jamais un refus.
    let transition_notices = super::vat_mode_transitions::avis_de_l_annulation_in(
        tx,
        company_id,
        super::vat_mode_transitions::COTES_CLIENT,
        entry_id,
        &[super::vat_transfert::PieceRef::Invoice(invoice_id)],
        reversal.entry.id,
        regularisations,
    )
    .await;

    Ok(SettlementCancellation {
        reversal_journal_entry_id: reversal.entry.id,
        amount_due_after: due_after,
        transition_notices,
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
    /// Story 87-6a1 (revue P1, M-3) — la TVA que l'annulation remet au différé
    /// après une transition reçu → convenu passée, et l'année de cette
    /// transition ; vide sinon. L'annulation n'est jamais refusée pour elle.
    pub transition_notices: Vec<super::vat_mode_transitions::AvisAnnulation>,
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
            transition_notices: done.transition_notices,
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

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    /// Story 87-6a1 (AC-3) — le taux lu l'emporte ; à défaut, celui de la part
    /// (jamais `0` pour une part à base non nulle).
    #[test]
    fn taux_de_la_part_lu_ou_deduit() {
        assert_eq!(
            taux_de_la_part(Some(dec!(8.1)), dec!(500), dec!(40.50)),
            dec!(8.1)
        );
        assert_eq!(taux_de_la_part(None, dec!(500), dec!(40.50)), dec!(8.10));
        assert_eq!(taux_de_la_part(None, dec!(74.93), dec!(6.07)), dec!(8.10));
        assert_eq!(taux_de_la_part(None, Decimal::ZERO, dec!(1)), Decimal::ZERO);
    }

    fn ventilation(
        parts: &[(i64, Decimal)],
        sans_tva: &[(i64, Decimal)],
        charge: bool,
    ) -> VentilationDuSolde {
        VentilationDuSolde {
            lignes_vente: Vec::new(),
            document_code: true,
            tva_par_code: std::collections::BTreeMap::new(),
            parts_codees: parts
                .iter()
                .map(|(c, v)| vat::VatRateShare {
                    rate_percent: dec!(8.10),
                    base_ht: dec!(10),
                    vat_amount: *v,
                    vat_code_id: Some(*c),
                })
                .collect(),
            sans_tva: sans_tva.to_vec(),
            nature_est_une_charge: charge,
            forme_vente: diminutions_tva::FormeVente::TvaSeparee,
            bases_tdfn: Vec::new(),
            ventilation_tdfn: false,
            statut: kesh_core::accounting::vat_settings::StatutTva::NonAssujetti {
                motif: kesh_core::accounting::vat_settings::MotifNonAssujetti::HorsInscription,
            },
        }
    }

    fn base_vente(code: i64, credit: Decimal) -> invoice_settlements::SaleEntryLine {
        invoice_settlements::SaleEntryLine {
            account_id: 3000,
            debit: Decimal::ZERO,
            credit,
            vat: Some(kesh_core::accounting::vat_lines::LineVat {
                code_id: code,
                role: kesh_core::accounting::vat_lines::VatLineRole::Base,
                group: 1,
                base_amount: None,
                activity_id: None,
            }),
        }
    }

    /// Story 86-4a (test 5, C-4a-4, mutation 21) — 10.00 sur trois codes de même
    /// montant TVA comprise : 3.34, 3.33, 3.33 (plus fort reste de 85-3, départage
    /// par code croissant) ; Σ = montant ; groupes par code croissant.
    #[test]
    fn repartition_du_solde_au_prorata() {
        let vente = [
            base_vente(9, dec!(54.05)),
            base_vente(5, dec!(54.05)),
            base_vente(7, dec!(54.05)),
        ];
        let b = bases_tdfn_du_solde(&vente, dec!(10)).unwrap();
        let vue: Vec<(i64, Decimal, i16)> = b
            .iter()
            .map(|x| (x.vat.code_id, x.montant, x.vat.group))
            .collect();
        assert_eq!(
            vue,
            vec![(5, dec!(3.34), 1), (7, dec!(3.33), 2), (9, dec!(3.33), 3)]
        );
        let somme: Decimal = b.iter().map(|x| x.montant).sum();
        assert_eq!(somme, dec!(10));
    }

    /// Revue de code P2 (L-2) — un code à la fois taxé et sans TVA (deux taux du
    /// même code, inatteignable par une facture d'aujourd'hui : le taux vient du
    /// code à la date) : sa ligne de TVA et sa ligne de base ont **deux** groupes,
    /// la TVA d'abord ; sinon la base déclarée de la ligne de TVA ne compterait pas
    /// au formulaire (groupe à ligne de base, C-1-20 de l'Epic 83).
    #[test]
    fn un_code_taxe_et_sans_tva_a_deux_groupes() {
        let v = ventilation(
            &[(7, dec!(1.00)), (9, dec!(0.50))],
            &[(7, dec!(5)), (8, dec!(3))],
            false,
        );
        let groupes = v.groupes();
        assert_eq!(groupes, vec![(7, false), (7, true), (8, true), (9, false)]);
        let bases = v.bases_codees(&groupes).unwrap();
        let rangs: Vec<(i64, i16)> = bases.iter().map(|b| (b.vat.code_id, b.vat.group)).collect();
        assert_eq!(rangs, vec![(7, 2), (8, 3)]);
        // Nature de charge : aucune base écrite, groupes des seules parts taxées.
        let v = ventilation(&[(7, dec!(1.00))], &[(7, dec!(5))], true);
        assert_eq!(v.groupes(), vec![(7, false)]);
        assert!(v.bases_codees(&[(7, false)]).unwrap().is_empty());
    }
}
