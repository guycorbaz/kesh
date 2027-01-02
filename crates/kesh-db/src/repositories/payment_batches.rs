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
//!
//! ## Story 89-1 (#1873, #1913) — une facture ne part jamais deux fois
//!
//! - [`download_pain001`] : au premier téléchargement, le fichier est généré,
//!   **gardé** (`payment_batches.pain001_xml`) et daté
//!   (`pain001_first_downloaded_at`) ; ensuite, les mêmes octets sont rendus.
//!   Chaque téléchargement s'inscrit au journal (`payment_batch.pain001_downloaded`).
//!   Refusé pour un lot annulé, puis pour un lot dont une ligne est libérée.
//! - Une ligne **retient** sa facture ([`HOLDING_BATCH_LINE_SQL`]) tant qu'elle
//!   n'est pas libérée et que son lot est `generated`, `confirmed`, ou
//!   `cancelled` avec un fichier téléchargé ou un état inconnu. Une facture retenue
//!   n'entre dans aucun autre lot.
//! - [`release_items`] : la libération d'une ligne (`One`) ou l'annulation
//!   d'un lot téléchargé par un administrateur (`AllForCancel`, deux motifs).
//! - [`cancel_batch`] refuse un lot téléchargé ou inconnu.
//!
//! **Gestes et rôles** (routes) : tout rôle et toute clé téléchargent ; le
//! Comptable crée, confirme et annule un lot jamais téléchargé ;
//! l'Administrateur **en session** (aucune clé d'API) libère une ligne et
//! annule un lot téléchargé. Ordre des verrous de tout geste : le lot, puis
//! ses factures (comme [`confirm_batch`]).

use rust_decimal::Decimal;
use sqlx::MySqlPool;

use crate::entities::{
    Acteur, NewAuditLogEntry, NewPaymentBatch, PaymentBatch, PaymentBatchItem, SettlementChoice,
};
use crate::errors::{
    ClaimSide, CreditorNameTooLong, DbError, SettlementBatchContext, map_db_error,
};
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

/// Le code d'une facture dont le fournisseur porte un nom trop long pour la banque
/// (#2297). Un seul de ces refus, et [`create_batch`] ne crée **aucun** lot.
const CREDITOR_NAME_TOO_LONG: &str = "SUPPLIER_INVOICE_CREDITOR_NAME_TOO_LONG";

/// Résultat de `create_batch` : le lot créé (si au moins une facture acceptée, et
/// aucune refusée pour le nom de son fournisseur, #2297) + la liste des factures
/// refusées per-facture. Dans ce second cas, les factures valides ne sont nulle part.
#[derive(Debug, Clone)]
pub struct CreateBatchOutcome {
    pub batch: Option<PaymentBatchWithItems>,
    pub failed: Vec<PaymentBatchFailedItem>,
}

/// Les colonnes de l'entité [`PaymentBatch`].
///
/// ⛔ **Sans `pain001_xml`** (Story 89-1, M-1, B3-P1 MEDIUM-3) : le fichier
/// gardé ne se lit que par [`download_pain001`], par une requête dédiée. Le
/// test `batch_cols_never_carry_the_kept_file` le garde (mutation M25 : une
/// colonne de trop, `FromRow` l'ignorerait, aucun test de comportement ne le
/// verrait).
const BATCH_COLS: &str = "id, company_id, bank_account_id, status, requested_execution_date, \
    total_amount, msg_id, payment_info_id, confirmed_at, pain001_first_downloaded_at, \
    pain001_download_tracked, cancel_declaration, version, created_at, updated_at";
const ITEM_COLS: &str = "id, payment_batch_id, supplier_invoice_id, position, end_to_end_id, \
    amount, released_at, created_at";

/// « Une ligne non libérée d'un lot `generated` » — Story 89-1 (M-3, B3-P1
/// MEDIUM-5). Le fragment `FROM … WHERE …`, auquel chaque site ajoute sa
/// corrélation (`AND pbi.supplier_invoice_id = ?` ou `= si.id`, au besoin
/// `AND pb.company_id = si.company_id`), dans `EXISTS (SELECT 1 {…} …)` ou
/// `SELECT pb.id {…} …`.
///
/// C'est la garde « en cours » : règlement direct, repassage en brouillon,
/// annulation de la facture, rapprochement bancaire et masque de la
/// réconciliation refusent une facture qu'une telle ligne porte. Une ligne
/// libérée ne la porte plus.
///
/// ⛔ **Écrit une seule fois.** La garde de source
/// `crates/kesh-db/tests/payment_batch_predicates_inventory.rs` fait rougir
/// tout autre littéral `pb.status = 'generated'` dans `crates/*/src`.
pub const OPEN_BATCH_LINE_SQL: &str = "FROM payment_batch_items pbi \
     JOIN payment_batches pb ON pb.id = pbi.payment_batch_id \
     WHERE pb.status = 'generated' AND pbi.released_at IS NULL";

/// « Une ligne qui **retient** sa facture » — Story 89-1 (M-3) : non libérée,
/// et son lot est `generated`, `confirmed`, ou `cancelled` alors que son
/// fichier a été téléchargé ou que son état est inconnu (lot annulé par le motif
/// `debit_on_statement`, lot annulé avant la migration). Même forme que
/// [`OPEN_BATCH_LINE_SQL`].
///
/// Une facture retenue n'entre dans aucun autre lot
/// ([`validate_invoice_for_batch`]) tant qu'un administrateur ne l'a pas
/// libérée ([`release_items`]) ; [`held_by_confirmed_batch_for_invoice`] la
/// restreint aux lots confirmés.
pub const HOLDING_BATCH_LINE_SQL: &str = "FROM payment_batch_items pbi \
     JOIN payment_batches pb ON pb.id = pbi.payment_batch_id \
     WHERE pbi.released_at IS NULL \
       AND (pb.status IN ('generated', 'confirmed') \
            OR (pb.status = 'cancelled' \
                AND (pb.pain001_first_downloaded_at IS NOT NULL \
                     OR pb.pain001_download_tracked = FALSE)))";

/// L'état du fichier d'un lot (Story 89-1, M-8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pain001FileState {
    /// Le fichier a été téléchargé au moins une fois.
    Downloaded,
    /// Lot tracé, jamais téléchargé : l'annulation ordinaire reste permise.
    NotDownloaded,
    /// Lot d'avant la migration ou restauré : traité comme téléchargé.
    Unknown,
}

impl Pain001FileState {
    /// La valeur de l'API (`pain001FileState`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Downloaded => "downloaded",
            Self::NotDownloaded => "not_downloaded",
            Self::Unknown => "unknown",
        }
    }
}

/// L'état du fichier d'un lot, **en cascade** (Story 89-1, M-8, LOW-3) :
/// date du premier téléchargement posée → `Downloaded` ; sinon lot tracé →
/// `NotDownloaded` ; sinon `Unknown`. Un lot inconnu puis téléchargé est
/// donc `Downloaded`. Seule dérivation de l'état : les réponses,
/// [`cancel_batch`] et [`release_items`] l'emploient.
pub fn file_state(batch: &PaymentBatch) -> Pain001FileState {
    if batch.pain001_first_downloaded_at.is_some() {
        Pain001FileState::Downloaded
    } else if batch.pain001_download_tracked {
        Pain001FileState::NotDownloaded
    } else {
        Pain001FileState::Unknown
    }
}

/// Après la restauration d'un `.keshbackup` — Story 89-1 (#1873, D4, M-6 ;
/// revue de code P3, MEDIUM-1) : tout lot `generated` **ou `confirmed`** que
/// la sauvegarde dit **jamais téléchargé** devient « inconnu »
/// (`pain001_download_tracked = FALSE`), traité comme téléchargé : il l'a
/// peut-être été depuis la sauvegarde. Un lot confirmé inconnu porte la mise
/// en garde « inconnu » et la case de vérification dans l'e-banking.
/// `updated_at = updated_at` garde l'horodatage (le test de restauration du
/// manuel d'administration n'admet de différence que dans `audit_log.csv`).
/// Règle de l'import, dans sa transaction ; non un backfill de migration
/// (registre P7 non concerné).
pub async fn mark_restored_generated_or_confirmed_batches_unknown(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
) -> Result<u64, DbError> {
    Ok(sqlx::query(
        "UPDATE payment_batches SET pain001_download_tracked = FALSE, updated_at = updated_at \
         WHERE status IN ('generated', 'confirmed') AND pain001_first_downloaded_at IS NULL",
    )
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected())
}

/// Le motif d'une annulation par un administrateur (Story 89-1, M-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelDeclaration {
    /// « J'ai vérifié dans mon e-banking que les paiements de ce lot ont été
    /// rejetés ou supprimés » : toutes les lignes sont libérées.
    PaymentsRejected,
    /// « Le débit de ce lot figure sur mon relevé » : aucune ligne libérée,
    /// les factures restent retenues **définitivement** et se règlent par la
    /// réconciliation.
    DebitOnStatement,
}

impl CancelDeclaration {
    /// La valeur stockée (`payment_batches.cancel_declaration`) et de l'API.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PaymentsRejected => "payments_rejected",
            Self::DebitOnStatement => "debit_on_statement",
        }
    }
}

/// Ce que libère [`release_items`] (Story 89-1, M-4, M-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseWhich {
    /// La ligne d'une facture (identifiant de la facture fournisseur).
    One(i64),
    /// L'annulation d'un lot `generated` téléchargé ou inconnu, par un
    /// administrateur, avec son motif.
    AllForCancel(CancelDeclaration),
}

/// Coordonnées d'une facture acceptée, retenues pour l'INSERT des items.
struct Accepted {
    supplier_invoice_id: i64,
    amount: Decimal,
}

async fn fetch_items(pool: &MySqlPool, batch_id: i64) -> Result<Vec<PaymentBatchItem>, DbError> {
    sqlx::query_as::<_, PaymentBatchItem>(sqlx::AssertSqlSafe(format!(
        "SELECT {ITEM_COLS} FROM payment_batch_items WHERE payment_batch_id = ? ORDER BY position"
    )))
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
/// **#2297 (décisions de Guy du 2026-12-27)** : un fournisseur au nom trop long pour la
/// banque n'écarte pas sa facture du lot, il **empêche le lot**. Toutes les factures sont
/// examinées, pour nommer tous les fournisseurs d'un coup, puis rien n'est écrit.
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
    acteur: Acteur,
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
            let mut q = sqlx::query(sqlx::AssertSqlSafe(sql.as_str()));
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
        //     que la confirmation refuserait (`pay_in_tx`). Relu
        //     sous verrou après l'`INSERT` (#1476).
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
        let Some(iban) = iban else {
            return Err(DbError::PaymentBatchAccountHasNoIban { bank_account_id });
        };
        // Story 101-1 (#1843) : le compte débité doit avoir un IBAN suisse ou
        // liechtensteinois ordinaire, dont le fichier tire l'IID de sa banque. La règle
        // est celle du générateur (`debtor_agent_iid`), jamais recopiée. Refus à la
        // création seulement : le téléchargement d'un lot déjà créé ne refuse pas.
        match kesh_payment::pain001::debtor_agent_iid(&iban) {
            Ok(_) => {}
            Err(kesh_payment::pain001::PaymentError::DebtorIbanNotSwiss) => {
                return Err(DbError::PaymentBatchAccountNotSwiss { bank_account_id });
            }
            Err(kesh_payment::pain001::PaymentError::DebtorIbanIsQrIban) => {
                return Err(DbError::PaymentBatchAccountIsQrIban { bank_account_id });
            }
            Err(e @ (kesh_payment::pain001::PaymentError::EmptyBatch
            | kesh_payment::pain001::PaymentError::TooLong { .. }
            | kesh_payment::pain001::PaymentError::Xml(_))) => {
                tracing::error!(error = %e, bank_account_id, "debtor_agent_iid : variante inattendue");
                return Err(DbError::Invariant(format!(
                    "debtor_agent_iid a rendu une erreur inattendue : {e}"
                )));
            }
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

        if accepted.is_empty() || failed.iter().any(|f| f.error_code == CREDITOR_NAME_TOO_LONG) {
            // Rien à payer, ou un nom à raccourcir d'abord (#2297) → pas de lot.
            // Rollback (les verrous tombent).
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
        // Story 89-1 (M-6) : seul un lot créé ici est **tracé**
        // (`pain001_download_tracked = TRUE`) ; un lot d'avant la migration ou
        // restauré reste « inconnu », traité comme téléchargé.
        let batch_id: i64 = sqlx::query(
            "INSERT INTO payment_batches \
             (company_id, bank_account_id, status, requested_execution_date, total_amount, \
              msg_id, payment_info_id, pain001_download_tracked) \
             VALUES (?, ?, 'generated', ?, ?, '', '', TRUE)",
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
        // #1476 — même verrou, sans attente : un compte devenu compte de
        // prestataire depuis l'étape (0) ne reçoit pas le lot. Dans l'autre
        // sens, le `PUT` qui le convertit attend le lot, puis le compte.
        super::bank_accounts::recheck_not_provider_locked_in_tx(
            &mut tx,
            company_id,
            bank_account_id,
        )
        .await?;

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
        let batch = sqlx::query_as::<_, PaymentBatch>(sqlx::AssertSqlSafe(format!(
            "SELECT {BATCH_COLS} FROM payment_batches WHERE id = ? AND company_id = ?"
        )))
        .bind(batch_id)
        .bind(company_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let items = sqlx::query_as::<_, PaymentBatchItem>(sqlx::AssertSqlSafe(format!(
            "SELECT {ITEM_COLS} FROM payment_batch_items WHERE payment_batch_id = ? ORDER BY position"
        )))
        .bind(batch_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(map_db_error)?;

        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::par(
                acteur,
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
    //  purchase_journal_entry_id, contact_id)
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
        i64,
    );
    let row: Option<InvoiceCoordsRow> = sqlx::query_as(
        "SELECT status, creditor_iban, creditor_qr_iban, payment_reference, total_amount, \
                purchase_journal_entry_id, contact_id \
             FROM supplier_invoices WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .bind(sid)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;

    let Some((status, iban, qr_iban, _reference, total_amount, purchase_entry_id, contact_id)) =
        row
    else {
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

    // Déjà dans un lot `generated` (ligne non libérée) ?
    let in_batch: Option<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT pbi.id {OPEN_BATCH_LINE_SQL} AND pbi.supplier_invoice_id = ? LIMIT 1"
    )))
    .bind(sid)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if in_batch.is_some() {
        return Ok(fail(sid, "ALREADY_IN_GENERATED_BATCH"));
    }

    // Story 89-1 (#1873, #1913, M-3) — retenue par un autre lot (confirmé, ou
    // annulé alors que son fichier avait été téléchargé ou que son état est
    // inconnu) ? Le lot `generated` vient d'être écarté : la ligne trouvée est
    // d'un lot `confirmed` ou `cancelled`. Le plus récent est nommé ; la
    // libération se répète lot par lot. `releasable` : faux pour un lot annulé
    // par le motif `debit_on_statement`, dont les factures restent retenues.
    let held: Option<(i64, Option<String>)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT pb.id, pb.cancel_declaration {HOLDING_BATCH_LINE_SQL} \
         AND pbi.supplier_invoice_id = ? AND pb.company_id = ? ORDER BY pb.id DESC LIMIT 1"
    )))
    .bind(sid)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if let Some((payment_batch_id, declaration)) = held {
        let releasable =
            declaration.as_deref() != Some(CancelDeclaration::DebitOnStatement.as_str());
        return Ok(Err(PaymentBatchFailedItem {
            supplier_invoice_id: sid,
            error_code: "SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH".to_string(),
            details: Some(serde_json::json!({
                "paymentBatchId": payment_batch_id,
                "releasable": releasable,
            })),
        }));
    }

    // Story 96-1 (#1844) — un total sous le centime est refusé : le fichier pain.001
    // débiterait `instructed_amount(total)` (arrondi au centime), alors que le
    // règlement écrirait le TTC exact au compte de la banque ; l'écart ne se
    // rapprocherait d'aucun débit. Le prédicat emploie **la fonction du fichier**, jamais
    // une règle d'arrondi recopiée (`la_garde_du_centime_emploie_la_fonction_du_fichier`) ;
    // la comparaison est décimale, l'échelle n'y compte pas. Après les retenues par un
    // autre lot (la facture dit d'abord cela), avant la validation des IBAN. Le lot déjà
    // créé n'est pas touché : sa confirmation règle le TTC exact (angle mort assumé).
    if total_amount != kesh_payment::pain001::instructed_amount(total_amount) {
        return Ok(Err(PaymentBatchFailedItem {
            supplier_invoice_id: sid,
            error_code: "SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME".to_string(),
            details: Some(serde_json::json!({ "totalAmount": total_amount.to_string() })),
        }));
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

    // #2297 — en dernier : une facture refusée pour un autre motif garde ce motif, et
    // n'empêche pas le lot des autres. Le nom du moment, comme au téléchargement, qui le
    // juge de nouveau (il a pu changer depuis).
    let contact_name = contact_name_in(tx, company_id, contact_id).await?;
    if let Err(e) = kesh_payment::pain001::check_party_name(&contact_name) {
        return Ok(Err(PaymentBatchFailedItem {
            supplier_invoice_id: sid,
            error_code: CREDITOR_NAME_TOO_LONG.to_string(),
            details: Some(serde_json::json!({
                "contactId": contact_id,
                "contactName": contact_name,
                "length": e.len,
                "maxLength": e.max,
            })),
        }));
    }

    Ok(Ok(Accepted {
        supplier_invoice_id: sid,
        amount: total_amount,
    }))
}

/// Le nom d'un contact de la société, tel que le fichier le lira.
async fn contact_name_in(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    contact_id: i64,
) -> Result<String, DbError> {
    sqlx::query_scalar("SELECT name FROM contacts WHERE id = ? AND company_id = ?")
        .bind(contact_id)
        .bind(company_id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?
        .ok_or(DbError::NotFound)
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
/// sortir la facture du lot — annuler le lot (`cancel_batch`) s'il n'a pas été
/// téléchargé ; sinon, un administrateur libère la facture ([`release_items`],
/// Story 89-1) — et la régler depuis sa fiche.
///
/// Story 89-1 (M-4) — **une ligne libérée n'est jamais réglée** par ce lot :
/// seules les lignes non libérées passent par `pay_in_tx`.
pub async fn confirm_batch(
    pool: &MySqlPool,
    company_id: i64,
    batch_id: i64,
    payment_date: chrono::NaiveDate,
    acteur: Acteur,
) -> Result<PaymentBatchWithItems, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        // (1) Verrou lot + garde statut.
        let batch = sqlx::query_as::<_, PaymentBatch>(sqlx::AssertSqlSafe(format!(
            "SELECT {BATCH_COLS} FROM payment_batches WHERE id = ? AND company_id = ? FOR UPDATE"
        )))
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
        let items = sqlx::query_as::<_, PaymentBatchItem>(sqlx::AssertSqlSafe(format!(
            "SELECT {ITEM_COLS} FROM payment_batch_items WHERE payment_batch_id = ? ORDER BY position"
        )))
        .bind(batch_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(map_db_error)?;

        let a_regler: Vec<&PaymentBatchItem> =
            items.iter().filter(|i| i.released_at.is_none()).collect();
        for item in &a_regler {
            let paid = supplier_invoices::pay_in_tx(
                &mut tx,
                company_id,
                item.supplier_invoice_id,
                SettlementChoice::BankTransfer {
                    bank_account_id: batch.bank_account_id,
                },
                payment_date,
                acteur,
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

        let updated = sqlx::query_as::<_, PaymentBatch>(sqlx::AssertSqlSafe(format!(
            "SELECT {BATCH_COLS} FROM payment_batches WHERE id = ? AND company_id = ?"
        )))
        .bind(batch_id)
        .bind(company_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::par(
                acteur,
                "payment_batch.confirmed".to_string(),
                "payment_batch".to_string(),
                batch_id,
                Some(serde_json::json!({ "nbOfTxs": a_regler.len() })),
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

/// Le lot, verrouillé (`FOR UPDATE`), scopé société ; `NotFound` sinon.
async fn lock_batch(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    batch_id: i64,
) -> Result<PaymentBatch, DbError> {
    sqlx::query_as::<_, PaymentBatch>(sqlx::AssertSqlSafe(format!(
        "SELECT {BATCH_COLS} FROM payment_batches WHERE id = ? AND company_id = ? FOR UPDATE"
    )))
    .bind(batch_id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?
    .ok_or(DbError::NotFound)
}

/// Le lot et ses lignes, relus dans la transaction.
async fn reread_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    batch_id: i64,
) -> Result<PaymentBatchWithItems, DbError> {
    let batch = sqlx::query_as::<_, PaymentBatch>(sqlx::AssertSqlSafe(format!(
        "SELECT {BATCH_COLS} FROM payment_batches WHERE id = ? AND company_id = ?"
    )))
    .bind(batch_id)
    .bind(company_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let items = sqlx::query_as::<_, PaymentBatchItem>(sqlx::AssertSqlSafe(format!(
        "SELECT {ITEM_COLS} FROM payment_batch_items WHERE payment_batch_id = ? ORDER BY position"
    )))
    .bind(batch_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(PaymentBatchWithItems { batch, items })
}

/// ⛔ **La seule annulation d'un lot `generated`** (Story 89-1, M-3, B3-P2
/// LOW-1) : [`cancel_batch`] (motif `None`) et [`release_items`] (annulation
/// par un administrateur, ou dernière ligne libérée) l'appellent ; aucun
/// autre geste n'écrit `status = 'cancelled'`. Le lot doit avoir été
/// verrouillé par l'appelant ; `batch.version` est celle qu'il a lue.
async fn cancel_generated_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    batch: &PaymentBatch,
    declaration: Option<CancelDeclaration>,
) -> Result<(), DbError> {
    let rows = sqlx::query(
        "UPDATE payment_batches SET status = 'cancelled', cancel_declaration = ?, \
         version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ? AND status = 'generated'",
    )
    .bind(declaration.map(CancelDeclaration::as_str))
    .bind(batch.id)
    .bind(batch.company_id)
    .bind(batch.version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if rows == 0 {
        return Err(DbError::OptimisticLockConflict);
    }
    Ok(())
}

/// Annule un lot `generated` **jamais téléchargé** (items conservés pour
/// l'historique ; ses factures ne sont plus retenues, elles redeviennent
/// libres).
///
/// ⛔ Story 89-1 (#1873, M-5) — **un lot téléchargé ou inconnu ne s'annule plus
/// par ce geste**, quel que soit le rôle : `PaymentBatchFileDownloaded`, rien
/// d'écrit. Le fichier a pu être déposé à la banque ; un administrateur libère
/// ses factures ou annule le lot ([`release_items`]).
pub async fn cancel_batch(
    pool: &MySqlPool,
    company_id: i64,
    batch_id: i64,
    acteur: Acteur,
) -> Result<PaymentBatchWithItems, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        let batch = lock_batch(&mut tx, company_id, batch_id).await?;
        if batch.status != "generated" {
            return Err(DbError::IllegalStateTransition(format!(
                "seul un lot généré peut être annulé (statut actuel : '{}')",
                batch.status
            )));
        }
        let etat = file_state(&batch);
        if etat != Pain001FileState::NotDownloaded {
            return Err(DbError::PaymentBatchFileDownloaded {
                payment_batch_id: batch_id,
                downloaded_at: batch.pain001_first_downloaded_at,
                file_state: etat.as_str(),
            });
        }

        cancel_generated_in_tx(&mut tx, &batch, None).await?;
        let lu = reread_in_tx(&mut tx, company_id, batch_id).await?;

        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::par(
                acteur,
                "payment_batch.cancelled".to_string(),
                "payment_batch".to_string(),
                batch_id,
                None,
            ),
        )
        .await?;

        Ok(lu)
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

/// Libère une ligne d'un lot, ou annule un lot téléchargé par un
/// administrateur — Story 89-1 (#1873, #1913, M-4, M-5). **Une seule
/// fonction** pour les deux gestes (DRY) ; les routes la réservent à
/// l'Administrateur en session.
///
/// Sous le verrou du lot, puis de la facture (ordre de [`confirm_batch`]).
///
/// ⚠️ **Interblocage possible, rejoué** (revue de code P2, LOW-2) : `unvalidate`
/// et le paiement d'une facture prennent l'ordre inverse — la facture
/// (`FOR UPDATE`), puis la ligne du lot en `LOCK IN SHARE MODE` par
/// `OPEN_BATCH_LINE_SQL`, qui joint `payment_batches` — pour `unvalidate`,
/// le `SELECT pb.id {OPEN_BATCH_LINE_SQL} … LOCK IN SHARE MODE` de
/// `supplier_invoices::unvalidate_in_tx_with_policy` (`supplier_invoices.rs:1702-1703`) ;
/// pour le paiement, le même `SELECT` de
/// `supplier_invoices::lock_for_bank_settlement_in_tx`. Le verrou partagé attend
/// le verrou exclusif du lot tenu ici, qui attend la facture : un cycle, le même
/// que celui de [`confirm_batch`] (« cycle connu »), et ce, que la libération
/// réussisse ou soit refusée. InnoDB tue l'une des deux transactions ; les routes
/// `release`, `cancel-declared`, `unvalidate`, `pay`, `cancel` et
/// `cancel_settlement` sont enveloppées par `kesh_db::retry::retry_on_deadlock`,
/// qui rejoue la transaction tuée. Aucune donnée ne s'écrit à moitié.
///
/// - [`ReleaseWhich::One`] : refus `PaymentBatchItemNotReleasable`, `reason`
///   dans cet ordre, le premier qui s'applique — `already_released`,
///   `not_holding` (la ligne ne retient pas sa facture, [`HOLDING_BATCH_LINE_SQL`]),
///   `file_not_downloaded` (lot `generated` jamais téléchargé : l'annulation
///   ordinaire suffit), `debit_on_statement` (lot annulé par ce motif : les
///   factures restent retenues définitivement), `invoice_not_open`. Une ligne
///   d'un lot **confirmé** se libère quel que soit l'état de son fichier.
///   Effet : `released_at` posé ; si plus aucune ligne d'un lot `generated`
///   n'est non libérée, le lot est annulé, motif `payments_rejected`. Audit
///   `payment_batch.item_released`.
/// - [`ReleaseWhich::AllForCancel`] : lot `generated` seulement
///   (`IllegalStateTransition` sinon), téléchargé ou inconnu
///   (`PaymentBatchFileNotDownloaded` sinon). `payments_rejected` libère toutes
///   les lignes non libérées (un `released_at` déjà posé reste), puis annule ;
///   `debit_on_statement` annule sans libérer. Ne contrôle pas
///   `invoice_not_open` (LOW-1). Audit `payment_batch.cancelled`.
pub async fn release_items(
    pool: &MySqlPool,
    company_id: i64,
    batch_id: i64,
    which: ReleaseWhich,
    acteur: Acteur,
) -> Result<PaymentBatchWithItems, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        let batch = lock_batch(&mut tx, company_id, batch_id).await?;
        match which {
            ReleaseWhich::One(sid) => {
                release_one_in_tx(&mut tx, &batch, sid, acteur).await?;
            }
            ReleaseWhich::AllForCancel(declaration) => {
                if batch.status != "generated" {
                    return Err(DbError::IllegalStateTransition(format!(
                        "seul un lot généré peut être annulé (statut actuel : '{}')",
                        batch.status
                    )));
                }
                let etat = file_state(&batch);
                if etat == Pain001FileState::NotDownloaded {
                    return Err(DbError::PaymentBatchFileNotDownloaded {
                        payment_batch_id: batch_id,
                    });
                }
                if declaration == CancelDeclaration::PaymentsRejected {
                    sqlx::query(
                        "UPDATE payment_batch_items SET released_at = CURRENT_TIMESTAMP(3) \
                         WHERE payment_batch_id = ? AND released_at IS NULL",
                    )
                    .bind(batch_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(map_db_error)?;
                }
                cancel_generated_in_tx(&mut tx, &batch, Some(declaration)).await?;
                audit_log::insert_in_tx(
                    &mut tx,
                    NewAuditLogEntry::par(
                        acteur,
                        "payment_batch.cancelled",
                        "payment_batch",
                        batch_id,
                        Some(serde_json::json!({
                            "fileState": etat.as_str(),
                            "downloadedAt": batch.pain001_first_downloaded_at,
                            "declaration": declaration.as_str(),
                        })),
                    ),
                )
                .await?;
            }
        }
        reread_in_tx(&mut tx, company_id, batch_id).await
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

/// Le motif qui refuse la libération d'une ligne, ou `None` si elle se libère
/// — Story 89-1 (M-4, revue de code P1 LOW-1). Ordre de M-4, le premier qui
/// s'applique : `already_released`, `not_holding`, `file_not_downloaded` (lot
/// `generated` jamais téléchargé), `debit_on_statement`, `invoice_not_open`.
///
/// ⛔ **Seule règle** : [`release_one_in_tx`] (sous verrou, juge) et
/// [`releasable_invoices`] (ce que l'écran affiche) l'emploient.
fn release_refusal(
    batch: &PaymentBatch,
    released: bool,
    holding: bool,
    invoice_open: bool,
) -> Option<&'static str> {
    if released {
        return Some("already_released");
    }
    if !holding {
        return Some("not_holding");
    }
    if batch.status == "generated" && file_state(batch) == Pain001FileState::NotDownloaded {
        return Some("file_not_downloaded");
    }
    if batch.cancel_declaration.as_deref() == Some(CancelDeclaration::DebitOnStatement.as_str()) {
        return Some("debit_on_statement");
    }
    if !invoice_open {
        return Some("invoice_not_open");
    }
    None
}

/// Les factures du lot dont la ligne se libérerait maintenant
/// ([`release_refusal`] sans motif) — Story 89-1 (revue de code P1, LOW-1) :
/// l'écran n'offre « Libérer » que sur elles. Lecture sans verrou, scopée
/// société ; la libération reste jugée sous verrou par [`release_items`].
pub async fn releasable_invoices(
    pool: &MySqlPool,
    batch: &PaymentBatch,
) -> Result<std::collections::HashSet<i64>, DbError> {
    let lignes: Vec<(i64, i64, i64, Option<i64>)> = sqlx::query_as(
        "SELECT pbi.id, pbi.supplier_invoice_id, pbi.released_at IS NOT NULL, \
                si.status = 'open' \
         FROM payment_batch_items pbi \
         LEFT JOIN supplier_invoices si \
           ON si.id = pbi.supplier_invoice_id AND si.company_id = ? \
         WHERE pbi.payment_batch_id = ?",
    )
    .bind(batch.company_id)
    .bind(batch.id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)?;
    let retenant: std::collections::HashSet<i64> = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!(
        "SELECT pbi.id {HOLDING_BATCH_LINE_SQL} AND pbi.payment_batch_id = ? AND pb.company_id = ?"
    )))
    .bind(batch.id)
    .bind(batch.company_id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)?
    .into_iter()
    .collect();
    Ok(lignes
        .into_iter()
        .filter(|(ligne, _, liberee, ouverte)| {
            release_refusal(
                batch,
                *liberee != 0,
                retenant.contains(ligne),
                *ouverte == Some(1),
            )
            .is_none()
        })
        .map(|(_, facture, _, _)| facture)
        .collect())
}

/// [`ReleaseWhich::One`] de [`release_items`], sous le verrou du lot.
async fn release_one_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    batch: &PaymentBatch,
    sid: i64,
    acteur: Acteur,
) -> Result<(), DbError> {
    let refus = |reason: &'static str| DbError::PaymentBatchItemNotReleasable {
        payment_batch_id: batch.id,
        supplier_invoice_id: sid,
        reason,
    };
    let item = sqlx::query_as::<_, PaymentBatchItem>(sqlx::AssertSqlSafe(format!(
        "SELECT {ITEM_COLS} FROM payment_batch_items \
         WHERE payment_batch_id = ? AND supplier_invoice_id = ?"
    )))
    .bind(batch.id)
    .bind(sid)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?
    .ok_or(DbError::NotFound)?;
    let holding: Option<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT pbi.id {HOLDING_BATCH_LINE_SQL} AND pbi.id = ?"
    )))
    .bind(item.id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    // La facture se verrouille après le lot (ordre de `confirm_batch`), même
    // quand un motif antérieur refusera : la règle se juge d'un seul tenant.
    let invoice_status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM supplier_invoices WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .bind(sid)
    .bind(batch.company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if let Some(reason) = release_refusal(
        batch,
        item.released_at.is_some(),
        holding.is_some(),
        invoice_status.as_deref() == Some("open"),
    ) {
        return Err(refus(reason));
    }

    sqlx::query(
        "UPDATE payment_batch_items SET released_at = CURRENT_TIMESTAMP(3) \
         WHERE id = ? AND released_at IS NULL",
    )
    .bind(item.id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;

    // La dernière ligne non libérée d'un lot `generated` : le lot n'a plus
    // rien à payer, il est annulé comme par `payments_rejected`.
    let mut cancelled = false;
    if batch.status == "generated" {
        let restantes: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM payment_batch_items \
             WHERE payment_batch_id = ? AND released_at IS NULL",
        )
        .bind(batch.id)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_db_error)?;
        if restantes == 0 {
            cancel_generated_in_tx(tx, batch, Some(CancelDeclaration::PaymentsRejected)).await?;
            cancelled = true;
        }
    }

    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            "payment_batch.item_released",
            "payment_batch",
            batch.id,
            Some(serde_json::json!({
                "supplierInvoiceId": sid,
                "batchStatus": batch.status,
                "batchCancelled": cancelled,
            })),
        ),
    )
    .await?;
    Ok(())
}

/// Télécharge le fichier pain.001 d'un lot — Story 89-1 (#1873, M-1, M-2, M-7).
///
/// Sous le verrou du lot (`FOR UPDATE`), dans une transaction :
/// 1. refus d'un lot annulé (`PaymentBatchCancelled`), puis d'un lot dont au
///    moins une ligne est libérée (`PaymentBatchFilePartlyReleased`) — rien
///    d'écrit ni d'audité ; de même, au premier téléchargement seulement, un nom trop
///    long pour la banque, celui de la société puis ceux des fournisseurs (#2297) ;
/// 2. lecture du fichier gardé, par une requête dédiée (il n'est pas dans
///    `BATCH_COLS`) ; s'il est posé, il est rendu **tel quel** ; sinon le
///    fichier est généré, gardé, et la date du premier téléchargement posée
///    par `COALESCE` (jamais écrasée : un lot forgé avec une date et sans
///    fichier garde sa date) ;
/// 3. audit `payment_batch.pain001_downloaded`, **à chaque appel**, par
///    l'acteur (utilisateur ou clé), `details { first }` — `first` vaut vrai
///    pour l'appel qui fige le fichier ;
/// 4. commit, **puis** le fichier est rendu : aucun fichier ne sort sans sa
///    marque.
pub async fn download_pain001(
    pool: &MySqlPool,
    company_id: i64,
    batch_id: i64,
    acteur: Acteur,
) -> Result<String, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        let batch = lock_batch(&mut tx, company_id, batch_id).await?;
        if batch.status == "cancelled" {
            return Err(DbError::PaymentBatchCancelled {
                payment_batch_id: batch_id,
            });
        }
        let released_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM payment_batch_items \
             WHERE payment_batch_id = ? AND released_at IS NOT NULL",
        )
        .bind(batch_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;
        if released_count > 0 {
            return Err(DbError::PaymentBatchFilePartlyReleased {
                payment_batch_id: batch_id,
                released_count,
            });
        }

        // ⚠️ `utf8mb4_bin` : le pilote rend la colonne comme un BLOB ; elle se lit en
        // octets, puis se décode (le fichier a été écrit en UTF-8 par ce même geste).
        let garde: Option<Vec<u8>> = sqlx::query_scalar(
            "SELECT pain001_xml FROM payment_batches WHERE id = ? AND company_id = ?",
        )
        .bind(batch_id)
        .bind(company_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let garde = garde
            .map(String::from_utf8)
            .transpose()
            .map_err(|e| DbError::Invariant(format!("fichier pain.001 gardé illisible : {e}")))?;
        let (xml, first) = match garde {
            Some(xml) => (xml, false),
            None => {
                let items = sqlx::query_as::<_, PaymentBatchItem>(sqlx::AssertSqlSafe(format!(
                    "SELECT {ITEM_COLS} FROM payment_batch_items \
                     WHERE payment_batch_id = ? ORDER BY position"
                )))
                .bind(batch_id)
                .fetch_all(&mut *tx)
                .await
                .map_err(map_db_error)?;
                let xml = generate_pain001_xml_in(&mut tx, company_id, &batch, &items).await?;
                sqlx::query(
                    "UPDATE payment_batches SET pain001_xml = ?, \
                     pain001_first_downloaded_at = \
                       COALESCE(pain001_first_downloaded_at, CURRENT_TIMESTAMP(3)) \
                     WHERE id = ? AND company_id = ?",
                )
                .bind(&xml)
                .bind(batch_id)
                .bind(company_id)
                .execute(&mut *tx)
                .await
                .map_err(map_db_error)?;
                (xml, true)
            }
        };

        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::par(
                acteur,
                "payment_batch.pain001_downloaded",
                "payment_batch",
                batch_id,
                Some(serde_json::json!({ "first": first })),
            ),
        )
        .await?;
        Ok(xml)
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
    let mut q = sqlx::query_as::<_, (i64, Option<String>, Option<String>)>(sqlx::AssertSqlSafe(
        sql.as_str(),
    ))
    .bind(company_id);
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
    let batch = sqlx::query_as::<_, PaymentBatch>(sqlx::AssertSqlSafe(format!(
        "SELECT {BATCH_COLS} FROM payment_batches WHERE id = ? AND company_id = ?"
    )))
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
    let items = sqlx::query_as::<_, PaymentBatch>(sqlx::AssertSqlSafe(format!(
        "SELECT {BATCH_COLS} FROM payment_batches WHERE company_id = ? \
         ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?"
    )))
    .bind(company_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)?;
    Ok((items, total))
}

/// Assemble et génère le fichier pain.001 d'un lot (scopé company), dans la
/// transaction de [`download_pain001`], seul appelant : le fichier n'est
/// généré qu'une fois, au premier téléchargement, puis gardé (Story 89-1, M-1).
/// Il lit les données **courantes** (créancier, IBAN, référence, nom de la
/// société, IBAN du compte débiteur) : d'où le fichier gardé.
async fn generate_pain001_xml_in(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    batch: &PaymentBatch,
    items: &[PaymentBatchItem],
) -> Result<String, DbError> {
    use kesh_payment::pain001::{
        CreditorAccount, Pain001Batch, Pain001Tx, PaymentReference, check_party_name,
        generate_pain001,
    };

    // Débiteur : compte bancaire source. Story 34-11a1 (#972) — l'IBAN se lit
    // en `Option` : un compte sans IBAN rend le refus nommé, et non un échec de
    // décodage (500). Un tel lot n'est atteignable que forgé en base
    // (`create_batch` le refuse).
    let (debtor_iban,): (Option<String>,) =
        sqlx::query_as("SELECT iban FROM bank_accounts WHERE id = ? AND company_id = ?")
            .bind(batch.bank_account_id)
            .bind(company_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?
            .ok_or(DbError::NotFound)?;
    let debtor_iban = debtor_iban.ok_or(DbError::PaymentBatchAccountHasNoIban {
        bank_account_id: batch.bank_account_id,
    })?;
    // Société : nom (partie initiatrice + débiteur).
    let (company_name,): (String,) = sqlx::query_as("SELECT name FROM companies WHERE id = ?")
        .bind(company_id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?
        .ok_or(DbError::NotFound)?;
    // #2297 — un nom trop long se dit (`409`), la société d'abord ; sans ce contrôle, le
    // générateur le refuse et le téléchargement échoue en `500`.
    if let Err(e) = check_party_name(&company_name) {
        return Err(DbError::PaymentBatchCompanyNameTooLong {
            payment_batch_id: batch.id,
            length: e.len,
            max_length: e.max,
        });
    }

    let mut trop_longs: Vec<CreditorNameTooLong> = Vec::new();
    let mut limite = 0;
    let mut transactions = Vec::with_capacity(items.len());
    for item in items {
        let inv: (i64, String, Option<String>, Option<String>, Option<String>) = sqlx::query_as(
            "SELECT si.contact_id, \
                    COALESCE((SELECT name FROM contacts WHERE id = si.contact_id), ''), \
                    si.creditor_iban, si.creditor_qr_iban, si.payment_reference \
             FROM supplier_invoices si WHERE si.id = ? AND si.company_id = ?",
        )
        .bind(item.supplier_invoice_id)
        .bind(company_id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?
        .ok_or(DbError::NotFound)?;
        let (contact_id, creditor_name, iban, qr_iban, reference) = inv;
        if let Err(e) = check_party_name(&creditor_name) {
            limite = e.max;
            if !trop_longs.iter().any(|c| c.contact_id == contact_id) {
                trop_longs.push(CreditorNameTooLong {
                    contact_id,
                    contact_name: creditor_name.clone(),
                    length: e.len,
                });
            }
        }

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

    if !trop_longs.is_empty() {
        return Err(DbError::PaymentBatchCreditorNameTooLong {
            payment_batch_id: batch.id,
            max_length: limite,
            creditors: trop_longs,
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

/// Le lot **confirmé** le plus récent dont une ligne **non libérée** retient
/// la facture fournisseur, ou `None` — Story 89-1 (#1913, M-10, B3-P2 LOW-3).
///
/// [`HOLDING_BATCH_LINE_SQL`] restreint aux lots `confirmed`. C'est ce qu'en
/// lit l'écran avant d'annuler le règlement d'une facture payée : la facture
/// rouverte reste retenue par ce lot jusqu'à une libération par un
/// administrateur. À la différence de [`last_confirmed_batch_for_invoice`]
/// (fait historique), `None` dès que la ligne est libérée. Plusieurs lots
/// (données d'avant la migration) : le plus récent.
pub async fn held_by_confirmed_batch_for_invoice<'e, E>(
    executor: E,
    company_id: i64,
    supplier_invoice_id: i64,
) -> Result<Option<i64>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT pb.id {HOLDING_BATCH_LINE_SQL} \
         AND pb.status = 'confirmed' AND pbi.supplier_invoice_id = ? AND pb.company_id = ? \
         ORDER BY pb.confirmed_at DESC, pb.id DESC LIMIT 1"
    )))
    .bind(supplier_invoice_id)
    .bind(company_id)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// Tous les lots de paiement d'une société (Story 25-5-a, #386).
pub async fn list_all_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<PaymentBatch>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, PaymentBatch>(sqlx::AssertSqlSafe(format!(
        "SELECT {BATCH_COLS} FROM payment_batches WHERE company_id = ? ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Tous les items de lots de paiement d'une société (Story 25-5-a, #386).
///
/// ⚠️ Scoping par jointure : `payment_batch_items` n'a pas de `company_id`.
pub async fn list_all_items_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<PaymentBatchItem>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, PaymentBatchItem>(
        "SELECT pbi.id, pbi.payment_batch_id, pbi.supplier_invoice_id, pbi.position, \
         pbi.end_to_end_id, pbi.amount, pbi.released_at, pbi.created_at \
         FROM payment_batch_items pbi \
         JOIN payment_batches pb ON pbi.payment_batch_id = pb.id \
         WHERE pb.company_id = ? \
         ORDER BY pbi.payment_batch_id, pbi.position",
    )
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ⛔ Story 89-1 (M-1, B3-P1 MEDIUM-3, mutation M25) — le fichier gardé n'entre jamais
    /// dans les lectures ordinaires : `FromRow` ignorerait une colonne de trop, aucun test
    /// de comportement ne verrait le fichier chargé par chaque liste.
    #[test]
    fn batch_cols_never_carry_the_kept_file() {
        assert!(!BATCH_COLS.contains("pain001_xml"));
        assert!(!ITEM_COLS.contains("pain001_xml"));
    }

    /// La cascade de `file_state` (Story 89-1, M-8, LOW-3).
    #[test]
    fn file_state_is_a_cascade() {
        let t = chrono::NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let lot = |date: Option<chrono::NaiveDateTime>, tracked: bool| PaymentBatch {
            id: 1,
            company_id: 1,
            bank_account_id: 1,
            status: "generated".into(),
            requested_execution_date: chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            total_amount: Decimal::ONE,
            msg_id: String::new(),
            payment_info_id: String::new(),
            confirmed_at: None,
            pain001_first_downloaded_at: date,
            pain001_download_tracked: tracked,
            cancel_declaration: None,
            version: 1,
            created_at: t,
            updated_at: t,
        };
        assert_eq!(
            file_state(&lot(Some(t), true)),
            Pain001FileState::Downloaded
        );
        assert_eq!(
            file_state(&lot(Some(t), false)),
            Pain001FileState::Downloaded
        );
        assert_eq!(
            file_state(&lot(None, true)),
            Pain001FileState::NotDownloaded
        );
        assert_eq!(file_state(&lot(None, false)), Pain001FileState::Unknown);
    }
}
