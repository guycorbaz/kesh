//! Rattacher une transaction bancaire au règlement client déjà saisi depuis la
//! fiche de la facture (Story 29-8, #670).
//!
//! ⛔ **Pourquoi ce geste existe.** Un règlement par virement enregistré depuis
//! la fiche de la facture (`invoice_settlements_write::settle_invoice`) passe
//! son écriture — `D banque / C créance` — sans lire ni écrire
//! `bank_transactions` : la transaction du relevé reste `pending`, et la
//! rejeter ne la rapproche pas (le rejet ne pose que `auto_match_rejected_at`).
//! Elle empêchait donc à jamais la clôture du compte bancaire
//! (`bank_accounts::close_in_tx`) et restait au contrôle K2 de la préparation
//! de clôture (`closing_checks`). Le rattachement la passe `reconciled` en
//! pointant l'écriture **existante** du règlement : **aucune** écriture, aucun
//! règlement, aucun lettrage. L'état produit est celui d'une proposition
//! « facture » acceptée (`accept_one_invoice`), à l'écart près de la 29-6.
//!
//! ⛔ **Les deux chemins qui lient une écriture existante.** Ce module en porte
//! deux : le rattachement à un **règlement client** ([`link_in_tx`], Story
//! 29-8) et, depuis la Story v017-3a (#671), le rattachement à une **écriture
//! déjà passée** du journal ([`link_entry_in_tx`]). Les six autres chemins qui
//! posent `matched_entry_id` (`routes/reconciliation.rs` : acceptation
//! facture, acceptation facture fournisseur, proposition éclatée, règle,
//! manuel, éclatement manuel) lient une écriture **qu'ils viennent de créer**.
//! L'invariant — qu'aucune contrainte `UNIQUE` ne défend — est, depuis la
//! Story 34-11b (#972), « **au plus une transaction par côté** » : une
//! écriture porte une transaction, ou **deux** quand elle est l'écriture d'un
//! virement entre deux comptes bancaires propres — une transaction de chaque
//! côté, de comptes bancaires différents et de montants opposés — ou d'une
//! conversion entre deux de ses comptes en devises différentes, de signes
//! opposés (Story 38-11c1) ([`transfer_other_side`]). `bank_accounts::list_by_company_with_balances`
//! (solde par compte bancaire) le supporte ; `reconciliation_cancel` ne
//! retire alors que le lien du côté annulé, sans contre-passer. Il est tenu
//! par la condition « non rapprochée » de chaque règle — la condition 4 de
//! [`link_entry_in_tx`] admettant l'autre côté d'un virement —, lue sous le
//! verrou de ligne de l'objet lié : le règlement pour [`link_in_tx`] (qui
//! reste « une écriture, une transaction » : une écriture de règlement n'a
//! qu'une ligne de banque), l'écriture pour [`link_entry_in_tx`].
//!
//! # La règle (une seule définition)
//!
//! Un règlement `s` est **rattachable** à une transaction `t` si et seulement si :
//!
//! 1. `t` est un crédit en CHF ([`transaction_can_be_linked`]) — et, pour
//!    l'appelant, `pending` (rejetée ou non) ;
//! 2. `s` est de la même société, `settlement_type = 'bank_transfer'`, sur le
//!    **même** compte bancaire que `t` ;
//! 3. l'écriture de `s` n'est rapprochée d'aucune transaction ;
//! 4. soit `M` le mouvement de l'écriture de `s` sur le compte du grand livre
//!    **actuel** du compte bancaire : `M > 0` et `0 ≤ t.amount − M ≤
//!    tolérance` (la tolérance de la réconciliation, reçue en paramètre).
//!
//! Les conditions 2 à 4 sont **une** requête ([`candidates_sql`]) : la liste
//! des candidats ([`find_link_candidates`]) et le rattachement
//! ([`link_in_tx`], restreint à `s.id`) en lisent **le même texte**. Aucun
//! second test de montant, de compte ou de lien, ni en Rust ni en SQL.
//!
//! # Garantie d'échelle (validation P2, F8)
//!
//! `M` est la **ligne de banque** de l'écriture, au centime **par
//! construction** : un règlement saisi par l'API passe `scale_within(…, 2)`
//! (`kesh-api/src/routes/invoices.rs`, `SettleInvoiceRequest::into_parts`,
//! seul point d'entrée) ; un règlement né d'une acceptation porte `t.amount`
//! (`DECIMAL(18,2)`). ⚠️ Cette garde est **à la route**, pas dans `kesh-db`
//! (`settle_invoice` ne contrôle que la positivité). Les conditions se
//! calculent en décimal exact dans la requête ; la sortie — JSON et audit —
//! est normalisée par `Decimal::rescale(2)` (« 0.0300 » de MariaDB → « 0.03 »).
//! Dans tout état atteignable, condition exacte et sortie coïncident ; un futur
//! appelant de `settle_invoice` sans la garde de route pourrait afficher
//! « 0.00 » pour un écart de 0.004.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::{MySql, Transaction};

use crate::entities::audit_log::NewAuditLogEntry;
use crate::entities::bank_transaction::BankTransaction;
use crate::entities::journal_entry::Journal;
use crate::errors::{DbError, map_db_error};
use crate::repositories::audit_log;
use crate::repositories::bank_accounts::BASE_CURRENCY;
use crate::repositories::bank_imports::is_reconciled;
use crate::repositories::reconciliation::{find_by_id_for_account_for_update, payment_date};

/// Nombre maximal de candidats rendus (le filtre et le tri sont dans la
/// requête, **avant** `LIMIT` : leçon C-29-6-3).
pub const LINK_CANDIDATES_LIMIT: i64 = 50;

/// Condition 1 de la règle : la transaction est un **crédit** en CHF.
///
/// Fonction pure, seule définition de la condition (la liste des candidats et
/// le rattachement l'appellent). Un montant nul — `-0.00` compris — n'est pas
/// un crédit.
pub fn transaction_can_be_linked(t: &BankTransaction) -> bool {
    t.amount > Decimal::ZERO && t.currency == "CHF"
}

/// Un règlement rattachable à une transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkCandidate {
    pub settlement_id: i64,
    pub invoice_id: i64,
    pub invoice_number: Option<String>,
    pub contact_name: String,
    pub settled_on: NaiveDate,
    /// `M` — le mouvement de l'écriture du règlement sur le compte du grand
    /// livre actuel du compte bancaire, à deux décimales.
    pub amount: Decimal,
    /// `t.amount − M`, à deux décimales, entre 0 et la tolérance.
    pub gap: Decimal,
    /// `|settled_on − date de paiement de t|`, en jours. Trie, ne filtre pas.
    pub days_apart: i64,
    pub journal_entry_id: i64,
}

#[derive(sqlx::FromRow)]
struct CandidateRow {
    settlement_id: i64,
    invoice_id: i64,
    invoice_number: Option<String>,
    contact_name: String,
    settled_on: NaiveDate,
    journal_entry_id: i64,
    amount: Decimal,
    gap: Decimal,
    days_apart: i64,
}

impl From<CandidateRow> for LinkCandidate {
    fn from(r: CandidateRow) -> Self {
        let mut amount = r.amount;
        amount.rescale(2);
        let mut gap = r.gap;
        gap.rescale(2);
        Self {
            settlement_id: r.settlement_id,
            invoice_id: r.invoice_id,
            invoice_number: r.invoice_number,
            contact_name: r.contact_name,
            settled_on: r.settled_on,
            amount,
            gap,
            days_apart: r.days_apart,
            journal_entry_id: r.journal_entry_id,
        }
    }
}

/// Les conditions 2 et 3 de la règle, et la jointure qui donne `M` (condition
/// 4 sans son test de montant) : `FROM … WHERE …`, sans `ORDER` ni `LIMIT`.
/// Paramètres, dans l'ordre : compte du grand livre actuel, `company_id`,
/// `t.bank_account_id`. Partagé par [`candidates_sql`] et la lecture par page
/// de la Story 34-4 ([`count_already_booked_for_page`]) : un seul texte.
///
/// #2370 — `contacts` n'y figure pas : le nom du client, que seul le dialogue
/// montre, se lit dans [`candidates_sql`]. La lecture par page se fait aussi au
/// moment d'écrire, dans la transaction du geste, et n'a que faire d'une table
/// de plus (`invoices.contact_id` est obligatoire et sous clé étrangère : la
/// jointure n'écartait aucun règlement).
const LINKABLE_SETTLEMENTS: &str = "FROM invoice_settlements s \
     JOIN (SELECT l.entry_id, SUM(l.debit) - SUM(l.credit) AS movement \
             FROM journal_entry_lines l \
            WHERE l.account_id = ? \
            GROUP BY l.entry_id \
           HAVING SUM(l.debit) - SUM(l.credit) > 0) m ON m.entry_id = s.journal_entry_id \
     JOIN invoices i ON i.id = s.invoice_id \
     WHERE s.company_id = ? \
       AND s.settlement_type = 'bank_transfer' \
       AND s.settlement_bank_account_id = ? \
       AND NOT EXISTS (SELECT 1 FROM bank_transactions bt WHERE bt.matched_entry_id = s.journal_entry_id)";

/// Le texte de la requête des conditions 2 à 4 — `one` : restreinte à `s.id`.
///
/// Paramètres, dans l'ordre : `t.amount` (écart rendu), date de paiement de
/// `t` (proximité), compte du grand livre actuel, `company_id`,
/// `t.bank_account_id`, `t.amount`, `t.amount`, tolérance, et — `one` —
/// l'identifiant du règlement.
///
/// - Le montant `M` se somme dans une **table dérivée par écriture**, en
///   **jointure interne** sur les lignes du compte lié actuel : une écriture
///   sans ligne sur ce compte (règlement passé sur un **ancien** compte lié)
///   ne produit aucune ligne — c'est cette jointure qui écarte le cas `M = 0`.
///   Le `HAVING … > 0` ne décide que d'une écriture qui a des lignes sur ce
///   compte et dont la somme est ≤ 0, ce qu'aucun état courant ne produit.
/// - ⛔ `bank_transactions` n'entre **jamais** dans le `FROM` de la somme (le
///   produit multiplierait les lignes) : la condition 3 est un `NOT EXISTS`.
/// - La proximité lit la date de paiement **liée en paramètre**
///   ([`payment_date`]) : la requête ne réécrit jamais
///   `COALESCE(value_date, booking_date)`.
fn candidates_sql(one: bool) -> String {
    format!(
        "SELECT s.id AS settlement_id, s.invoice_id, i.invoice_number, \
                (SELECT c.name FROM contacts c WHERE c.id = i.contact_id) AS contact_name, \
                s.settled_on, s.journal_entry_id, \
                m.movement AS amount, \
                ? - m.movement AS gap, \
                CAST(ABS(DATEDIFF(s.settled_on, ?)) AS SIGNED) AS days_apart \
         {LINKABLE_SETTLEMENTS} \
           AND ? - m.movement >= 0 \
           AND ? - m.movement <= ?{} \
         ORDER BY gap, days_apart, s.id \
         LIMIT {LINK_CANDIDATES_LIMIT}",
        if one { " AND s.id = ?" } else { "" }
    )
}

/// Exécute [`candidates_sql`] pour `t`.
async fn query_candidates<'e, E>(
    executor: E,
    company_id: i64,
    t: &BankTransaction,
    bank_ledger_account_id: i64,
    amount_tolerance: Decimal,
    settlement_id: Option<i64>,
) -> Result<Vec<LinkCandidate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let sql = candidates_sql(settlement_id.is_some());
    let mut q = sqlx::query_as::<_, CandidateRow>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(t.amount)
        .bind(payment_date(t))
        .bind(bank_ledger_account_id)
        .bind(company_id)
        .bind(t.bank_account_id)
        .bind(t.amount)
        .bind(t.amount)
        .bind(amount_tolerance);
    if let Some(sid) = settlement_id {
        q = q.bind(sid);
    }
    let rows = q.fetch_all(executor).await.map_err(map_db_error)?;
    Ok(rows.into_iter().map(LinkCandidate::from).collect())
}

/// Les règlements rattachables à `t` — conditions 1 à 4 —, triés par écart
/// croissant, puis jours d'écart croissants, puis identifiant ;
/// [`LINK_CANDIDATES_LIMIT`] au plus. Vide si la condition 1 est fausse.
///
/// `bank_ledger_account_id` : le compte du grand livre **actuel** du compte
/// bancaire de `t` ; `amount_tolerance` : la tolérance de la réconciliation
/// (`AMOUNT_TOLERANCE_HUNDREDTHS` de `kesh-api`, liée en `Decimal`).
/// L'appelant a vérifié que `t` est `pending`. Lecture non verrouillante.
pub async fn find_link_candidates<'e, E>(
    executor: E,
    company_id: i64,
    t: &BankTransaction,
    bank_ledger_account_id: i64,
    amount_tolerance: Decimal,
) -> Result<Vec<LinkCandidate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    if !transaction_can_be_linked(t) {
        return Ok(Vec::new());
    }
    query_candidates(
        executor,
        company_id,
        t,
        bank_ledger_account_id,
        amount_tolerance,
        None,
    )
    .await
}

/// Ce qu'on demande à [`link_in_tx`].
#[derive(Debug, Clone, Copy)]
pub struct LinkRequest {
    pub company_id: i64,
    /// Le compte bancaire de la transaction, lu au pré-vol (il ne change
    /// jamais pour une transaction).
    pub bank_account_id: i64,
    pub bank_transaction_id: i64,
    pub settlement_id: i64,
    /// Le compte du grand livre lié au compte bancaire, lu au pré-vol (comme
    /// `post_manual`, C-29-8-31).
    pub bank_ledger_account_id: i64,
    pub amount_tolerance: Decimal,
    pub user_id: i64,
    pub actor_api_key_id: Option<i64>,
}

/// Un refus du rattachement — à un règlement ([`link_in_tx`]) ou à une
/// écriture ([`link_entry_in_tx`], Story v017-3a) —, sans rien écrire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkRefusal {
    /// Transaction, règlement ou écriture introuvable, ou d'une autre société.
    NotFound,
    /// La transaction est déjà rapprochée.
    NotPending,
    /// Non rattachable : conditions 1 à 4 de la règle des règlements, ou 1 à 6
    /// de celle des écritures.
    NotLinkable,
}

/// Ce qu'a produit un rattachement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Linked {
    pub journal_entry_id: i64,
    pub invoice_id: i64,
    pub settlement_id: i64,
}

/// Rattache la transaction au règlement, **dans une transaction fournie**,
/// sous le verrou nommé du compte que tient l'appelant (`with_account_lock_past_commit`).
/// Sans `BEGIN` ni `COMMIT`.
///
/// # Ordre des verrous (lock-order), imposé
///
/// verrou nommé (appelant) → `bank_transactions` (`t`) → `invoice_settlements`
/// (`s`) → `journal_entries` (`je`) : **trois verrous de ligne par clé
/// primaire, rien d'autre** ; puis la première lecture ordinaire,
/// `bank_accounts::ensure_open_in_tx`, qui fait naître la vue — **après** le
/// dernier verrou (règle de placement de `ensure_open_in_tx`). Le
/// rattachement ne prend **jamais** la ligne `invoices`, ni `bank_accounts`,
/// ni `fiscal_years` : il n'écrit rien au journal et ne doit pas faire
/// attendre une clôture d'exercice (C-29-8-21). L'ordre `s → je`, en deux
/// instructions, est celui de `cancel_settlement_in_tx`. ⚠️ Vrai de cette
/// fonction, plus de la route : depuis la Story 74-1 (#1468), `link_once`
/// (`kesh-api`) prend **après** elle, dans la même transaction, le partagé de
/// la ligne `bank_accounts`
/// ([`crate::repositories::bank_accounts::recheck_not_provider_locked_in_tx`],
/// dernière acquisition de verrou), pour refuser un compte converti en compte
/// de prestataire pendant le rattachement.
///
/// ⛔ **Aucune lecture verrouillante sur `matched_entry_id`** : sur un index
/// secondaire non unique, un `FOR UPDATE` qui ne trouve rien pose un verrou
/// d'intervalle ; deux rattachements simultanés sur deux comptes dont les
/// écritures tombent dans le même intervalle s'interbloqueraient à l'`UPDATE`.
///
/// # L'invariant « une écriture, une transaction » (condition 3)
///
/// Tenu par la lecture ordinaire de l'étape 4.4, **sous le verrou de ligne du
/// règlement** :
///
/// - le verrou nommé, rendu **après** le commit de la route
///   (`with_account_lock_past_commit`), sérialise déjà les gestes d'un compte ;
/// - le verrou de ligne de `s` sérialise aussi, sans lui : deux rattachements du
///   même règlement visent deux transactions du **même** compte (condition 2) ;
///   le second attend à l'étape 4.2 (a) que le premier **commite** ; sa vue
///   naît après l'attente, à l'étape 4.3 ; l'étape 4.4 voit donc le
///   `matched_entry_id` commité par le premier : refus, rien d'écrit ;
/// - les autres écrivains ne visent jamais l'écriture d'un règlement
///   existant, sauf un : les six chemins d'acceptation et de rapprochement
///   lient une écriture qu'ils viennent de créer, invisible avant leur commit ;
///   l'annulation (`reconciliation_cancel::cancel_in_tx`) la remet à `NULL`,
///   sous le verrou de `t` puis de `s` — même verrou de `s` ; et le
///   rattachement à une écriture ([`link_entry_in_tx`], Story v017-3a) peut
///   viser l'écriture d'un règlement par virement sur un **autre** compte
///   bancaire partageant le compte du grand livre (fiche v017-3a, AC-2.12) :
///   il ne prend pas `s`, mais prend la ligne de `je` `FOR UPDATE` avant sa
///   première lecture ordinaire, comme ce geste-ci à l'étape 4.2 (b) — c'est
///   ce verrou-là qui les sérialise, sans cycle (aucun des deux ne prend `s`
///   après `je`) ;
/// - ⚠️ `SELECT GET_LOCK` ne fait pas naître la vue (il ne lit aucune table
///   InnoDB), et les lectures du pré-vol se font sur le pool, hors de la
///   transaction. **Raisonné sur le code et la documentation d'InnoDB, non
///   prouvé par un test** (C-29-8-25) : renvoyé à la revue de code ;
/// - corollaire : **toute** lecture ordinaire déplacée avant l'étape 4.2 (a)
///   rouvre le double rattachement (mutation M14).
///
/// # Étapes
///
/// 4.1 `t` `FOR UPDATE` → absente : [`LinkRefusal::NotFound`] ; rapprochée :
/// [`LinkRefusal::NotPending`] ; condition 1 fausse :
/// [`LinkRefusal::NotLinkable`]. 4.2 (a) `s` `FOR UPDATE` → absente ou d'une
/// autre société : `NotFound` ; (b) `je` `FOR UPDATE`. 4.3
/// `ensure_open_in_tx` → `DbError::BankAccountClosed`. 4.4 la requête de la
/// règle restreinte à `s.id` → absente : `NotLinkable`. 5 `UPDATE` gardé
/// (`DbError::OptimisticLockConflict` si aucune ligne). 6 trace
/// `reconciliation.linked`.
pub async fn link_in_tx(
    tx: &mut Transaction<'_, MySql>,
    req: LinkRequest,
) -> Result<Result<Linked, LinkRefusal>, DbError> {
    // 4.1 — la transaction, verrouillée.
    let Some(t) = find_by_id_for_account_for_update(
        &mut **tx,
        req.company_id,
        req.bank_account_id,
        req.bank_transaction_id,
    )
    .await?
    else {
        return Ok(Err(LinkRefusal::NotFound));
    };
    if is_reconciled(t.status.as_str(), t.matched_entry_id) {
        return Ok(Err(LinkRefusal::NotPending));
    }
    if !transaction_can_be_linked(&t) {
        return Ok(Err(LinkRefusal::NotLinkable));
    }

    // 4.2 (a) — le règlement, verrouillé, puis (b) son écriture.
    let entry: Option<i64> = sqlx::query_scalar(
        "SELECT journal_entry_id FROM invoice_settlements WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .bind(req.settlement_id)
    .bind(req.company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let Some(journal_entry_id) = entry else {
        return Ok(Err(LinkRefusal::NotFound));
    };
    let je: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM journal_entries WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .bind(journal_entry_id)
    .bind(req.company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if je.is_none() {
        // Inatteignable : la clé étrangère du règlement tient son écriture.
        return Err(DbError::Invariant(format!(
            "règlement {} sans écriture {journal_entry_id}",
            req.settlement_id
        )));
    }

    // 4.3 — garde non verrouillante, première lecture ordinaire : APRÈS le
    // dernier verrou (règle de placement de `ensure_open_in_tx`).
    super::bank_accounts::ensure_open_in_tx(tx, req.company_id, t.bank_account_id).await?;

    // 4.4 — la règle, restreinte à ce règlement.
    let candidate = query_candidates(
        &mut **tx,
        req.company_id,
        &t,
        req.bank_ledger_account_id,
        req.amount_tolerance,
        Some(req.settlement_id),
    )
    .await?
    .into_iter()
    .next();
    let Some(candidate) = candidate else {
        return Ok(Err(LinkRefusal::NotLinkable));
    };

    // 5 — le lien. Les gardes `status` et `matched_entry_id IS NULL` sont des
    // défenses en profondeur : l'étape 4.1 a lu et refusé ces états sous le
    // verrou de la même ligne, tenu jusqu'au commit.
    let result = sqlx::query(
        "UPDATE bank_transactions \
         SET status = 'reconciled', matched_entry_id = ?, auto_match_rejected_at = NULL, \
             updated_at = NOW(3), version = version + 1 \
         WHERE id = ? AND company_id = ? AND status = 'pending' AND matched_entry_id IS NULL",
    )
    .bind(candidate.journal_entry_id)
    .bind(req.bank_transaction_id)
    .bind(req.company_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if result.rows_affected() != 1 {
        return Err(DbError::OptimisticLockConflict);
    }

    // 6 — la trace, dans la même transaction.
    let mut amount = t.amount;
    amount.rescale(2);
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::for_actor(
            req.user_id,
            req.actor_api_key_id,
            "reconciliation.linked",
            "bank_transaction",
            req.bank_transaction_id,
            Some(serde_json::json!({
                "bank_transaction_id": req.bank_transaction_id,
                "settlement_id": candidate.settlement_id,
                "invoice_id": candidate.invoice_id,
                "journal_entry_id": candidate.journal_entry_id,
                "amount": amount.to_string(),
                "settlement_amount": candidate.amount.to_string(),
                "gap": candidate.gap.to_string(),
                "was_previously_rejected": t.auto_match_rejected_at.is_some(),
            })),
        ),
    )
    .await?;

    Ok(Ok(Linked {
        journal_entry_id: candidate.journal_entry_id,
        invoice_id: candidate.invoice_id,
        settlement_id: candidate.settlement_id,
    }))
}

// ─────────────────────────────────────────────────────────────────────────────
// Story v017-3a (#671) — rattacher une transaction à une écriture déjà passée
// ─────────────────────────────────────────────────────────────────────────────
//
// ⛔ **Pourquoi ce geste existe.** Un mouvement bancaire déjà comptabilisé —
// facture fournisseur payée depuis sa fiche (`supplier_invoices::pay_in_tx_as`),
// lot pain.001 d'une facture, écriture saisie au journal, règlement client par
// compte interne sur le compte de la banque — laissait sa transaction `pending`
// pour toujours : aucun chemin ne lisait l'écriture existante, la rejeter ne la
// rapproche pas, et l'affecter passe une **seconde** écriture. Elle empêchait la
// clôture du compte bancaire et restait au contrôle K2. Le rattachement la passe
// `reconciled` en pointant l'écriture **existante** : aucune écriture, aucun
// règlement, aucun lettrage. Kesh **liste**, l'utilisateur **choisit** : rien
// n'est rattaché d'office (règle « un appariement automatique propose, il ne
// crée jamais »).
//
// # La règle (une seule définition)
//
// Une écriture `e` est **rattachable** à une transaction `t` si et seulement si :
//
// 1. `t` est dans la devise du compte du grand livre **actuel** de son compte
//    bancaire (`CHF` quand ce compte n'a pas de devise), de montant non nul
//    ([`transaction_can_be_linked_to_entry`], Story 38-11c1 : auparavant CHF
//    seulement) — et, pour l'appelant, `pending` (rejetée ou non) ;
// 2. `e` est de la même société ;
// 3. son mouvement `M` sur le compte du grand livre **actuel** du compte
//    bancaire de `t` **égale** `t.amount`, en décimal exact — un crédit de la
//    banque appelle `M > 0`, un débit `M < 0`. `M` se compte dans la devise du
//    compte ([`entry_movements`]) : `SUM(debit) − SUM(credit)` de ses lignes
//    sur ce compte pour un compte CHF ; la somme signée de leurs montants en
//    devise (`amount_currency`) pour un compte en devise ;
// 4. `e` n'est rapprochée d'aucune transaction — **ou** d'une seule, qui est
//    l'**autre côté** de `t` : une transaction d'un **autre** compte bancaire,
//    soit de **même devise** que `t` et de montant **opposé** à `M` (un
//    virement entre ses comptes), soit d'une **autre devise** et de **signe**
//    opposé (les deux côtés d'une conversion passée en une écriture, Story
//    38-11c1) — Story 34-11b, #972 ; [`linkable_side`], qui suit la règle de
//    sens contraire de la 34-4, C-e344-11, et ne lit aucun lien de compte
//    bancaire à un grand livre autre que celui de `t`. Au plus **deux**
//    transactions par écriture, une de chaque côté ; jamais deux du même
//    compte bancaire ni deux du même sens — deux comptes bancaires qui
//    partagent un compte du grand livre ne rapprochent donc pas deux fois le
//    même mouvement ;
// 5. `e` ne contre-passe rien et n'est contre-passée par rien ;
// 6. `e` n'est pas l'écriture d'un règlement client par virement **sur le
//    compte bancaire de `t`** — celle-là relève de la Story 29-8
//    ([`find_link_candidates`]).
//
// Les conditions 2 à 6 sont **une** requête ([`entry_sql`]) : la
// liste ([`find_entry_candidates`]) et le geste ([`link_entry_in_tx`], restreint
// à `e.id`) en lisent le même texte.

/// Nombre maximal d'écritures candidates rendues (filtre et tri dans la
/// requête, **avant** `LIMIT`).
pub const ENTRY_CANDIDATES_LIMIT: i64 = 50;

/// Condition 1 de la règle du rattachement à une écriture : la transaction est
/// dans la devise `ledger_currency` du compte du grand livre **actuel** de son
/// compte bancaire (`"CHF"` quand ce compte n'a pas de devise, [`BASE_CURRENCY`]),
/// de montant **non nul** — crédit ou débit. Un montant nul (`-0.00` compris :
/// `Decimal::is_zero` ne regarde pas le signe) n'a pas de mouvement à égaler.
///
/// Story 38-11c1 (AC-1) : la devise du compte en second argument — auparavant
/// « CHF » en dur ; un compte CHF garde exactement la règle d'avant. Les
/// règlements groupés (Story 43-1a) passent [`BASE_CURRENCY`] : ils restent CHF.
///
/// Fonction pure, seule définition de la condition (la liste et le geste
/// l'appellent ; l'écran en tient le miroir, `canLink`).
pub fn transaction_can_be_linked_to_entry(t: &BankTransaction, ledger_currency: &str) -> bool {
    !t.amount.is_zero() && t.currency == ledger_currency
}

/// La devise du compte du grand livre `ledger_account_id` de la société —
/// [`BASE_CURRENCY`] quand il n'en a pas (Story 38-11c1, AC-1). Lecture
/// ordinaire, **hors verrou**, au pré-vol des routes du rattachement à une
/// écriture : sûre, car la devise d'un compte qui porte une ligne ne change
/// plus (`ACCOUNT_CURRENCY_LOCKED`, Story 37-1), et un compte sans ligne n'a
/// aucune écriture dont le mouvement égalerait une transaction. Un compte
/// absent ou d'une autre société → `DbError::NotFound` (inatteignable : le
/// compte bancaire tient son compte du grand livre par clé étrangère).
pub async fn bank_ledger_currency<'e, E>(
    executor: E,
    company_id: i64,
    ledger_account_id: i64,
) -> Result<String, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let row: Option<Option<String>> =
        sqlx::query_scalar("SELECT currency FROM accounts WHERE id = ? AND company_id = ?")
            .bind(ledger_account_id)
            .bind(company_id)
            .fetch_optional(executor)
            .await
            .map_err(map_db_error)?;
    match row {
        Some(currency) => Ok(currency.unwrap_or_else(|| BASE_CURRENCY.to_string())),
        None => Err(DbError::NotFound),
    }
}

/// Une écriture déjà passée à laquelle la transaction se rattache.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryCandidate {
    pub journal_entry_id: i64,
    pub entry_number: i64,
    pub fiscal_year_id: i64,
    pub entry_date: NaiveDate,
    pub journal: Journal,
    pub description: String,
    /// `M` — le mouvement de l'écriture sur le compte du grand livre actuel du
    /// compte bancaire, à deux décimales, signé (égal à `t.amount`).
    pub amount: Decimal,
    /// `|entry_date − date de paiement de t|`, en jours. Trie, ne filtre pas.
    pub days_apart: i64,
}

#[derive(sqlx::FromRow)]
struct EntryCandidateRow {
    journal_entry_id: i64,
    entry_number: i64,
    fiscal_year_id: i64,
    entry_date: NaiveDate,
    journal: Journal,
    description: String,
    amount: Decimal,
    days_apart: i64,
}

impl From<EntryCandidateRow> for EntryCandidate {
    fn from(r: EntryCandidateRow) -> Self {
        let mut amount = r.amount;
        amount.rescale(2);
        Self {
            journal_entry_id: r.journal_entry_id,
            entry_number: r.entry_number,
            fiscal_year_id: r.fiscal_year_id,
            entry_date: r.entry_date,
            journal: r.journal,
            description: r.description,
            amount,
            days_apart: r.days_apart,
        }
    }
}

/// Les trois emplois du texte des conditions 2 à 6 ([`entry_sql`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EntrySqlMode {
    /// La liste des candidates ([`find_entry_candidates`]).
    List,
    /// Restreinte à `e.id` — l'écriture désignée, que la variante porte (revue
    /// P1, B1-6 : une seule source pour le texte et la liaison) : le geste
    /// ([`link_entry_in_tx`]).
    One(i64),
    /// Story 34-4 (#828, AC-2), redéfinie par la Story 34-11b (#972, AC-10) —
    /// le **second côté** d'un virement : les conditions de la liste, **plus**
    /// [`HAS_LINK`] (l'écriture est déjà rapprochée). Une partie de la liste par
    /// construction : `matchedElsewhereCount ≤ entryCount`.
    MatchedElsewhere,
    /// Story 74-2 (#1596, D2) — **l'écriture d'un versement de prestataire**
    /// rattachable à `t` : les conditions de [`EntrySqlMode::MatchedElsewhere`]
    /// (candidate, et rapprochée de l'autre côté de `t`, seul lien qu'admet
    /// [`linkable_side`]), **plus** [`PROVIDER_LINK`] — la transaction
    /// rapprochée est sur un compte de prestataire. Une partie de
    /// `MatchedElsewhere` par construction ; tout refus a donc son remède
    /// (`…/link-entry`, mêmes conditions 1 à 6).
    PostedByProvider,
}

/// Le texte de la requête des conditions 2 à 6, et ses variantes
/// ([`EntrySqlMode`]) — `One` : restreinte à `e.id` —, pour le genre de
/// mouvement `kind` du compte du grand livre ([`entry_movements`], Story
/// 38-11c1).
///
/// Paramètres, dans l'ordre : date de paiement de `t` (proximité), compte du
/// grand livre actuel, `company_id`, `t.amount`, `t.bank_account_id` puis
/// `t.currency` deux fois (condition 4, [`linkable_side`]), `t.bank_account_id`
/// (condition 6), et — `One` — l'identifiant de l'écriture.
///
/// Un seul texte : les variantes n'en diffèrent que par l'ajout de
/// [`HAS_LINK`] ou la restriction à `e.id` (tests
/// `the_restricted_entry_query_is_the_list_query_plus_the_entry`,
/// `the_matched_elsewhere_query_is_the_list_query_plus_the_link`, pour les deux
/// genres).
///
/// - Le mouvement `M` se somme dans une **table dérivée par écriture**, en
///   jointure interne sur les lignes du compte lié actuel. ⚠️ Ici la jointure
///   est **redondante** avec la condition 3 : `M = t.amount ≠ 0` (condition 1)
///   écarte déjà une écriture sans ligne sur ce compte — elle ne porte aucune
///   garde que la condition 3 ne porte (au contraire de la 29-8, où c'est
///   elle qui écarte le cas `M = 0`). Le filtre `l.account_id = ?`, lui, est
///   porteur : sans lui la somme couvrirait toutes les lignes d'une écriture
///   équilibrée, `M = 0` (mutation M2bis).
/// - ⛔ `bank_transactions` n'entre **jamais** dans le `FROM` de la somme (le
///   produit multiplierait les lignes) : la condition 4 est faite de
///   sous-requêtes.
/// - La proximité lit la date de paiement **liée en paramètre**
///   ([`payment_date`]) : la requête ne réécrit jamais
///   `COALESCE(value_date, booking_date)`.
/// - Tri par jours d'écart, puis identifiant ; [`ENTRY_CANDIDATES_LIMIT`] au
///   plus, filtre et tri **avant** `LIMIT`.
fn entry_sql(mode: EntrySqlMode, kind: MovementKind) -> String {
    format!(
        "SELECT e.id AS journal_entry_id, e.entry_number, e.fiscal_year_id, e.entry_date, \
                e.journal, e.description, m.movement AS amount, \
                CAST(ABS(DATEDIFF(e.entry_date, ?)) AS SIGNED) AS days_apart \
         {} \
         WHERE e.company_id = ? \
           AND m.movement = ? \
           AND {} \
           AND {ENTRY_NOT_REVERSED_NOR_SETTLEMENT}{}{} \
         ORDER BY days_apart, e.id LIMIT {ENTRY_CANDIDATES_LIMIT}",
        entry_movements(kind),
        linkable_side(),
        match mode {
            EntrySqlMode::MatchedElsewhere => format!(" AND {HAS_LINK}"),
            EntrySqlMode::PostedByProvider => format!(" AND {HAS_LINK} AND {PROVIDER_LINK}"),
            _ => String::new(),
        },
        if matches!(mode, EntrySqlMode::One(_)) {
            " AND e.id = ?"
        } else {
            ""
        }
    )
}

/// **L'autre côté** de `t` (Story 34-11b, #972 ; règle de sens contraire de la
/// Story 34-4, C-e344-11 ; seconde branche de la Story 38-11c1, AC-1b) — le
/// prédicat, sur une transaction `bt` liée à l'écriture, qui la reconnaît comme
/// l'autre côté de la transaction `t` : un **autre** compte bancaire, et, au
/// choix (**deux branches**) :
///
/// - **même devise** que `t` et montant **opposé** à `movement` — un virement
///   entre ses comptes (retrait PayPal CHF vers la banque, versement Stripe
///   reçu sur Wise) ;
/// - **autre devise** que `t` et **signe** opposé à celui de `movement` — les
///   deux côtés d'une conversion passée en une écriture (38-11c2 AC-8) : les
///   montants ne se comparent pas d'une devise à l'autre.
///
/// `movement` est le mouvement de l'écriture sur le grand livre de `t`, égal à
/// `t.amount` (`m.movement` dans la liste, le geste et la page ; `?` lié à
/// `t.amount` dans [`transfer_other_side`]).
///
/// **Ordre des `?` du texte** (entrelacés, non groupés) : `t.bank_account_id`,
/// `t.currency`, `movement` s'il est `?`, `t.currency`, `movement` s'il est
/// `?`. La devise de `t` suit son compte bancaire : commune à toute une page,
/// comme `t.bank_account_id` (après la condition 1, c'est la devise du compte
/// du grand livre). ⛔ Aucun `AND bt.currency = …` isolé : il contredirait la
/// seconde branche. **Un** texte pour les trois prestataires (PayPal, Wise,
/// Stripe : 39-11c AC-3 et 40-7c AC-1 le réutilisent).
///
/// **Inerte pour l'existant** : tant qu'aucun compte bancaire n'est en devise
/// hors prestataire (C-37-9), toute transaction liée est en CHF et la seconde
/// branche ne s'active jamais.
///
/// ⛔ **Une seule définition** (choix C-e341-35, C-e34b-3) : la condition 4 de
/// la liste et du geste ([`linkable_side`]), le second côté compté par la page
/// ([`count_already_booked_for_page`]) et la décision « retrait du seul lien »
/// de l'annulation ([`transfer_other_side`], lue par
/// [`super::reconciliation_cancel::entry_cancel_outlook`], qui sert la vue,
/// les candidates et `cancel_in_tx`) en dérivent toutes.
///
/// ⛔ **Fondé sur l'écriture et ses transactions, jamais sur le lien actuel
/// d'un autre compte bancaire à son grand livre** : ce lien se modifie après
/// coup. Un virement de A vers B est un débit de A et un crédit de B ;
/// l'écriture qui le porte, rapprochée du débit de A, a sur le grand livre de
/// B un mouvement égal au crédit de B — la transaction rapprochée est de
/// montant opposé. Une recette rapprochée sur un autre compte (même grand livre
/// partagé, ou relié ailleurs depuis) va dans le **même** sens : elle n'est
/// jamais l'autre côté (tests `s34_4_ac2_comptes_partages_ne_comptent_pas`,
/// `s34_4_ac2_compte_relie_ailleurs_ne_fait_pas_rejeter`,
/// `s34_11b_ac4c_comptes_relies`).
///
/// **Jamais une écriture de règlement** (revue P1, E1-3 ; choix C-e34b-8,
/// récrit) : une écriture qui règle une facture client
/// (`invoice_settlements`) ou une facture fournisseur **payée**
/// (`supplier_invoices.settlement_journal_entry_id`, le classement de
/// `reconciliation_cancel`) n'a pas d'« autre côté ». Atteignable seulement
/// par un compte bancaire relié au compte débiteurs ou créanciers ; sans
/// cette garde, le retrait seul laisserait la facture payée sans transaction
/// de son compte. Le retrait seul ne vaut donc que pour le genre `Entry`.
///
/// Revue P2 (B2-3, E2-4) : les deux sous-requêtes reprennent **les mêmes
/// critères** que le classement (`reconciliation_cancel::classify` : ligne
/// `invoice_settlements` de l'écriture ; facture fournisseur `paid` qui la
/// porte, `SUPPLIER_SETTLEMENT_CLASSIFY_SQL`), bornées comme lui par la
/// société de la transaction. Le **bras fournisseur** est gardé par un test
/// (`the_settlement_exclusion_matches_the_classification`) qui compare, critère
/// par critère, le `WHERE` de `SUPPLIER_SETTLEMENT_CLASSIFY_SQL` à la seconde
/// sous-requête. Le **bras client**, dont le classement s'écrit en ligne dans
/// `reconciliation_cancel`, sans constante à comparer, est gardé par les tests
/// HTTP `s34_11b_e1_3_…` et `s34_11b_b2_2_…` (`reconciliation_link_entry_e2e.rs`),
/// qui vérifient qu'une écriture classée règlement n'a pas d'autre côté.
fn other_side_predicate(movement: &str) -> String {
    format!(
        "(bt.bank_account_id <> ? \
          AND ((bt.currency = ? AND bt.amount = -({movement})) \
               OR (bt.currency <> ? AND SIGN(bt.amount) = -SIGN({movement}))) \
          AND NOT EXISTS (SELECT 1 FROM invoice_settlements s2 \
                           WHERE s2.company_id = bt.company_id \
                             AND s2.journal_entry_id = bt.matched_entry_id) \
          AND NOT EXISTS (SELECT 1 FROM supplier_invoices si2 \
                           WHERE si2.company_id = bt.company_id \
                             AND si2.settlement_journal_entry_id = bt.matched_entry_id \
                             AND si2.status = 'paid'))"
    )
}

/// Condition 4 de la règle (Story 34-11b) : **aucune** transaction liée à `e`
/// n'est autre que l'autre côté de `t` ([`other_side_predicate`]), et **une**
/// au plus est liée. Paramètres : `t.bank_account_id`, `t.currency`,
/// `t.currency` (le mouvement est `m.movement`, sans liaison).
///
/// Remplace « `e` n'est rapprochée d'aucune transaction » (v017-3a), qui
/// refusait le second côté d'un virement (fiche 34-11b, « le blocage »).
/// Ce que refuse encore la condition, sans lire aucun lien de compte à un
/// grand livre : une transaction déjà liée du **même** compte bancaire
/// (mutation M1 de la fiche : l'ancienne forme), une transaction liée du
/// **même** sens — un compte bancaire qui partage le grand livre de `t`, ou un
/// compte délié ou relié ailleurs depuis, pour une transaction du même grand
/// livre (mutations M2, M8, M9) —, une écriture de règlement déjà rapprochée,
/// et une troisième transaction. Ce qu'elle admet : l'autre mouvement d'une
/// écriture de virement à deux lignes de banque, même si le compte rapproché
/// a été relié ailleurs depuis (le signe de sa transaction prouve le
/// mouvement). Un virement éclaté sur plus de deux comptes de même devise n'a
/// plus de second côté rattachable : aucun montant n'est opposé à celui du
/// premier.
///
/// ⚠️ **Le plafond `<= 1` est une défense en profondeur, inerte aujourd'hui**
/// (revue P1, E1-4, B1-3 ; mutation M2b **équivalente**). Démonstration
/// (Story 38-11c1, AC-1b, qui remplace celle par les montants, `bt₁.amount =
/// −M = bt₂.amount`, qui ne vaut plus pour la seconde branche) : **chaque**
/// branche impose `SIGN(bt.amount) = −SIGN(M)` (la première par `bt.amount =
/// −M`). Deux transactions liées sont de signes opposés — la seconde n'est
/// entrée qu'en étant l'autre côté de la première, et `M` de la seconde a son
/// signe (condition 3) ; une troisième devrait être de signe opposé **aux
/// deux** — impossible, les montants étant non nuls (condition 1). Le
/// `NOT EXISTS` suffit. Le test (e) de la 38-11c1
/// (`s38_11c1_conversion_a_une_ecriture`) le garde par le comportement, et le
/// test (g) (`s38_11c1_le_signe_de_la_seconde_branche`) le signe sur lequel
/// repose la démonstration.
fn linkable_side() -> String {
    format!(
        "NOT EXISTS (SELECT 1 FROM bank_transactions bt \
                      WHERE bt.matched_entry_id = e.id AND NOT {}) \
         AND (SELECT COUNT(*) FROM bank_transactions bt \
               WHERE bt.matched_entry_id = e.id) <= 1",
        other_side_predicate("m.movement")
    )
}

/// Correctif #1538 — l'écriture est rapprochée de **l'autre côté** de `t`
/// ([`other_side_predicate`]), quels que soient ses autres liens : la colonne
/// `posted` de la lecture par page ([`page_entry_rows`]). Paramètres :
/// `t.bank_account_id`, `t.currency`, `t.currency`. ⚠️ Dans la **liste de
/// sélection** seulement : MariaDB refuse `m.movement` dans cet `EXISTS` placé
/// en `WHERE` (`Unknown column 'm.movement' in 'WHERE'`, la condition étant
/// poussée dans la table dérivée).
///
/// À la différence de [`linkable_side`] et [`HAS_LINK`], une
/// transaction du **même** compte bancaire déjà liée à l'écriture (un
/// rattachement fait par erreur à la place de la transaction que l'écriture
/// nomme) ne la retire pas : la transaction qu'elle nomme reste déjà
/// comptabilisée, jamais écrite une seconde fois.
fn posted_elsewhere_side() -> String {
    format!(
        "EXISTS (SELECT 1 FROM bank_transactions bt \
                  WHERE bt.matched_entry_id = e.id AND {})",
        other_side_predicate("m.movement")
    )
}

/// L'écriture est déjà rapprochée d'au moins une transaction — ajoutée aux
/// conditions de la liste, elle donne le second côté
/// ([`EntrySqlMode::MatchedElsewhere`]). Sans paramètre.
const HAS_LINK: &str =
    "EXISTS (SELECT 1 FROM bank_transactions bt WHERE bt.matched_entry_id = e.id)";

/// Story 74-2 (#1596, D2) — l'écriture est rapprochée d'une transaction d'un
/// **compte de prestataire** (PayPal, Wise, Stripe : `bank_accounts.provider`
/// non nul). Ajoutée à [`EntrySqlMode::MatchedElsewhere`], elle donne
/// [`EntrySqlMode::PostedByProvider`] ; [`linkable_side`] garantissant que
/// l'unique lien est l'autre côté de `t`, elle n'a pas à répéter
/// [`other_side_predicate`]. Sans paramètre.
const PROVIDER_LINK: &str = "EXISTS (SELECT 1 FROM bank_transactions bt \
     JOIN bank_accounts ba ON ba.id = bt.bank_account_id AND ba.company_id = bt.company_id \
     WHERE bt.matched_entry_id = e.id AND ba.provider IS NOT NULL)";

/// L'**autre côté** de la transaction `t` sur l'écriture `entry_id` : une
/// transaction **autre que `t`**, liée à l'écriture, d'un **autre** compte
/// bancaire, de même devise et de montant **opposé** à `t.amount`, ou d'une
/// autre devise et de signe opposé ([`other_side_predicate`]) — son
/// identifiant, ou `None`. Liaisons : `company_id`, `entry_id`, `t.id`, puis
/// `t.bank_account_id`, `t.currency`, `t.amount`, `t.currency`, `t.amount`.
///
/// Story 34-11b (#972, C-e341-35) — la seule définition de « l'autre côté
/// légitime », pour une transaction **liée** (l'annulation : retirer le seul
/// lien, `reconciliation_cancel::cancel_in_tx`, et sa vue) comme pour une
/// transaction **prospective** (la candidate : `entry_cancel_outlook` depuis
/// `GET …/entry-candidates`). Pour une transaction liée, `t.amount` égalait `M`
/// au rattachement ; le prédicat ne relit pas `M`, qui dépend du lien actuel
/// du compte de `t` à son grand livre.
///
/// Lecture **ordinaire**, jamais verrouillante : l'annulation la fait après
/// le verrou de l'écriture (`cancel_in_tx`, étape 3) — une lecture
/// verrouillante de la ligne de l'autre côté attendrait l'annulation
/// concurrente de cet autre côté, qui la tient en exclusif et attend
/// l'écriture : un interblocage à chaque double annulation.
pub async fn transfer_other_side(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    entry_id: i64,
    t: &BankTransaction,
) -> Result<Option<i64>, DbError> {
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!(
        "SELECT bt.id FROM bank_transactions bt \
          WHERE bt.company_id = ? AND bt.matched_entry_id = ? AND bt.id <> ? \
            AND {} \
          ORDER BY bt.id LIMIT 1",
        other_side_predicate("?")
    )))
    .bind(company_id)
    .bind(entry_id)
    .bind(t.id)
    // `other_side_predicate("?")` : compte, devise, montant, devise, montant.
    .bind(t.bank_account_id)
    .bind(&t.currency)
    .bind(t.amount)
    .bind(&t.currency)
    .bind(t.amount)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Le genre du mouvement `M` d'une écriture sur le compte du grand livre
/// (Story 38-11c1, AC-1) : en CHF, ou dans la devise du compte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MovementKind {
    /// Compte du grand livre sans devise : `M` en francs.
    Chf,
    /// Compte du grand livre en devise : `M` dans cette devise.
    Foreign,
}

impl MovementKind {
    /// Le genre du compte de devise `ledger_currency` ([`BASE_CURRENCY`] pour
    /// un compte sans devise).
    fn of(ledger_currency: &str) -> Self {
        if ledger_currency == BASE_CURRENCY {
            Self::Chf
        } else {
            Self::Foreign
        }
    }
}

/// La somme d'un mouvement en CHF : le texte d'avant la Story 38-11c1.
const CHF_MOVEMENT_SUM: &str = "SUM(l.debit) - SUM(l.credit)";

/// La somme d'un mouvement en devise (Story 38-11c1, AC-1) : le montant en
/// devise de chaque ligne, du signe de son côté. Une ligne de réévaluation
/// (`amount_currency = 0`, `chk_jel_fx_amount`) n'y pèse rien ; une ligne d'un
/// compte en devise porte son montant en devise (contrôle central des lignes
/// en devise de la Story 37-3a, `ACCOUNT_REQUIRES_CURRENCY`).
const FOREIGN_MOVEMENT_SUM: &str =
    "SUM(CASE WHEN l.debit > 0 THEN l.amount_currency ELSE -l.amount_currency END)";

/// La jointure qui donne `M`, le mouvement de chaque écriture sur le compte du
/// grand livre actuel (conditions 3 de la règle, sans le test de montant),
/// compté selon `kind` ([`CHF_MOVEMENT_SUM`], [`FOREIGN_MOVEMENT_SUM`]).
/// Paramètre : le compte du grand livre. Partagée par [`entry_sql`] et la
/// lecture par page de la Story 34-4 ([`count_already_booked_for_page`]) :
/// sans elle, une transaction EUR de la page serait comptée contre des
/// mouvements CHF.
fn entry_movements(kind: MovementKind) -> String {
    let sum = match kind {
        MovementKind::Chf => CHF_MOVEMENT_SUM,
        MovementKind::Foreign => FOREIGN_MOVEMENT_SUM,
    };
    format!(
        "FROM journal_entries e \
     JOIN (SELECT l.entry_id, {sum} AS movement \
             FROM journal_entry_lines l \
            WHERE l.account_id = ? \
            GROUP BY l.entry_id) m ON m.entry_id = e.id"
    )
}

/// Conditions 5 et 6 de la règle : ni contre-passée ni contre-passation, et
/// hors règlement client par virement sur le compte bancaire de `t`.
/// Paramètre : `t.bank_account_id`. Partagé comme [`entry_movements`].
const ENTRY_NOT_REVERSED_NOR_SETTLEMENT: &str = "e.reverses_entry_id IS NULL \
     AND NOT EXISTS (SELECT 1 FROM journal_entries r WHERE r.reverses_entry_id = e.id) \
     AND NOT EXISTS (SELECT 1 FROM invoice_settlements s \
                      WHERE s.journal_entry_id = e.id \
                        AND s.settlement_type = 'bank_transfer' \
                        AND s.settlement_bank_account_id = ?)";

/// Exécute [`entry_sql`] pour `t`, dans le mode demandé (l'écriture de
/// [`EntrySqlMode::One`] est portée par la variante), le mouvement compté
/// dans la devise `ledger_currency` du compte du grand livre.
async fn query_entry_sql<'e, E>(
    executor: E,
    company_id: i64,
    t: &BankTransaction,
    bank_ledger_account_id: i64,
    ledger_currency: &str,
    mode: EntrySqlMode,
) -> Result<Vec<EntryCandidate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let sql = entry_sql(mode, MovementKind::of(ledger_currency));
    let mut q = sqlx::query_as::<_, EntryCandidateRow>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(payment_date(t))
        .bind(bank_ledger_account_id)
        .bind(company_id)
        .bind(t.amount)
        // Condition 4 (`linkable_side`) : compte, devise, devise ; puis
        // condition 6 : compte.
        .bind(t.bank_account_id)
        .bind(&t.currency)
        .bind(&t.currency)
        .bind(t.bank_account_id);
    if let EntrySqlMode::One(id) = mode {
        q = q.bind(id);
    }
    let rows = q.fetch_all(executor).await.map_err(map_db_error)?;
    Ok(rows.into_iter().map(EntryCandidate::from).collect())
}

/// Exécute [`entry_sql`] pour `t` — la liste, ou le geste si `journal_entry_id`
/// est donné.
async fn query_entry_candidates<'e, E>(
    executor: E,
    company_id: i64,
    t: &BankTransaction,
    bank_ledger_account_id: i64,
    ledger_currency: &str,
    journal_entry_id: Option<i64>,
) -> Result<Vec<EntryCandidate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let mode = match journal_entry_id {
        Some(id) => EntrySqlMode::One(id),
        None => EntrySqlMode::List,
    };
    query_entry_sql(
        executor,
        company_id,
        t,
        bank_ledger_account_id,
        ledger_currency,
        mode,
    )
    .await
}

/// Les écritures rattachables à `t` — conditions 1 à 6 —, triées par jours
/// d'écart croissants puis identifiant ; [`ENTRY_CANDIDATES_LIMIT`] au plus.
/// Vide, **sans requête**, si la condition 1 est fausse.
///
/// `bank_ledger_account_id` : le compte du grand livre **actuel** du compte
/// bancaire de `t` ; `ledger_currency` : sa devise ([`bank_ledger_currency`],
/// lue au pré-vol). L'appelant a vérifié que `t` est `pending`. Lecture non
/// verrouillante ; rien n'est écrit, rien n'est présélectionné.
pub async fn find_entry_candidates<'e, E>(
    executor: E,
    company_id: i64,
    t: &BankTransaction,
    bank_ledger_account_id: i64,
    ledger_currency: &str,
) -> Result<Vec<EntryCandidate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    if !transaction_can_be_linked_to_entry(t, ledger_currency) {
        return Ok(Vec::new());
    }
    query_entry_candidates(
        executor,
        company_id,
        t,
        bank_ledger_account_id,
        ledger_currency,
        None,
    )
    .await
}

// ─────────────────────────────────────────────────────────────────────────────
// Story 34-4 (#828) — signaler une transaction qui semble déjà comptabilisée
// ─────────────────────────────────────────────────────────────────────────────

/// Les écritures qui semblent être **l'autre côté** d'un virement de `t` entre
/// deux comptes bancaires propres (Story 34-4, AC-2 ; redéfinies par la Story
/// 34-11b, AC-10) : parmi les candidates de [`find_entry_candidates`], celles
/// qui sont **déjà rapprochées** ([`HAS_LINK`]) — la condition 4 n'admettant
/// qu'un lien, celui de l'autre côté. Une partie des candidates, par
/// construction ; [`ENTRY_CANDIDATES_LIMIT`] au plus. Vide, sans requête, si
/// la condition 1 est fausse. Lecture non verrouillante.
pub async fn find_matched_elsewhere<'e, E>(
    executor: E,
    company_id: i64,
    t: &BankTransaction,
    bank_ledger_account_id: i64,
    ledger_currency: &str,
) -> Result<Vec<EntryCandidate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    if !transaction_can_be_linked_to_entry(t, ledger_currency) {
        return Ok(Vec::new());
    }
    query_entry_sql(
        executor,
        company_id,
        t,
        bank_ledger_account_id,
        ledger_currency,
        EntrySqlMode::MatchedElsewhere,
    )
    .await
}

/// Story 74-2 (#1596, D2) — les écritures de **versement de prestataire**
/// rattachables à `t` ([`EntrySqlMode::PostedByProvider`]) : parmi celles de
/// [`find_matched_elsewhere`], celles dont la transaction rapprochée est sur un
/// compte de prestataire. Triées par jours d'écart puis identifiant ;
/// [`ENTRY_CANDIDATES_LIMIT`] au plus. Vide, sans requête, si la condition 1
/// est fausse. Lecture non verrouillante. Non vide **si et seulement si** la
/// réconciliation générique refuse d'écrire `t`
/// ([`refuse_if_posted_by_provider`]).
pub async fn find_posted_by_provider<'e, E>(
    executor: E,
    company_id: i64,
    t: &BankTransaction,
    bank_ledger_account_id: i64,
    ledger_currency: &str,
) -> Result<Vec<EntryCandidate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    if !transaction_can_be_linked_to_entry(t, ledger_currency) {
        return Ok(Vec::new());
    }
    query_entry_sql(
        executor,
        company_id,
        t,
        bank_ledger_account_id,
        ledger_currency,
        EntrySqlMode::PostedByProvider,
    )
    .await
}

/// Le compte du grand livre du compte bancaire `bank_account_id` et sa devise,
/// ou `None` s'il n'en a pas (ou si le compte manque) : la suite du geste
/// décide alors comme avant la Story 74-2.
async fn bank_ledger_of(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    bank_account_id: i64,
) -> Result<Option<(i64, String)>, DbError> {
    let ledger: Option<Option<i64>> = sqlx::query_scalar(
        "SELECT journal_account_id FROM bank_accounts WHERE id = ? AND company_id = ?",
    )
    .bind(bank_account_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let Some(Some(ledger)) = ledger else {
        return Ok(None);
    };
    let currency = bank_ledger_currency(&mut *conn, company_id, ledger).await?;
    Ok(Some((ledger, currency)))
}

/// Story 74-2 (#1596, D3) — la garde des routes unitaires de la réconciliation
/// générique (`POST /reconciliation/manual`, `/split`) : `t` est refusée si
/// l'écriture d'un versement de prestataire lui est rattachable
/// ([`find_posted_by_provider`]) — `DbError::BankTransactionPostedByProvider`,
/// la plus proche par date.
///
/// `bank_ledger_account_id` est le compte du grand livre **où la route écrit**
/// (celui de son pré-vol) : la garde cherche l'écriture du versement sur ce
/// même compte, sans le relire (revue P1 de la 74-2, P1-3).
///
/// ⛔ **Sous le verrou nommé du compte**, après la relecture de `t` et avant
/// toute écriture : le verrou sérialise le geste avec l'acceptation d'un
/// versement Stripe vers ce compte et avec la route `…/link-entry`, des deux
/// côtés de l'écriture ; la vue de la transaction est prise après son
/// acquisition. L'acceptation d'un prestataire (sauf son genre `link_entry`,
/// qui ne verrouille que le compte du prestataire) prend aussi le verrou du
/// compte de sa contrepartie (#1851) et ne le rend qu'après son commit :
/// passée la première, elle est vue ici. La route appelante rend de même son
/// verrou après son commit (`with_account_lock_past_commit`) : passée la
/// première, l'acceptation qui attendait la voit. Lectures ordinaires, non
/// verrouillantes.
pub async fn refuse_if_posted_by_provider(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    bank_ledger_account_id: i64,
    t: &BankTransaction,
) -> Result<(), DbError> {
    let currency = bank_ledger_currency(&mut *conn, company_id, bank_ledger_account_id).await?;
    let found =
        find_posted_by_provider(&mut *conn, company_id, t, bank_ledger_account_id, &currency)
            .await?;
    match found.first() {
        Some(e) => Err(DbError::BankTransactionPostedByProvider {
            bank_transaction_id: t.id,
            journal_entry_id: e.journal_entry_id,
        }),
        None => Ok(()),
    }
}

/// Story 74-2 (#1596, D3) — la garde d'un **lot** d'acceptation, en **une**
/// lecture par page ([`page_entry_rows`]) au lieu d'une lecture d'`entry_sql`
/// par proposition (≈ 12 ms chacune sous le verrou du compte, au-delà de son
/// délai pour un lot de 500) : pour chaque transaction de `transactions`
/// (toutes du compte `bank_account_id`, déjà filtrées `pending` par
/// l'appelant), la **première** écriture de [`find_posted_by_provider`] — même
/// ordre, jours d'écart à la date de paiement puis identifiant. Une
/// transaction sans écriture de versement est absente ; un compte sans compte
/// du grand livre rend une table vide. Égalité avec
/// [`find_posted_by_provider`] testée (`reconciliation_versement_deja_passe_e2e.rs`).
///
/// **Équivalence pour tout le lot** : les propositions n'écrivent que des
/// écritures neuves rapprochées de transactions **de ce compte** — aucune ne
/// devient l'écriture d'un versement de prestataire, ni ne retire une telle
/// écriture des candidates d'une autre transaction du lot. Sous le verrou
/// nommé, avant la boucle ; lectures ordinaires.
pub async fn find_posted_by_provider_for_lot(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    bank_account_id: i64,
    transactions: &[BankTransaction],
) -> Result<std::collections::HashMap<i64, i64>, DbError> {
    let mut out = std::collections::HashMap::new();
    let Some((ledger, currency)) = bank_ledger_of(conn, company_id, bank_account_id).await? else {
        return Ok(out);
    };
    let (linkable, amounts) = linkable_page(
        "find_posted_by_provider_for_lot",
        bank_account_id,
        &currency,
        transactions,
    )?;
    if linkable.is_empty() {
        return Ok(out);
    }
    let rows = page_entry_rows(
        &mut *conn,
        company_id,
        bank_account_id,
        ledger,
        &currency,
        &amounts,
        PageUse::All,
    )
    .await?;
    for t in linkable {
        let paid = payment_date(t);
        if let Some(r) = rows
            .iter()
            .filter(|r| r.movement == t.amount && r.posted_by_provider())
            .min_by_key(|r| ((r.entry_date - paid).num_days().abs(), r.entry_id))
        {
            out.insert(t.id, r.entry_id);
        }
    }
    Ok(out)
}

/// Ce qui, aux livres, ressemble déjà à une transaction (Story 34-4, AC-1).
/// Chaque nombre vaut au plus 50, et la liste compte au plus
/// [`SIMILAR_ENTRIES_LIMIT`] écritures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlreadyBookedCounts {
    /// La longueur de [`find_link_candidates`] — la section des règlements du
    /// dialogue *Rattacher à une écriture existante*.
    pub settlement_count: usize,
    /// La longueur de [`find_entry_candidates`] — la section des écritures du
    /// même dialogue.
    pub entry_count: usize,
    /// La longueur de [`find_matched_elsewhere`].
    pub matched_elsewhere_count: usize,
    /// Story 74-2 (#1596, D5) — la longueur de [`find_posted_by_provider`] :
    /// parmi les précédentes, les écritures de versement de prestataire.
    /// Positif si et seulement si la réconciliation générique refuse d'écrire
    /// la transaction.
    pub provider_posted_count: usize,
    /// #2370 — les écritures que comptent `settlement_count` et `entry_count`,
    /// réunies **sans doublon** (un règlement groupé a plusieurs lignes pour une
    /// écriture), **par identifiant décroissant**, [`SIMILAR_ENTRIES_LIMIT`] au
    /// plus. Une écriture neuve a le plus grand identifiant : le plafond ne la
    /// cache jamais. Vide si et seulement si les deux nombres sont nuls.
    pub journal_entry_ids: Vec<i64>,
}

/// #2370 — le plafond d'[`AlreadyBookedCounts::journal_entry_ids`], et celui de
/// la liste qu'une demande renvoie pour dire ce qu'elle a vu
/// (`acknowledgedEntryIds`).
pub const SIMILAR_ENTRIES_LIMIT: usize = 50;

/// Compte, pour **chaque transaction d'une page** d'un même compte bancaire, ce
/// que le dialogue de rattachement proposerait et ce qui semble l'autre côté
/// d'un virement (Story 34-4, #828, AC-1, AC-2, AC-8).
///
/// ⛔ **Les mêmes nombres que les fonctions du dialogue** (C-v017-3-7 : aucune
/// seconde règle) : pour chaque `t`, `settlement_count`, `entry_count` et
/// `matched_elsewhere_count` égalent les longueurs de [`find_link_candidates`],
/// [`find_entry_candidates`] et [`find_matched_elsewhere`] — test d'égalité
/// `s34_4_ac8_la_lecture_par_page_egale_les_fonctions_du_dialogue`. Les
/// conditions SQL sont les **mêmes textes** ([`LINKABLE_SETTLEMENTS`],
/// [`entry_movements`], [`linkable_side`], [`HAS_LINK`],
/// [`ENTRY_NOT_REVERSED_NOR_SETTLEMENT`]) ; seuls les tests de montant et le
/// plafond de 50 passent en Rust, sur des décimaux exacts. Depuis la Story
/// 34-11b, la condition 4 lit `t.bank_account_id` — commun à toute la page,
/// d'où une seule colonne par écriture —, et `matched_elsewhere_count` compte
/// les candidates **et** rapprochées.
///
/// #2370 — la **même** lecture sert au signal de l'écran et au contrôle fait au
/// moment d'écrire ([`similar_entries_for_lot`], [`refuse_if_possibly_booked`]) :
/// elle reçoit une connexion, pour se faire dans la transaction du geste.
///
/// **Pourquoi par page** (AC-8) : trois lectures par transaction coûtaient,
/// mesuré, ≈ 18,5 s pour 500 transactions sur un historique de 20 000
/// écritures (chacune agrège toutes les lignes du compte du grand livre) ; deux
/// lectures par page n'agrègent ces lignes que deux fois.
///
/// Toutes les transactions doivent être du compte `bank_account_id`
/// (`DbError::Invariant` sinon) : la condition 6 et le second côté le lisent.
/// `ledger_currency` est la devise du compte du grand livre (Story 38-11c1) :
/// commune à toute la page, elle compte le mouvement ([`entry_movements`]) et
/// paramètre la condition 4 ; la section des règlements reste CHF
/// ([`transaction_can_be_linked`]). Une transaction absente de la table rendue
/// n'a rien à quoi se rattacher (autre devise que celle du compte, montant
/// nul, [`transaction_can_be_linked_to_entry`]). Lectures ordinaires, sans
/// verrou ; rien n'est écrit. Une erreur remonte.
pub async fn count_already_booked_for_page(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    bank_account_id: i64,
    bank_ledger_account_id: i64,
    ledger_currency: &str,
    transactions: &[BankTransaction],
    amount_tolerance: Decimal,
) -> Result<std::collections::HashMap<i64, AlreadyBookedCounts>, DbError> {
    let (linkable, amounts) = linkable_page(
        "count_already_booked_for_page",
        bank_account_id,
        ledger_currency,
        transactions,
    )?;
    let mut counts = std::collections::HashMap::with_capacity(linkable.len());
    if linkable.is_empty() {
        return Ok(counts);
    }

    // Les règlements rattachables du compte (conditions 2 et 3, `M > 0`) : leur
    // écriture et leur `M` ; la condition 4 (`0 ≤ t.amount − M ≤ tolérance`)
    // passe en Rust.
    let settlements: Vec<(i64, Decimal)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT s.journal_entry_id, m.movement {LINKABLE_SETTLEMENTS}"
    )))
    .bind(bank_ledger_account_id)
    .bind(company_id)
    .bind(bank_account_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;

    // Les écritures dont `M` égale le montant d'une transaction de la page
    // (conditions 2, 3, 5, 6), avec la condition 4 de la liste (Story 34-11b :
    // `linkable_side`) et le lien existant (`HAS_LINK`), chacune en colonne.
    let entries = page_entry_rows(
        &mut *conn,
        company_id,
        bank_account_id,
        bank_ledger_account_id,
        ledger_currency,
        &amounts,
        PageUse::All,
    )
    .await?;

    let cap = |n: usize, limit: i64| n.min(limit as usize);
    for t in linkable {
        // Les écritures des règlements retenus : une par ligne de règlement.
        let mut journal_entry_ids: Vec<i64> = if transaction_can_be_linked(t) {
            settlements
                .iter()
                .filter(|(_, m)| {
                    let gap = t.amount - *m;
                    gap >= Decimal::ZERO && gap <= amount_tolerance
                })
                .map(|(entry_id, _)| *entry_id)
                .collect()
        } else {
            Vec::new()
        };
        let settlement_count = journal_entry_ids.len();
        let candidates = entries
            .iter()
            .filter(|r| r.movement == t.amount && r.candidate);
        journal_entry_ids.extend(candidates.clone().map(|r| r.entry_id));
        journal_entry_ids.sort_unstable_by(|a, b| b.cmp(a));
        journal_entry_ids.dedup();
        journal_entry_ids.truncate(SIMILAR_ENTRIES_LIMIT);
        let entry_count = candidates.clone().count();
        let matched_elsewhere_count = candidates.clone().filter(|r| r.linked).count();
        let provider_posted_count = candidates.filter(|r| r.posted_by_provider()).count();
        counts.insert(
            t.id,
            AlreadyBookedCounts {
                settlement_count: cap(settlement_count, LINK_CANDIDATES_LIMIT),
                entry_count: cap(entry_count, ENTRY_CANDIDATES_LIMIT),
                matched_elsewhere_count: cap(matched_elsewhere_count, ENTRY_CANDIDATES_LIMIT),
                provider_posted_count: cap(provider_posted_count, ENTRY_CANDIDATES_LIMIT),
                journal_entry_ids,
            },
        );
    }
    Ok(counts)
}

/// #2370 — les écritures semblables à **une** transaction :
/// [`AlreadyBookedCounts::journal_entry_ids`], la liste que la page de
/// réconciliation a montrée, lue maintenant. Vide si rien ne lui ressemble ou
/// si elle n'a rien à quoi se rattacher. Lectures ordinaires.
pub async fn similar_entries(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    bank_ledger_account_id: i64,
    t: &BankTransaction,
    amount_tolerance: Decimal,
) -> Result<Vec<i64>, DbError> {
    let currency = bank_ledger_currency(&mut *conn, company_id, bank_ledger_account_id).await?;
    let mut counts = count_already_booked_for_page(
        conn,
        company_id,
        t.bank_account_id,
        bank_ledger_account_id,
        &currency,
        std::slice::from_ref(t),
        amount_tolerance,
    )
    .await?;
    Ok(counts
        .remove(&t.id)
        .map(|c| c.journal_entry_ids)
        .unwrap_or_default())
}

/// #2370 — les écritures semblables à chaque transaction d'un **lot**
/// d'acceptation, en deux lectures ([`count_already_booked_for_page`]) : pour
/// chacune de `transactions` (toutes du compte `bank_account_id`, déjà filtrées
/// `pending` par l'appelant), la liste de [`similar_entries`]. Une transaction
/// sans écriture semblable est absente ; un compte sans compte du grand livre
/// rend une table vide.
///
/// Une seule lecture, avant la boucle, vaut pour tout le lot : une écriture que
/// le lot passe est rapprochée d'une transaction **de ce compte**, elle n'est
/// donc rattachable à aucune autre ([`LINKABLE_SETTLEMENTS`],
/// [`linkable_side`]). Sous les verrous nommés du compte **et** des comptes
/// bancaires des contreparties (#2378) ; lectures ordinaires.
pub async fn similar_entries_for_lot(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    bank_account_id: i64,
    transactions: &[BankTransaction],
    amount_tolerance: Decimal,
) -> Result<std::collections::HashMap<i64, Vec<i64>>, DbError> {
    let Some((ledger, currency)) = bank_ledger_of(conn, company_id, bank_account_id).await? else {
        return Ok(std::collections::HashMap::new());
    };
    Ok(count_already_booked_for_page(
        conn,
        company_id,
        bank_account_id,
        ledger,
        &currency,
        transactions,
        amount_tolerance,
    )
    .await?
    .into_iter()
    .filter(|(_, c)| !c.journal_entry_ids.is_empty())
    .map(|(id, c)| (id, c.journal_entry_ids))
    .collect())
}

/// #2370 — reste-t-il, parmi les écritures semblables du moment, une écriture
/// que la demande ne nomme pas ? Une différence d'ensembles : un identifiant de
/// `seen` inconnu, d'une autre société ou qui ne ressemble plus est sans effet.
pub fn has_unseen_entry(similar: &[i64], seen: &[i64]) -> bool {
    similar.iter().any(|id| !seen.contains(id))
}

/// #2370 — la garde des routes unitaires (`POST /reconciliation/manual`,
/// `/split`) : `t` est refusée s'il existe une écriture semblable que `seen` ne
/// nomme pas ([`similar_entries`], [`has_unseen_entry`]) —
/// `DbError::BankTransactionPossiblyBooked`, avec la liste **complète** du
/// moment, celles déjà vues comprises.
///
/// ⛔ **Sous les verrous nommés du compte et de tout compte bancaire lié à la
/// contrepartie** (#2378 : le geste qui passe au même instant l'autre côté du
/// virement attend, puis voit l'écriture), après la relecture de `t` et après
/// [`refuse_if_posted_by_provider`], qui prime parce que son refus ne se
/// confirme pas ; avant toute écriture. Lectures ordinaires : une écriture
/// passée au journal, ou un règlement saisi sur une fiche, ne prend pas ces
/// verrous, et peut encore naître entre cette lecture et le commit.
pub async fn refuse_if_possibly_booked(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    bank_ledger_account_id: i64,
    t: &BankTransaction,
    seen: &[i64],
    amount_tolerance: Decimal,
) -> Result<(), DbError> {
    let similar = similar_entries(
        conn,
        company_id,
        bank_ledger_account_id,
        t,
        amount_tolerance,
    )
    .await?;
    if has_unseen_entry(&similar, seen) {
        return Err(DbError::BankTransactionPossiblyBooked {
            bank_transaction_id: t.id,
            journal_entry_ids: similar,
        });
    }
    Ok(())
}

/// Le prologue commun des lectures par page ([`count_already_booked_for_page`],
/// [`posted_elsewhere_for_page`]) : toutes les transactions sont du compte
/// `bank_account_id` (`DbError::Invariant` sinon, nommant `caller`) ; celles
/// que la condition 1 admet ([`transaction_can_be_linked_to_entry`]) ; leurs
/// montants, triés et sans doublon.
fn linkable_page<'t>(
    caller: &str,
    bank_account_id: i64,
    ledger_currency: &str,
    transactions: &'t [BankTransaction],
) -> Result<(Vec<&'t BankTransaction>, Vec<Decimal>), DbError> {
    if let Some(t) = transactions
        .iter()
        .find(|t| t.bank_account_id != bank_account_id)
    {
        return Err(DbError::Invariant(format!(
            "{caller} : transaction {} d'un autre compte bancaire",
            t.id
        )));
    }
    let linkable: Vec<&BankTransaction> = transactions
        .iter()
        .filter(|t| transaction_can_be_linked_to_entry(t, ledger_currency))
        .collect();
    let mut amounts: Vec<Decimal> = linkable.iter().map(|t| t.amount).collect();
    amounts.sort();
    amounts.dedup();
    Ok((linkable, amounts))
}

/// Une écriture lue par [`page_entry_rows`] : son identifiant, son libellé,
/// son mouvement `M`, et les conditions évaluées en SQL.
#[derive(Debug, Clone)]
struct PageEntryRow {
    /// L'écriture.
    entry_id: i64,
    /// Sa date (le choix de la plus proche, comme le tri de [`entry_sql`]).
    entry_date: NaiveDate,
    /// Son libellé (le filtre par le nom de [`posted_elsewhere_for_page`]).
    description: String,
    /// `M`, son mouvement sur le compte du grand livre.
    movement: Decimal,
    /// La condition 4 de la liste ([`linkable_side`]).
    candidate: bool,
    /// [`HAS_LINK`] : déjà rapprochée d'une transaction.
    linked: bool,
    /// [`posted_elsewhere_side`] : rapprochée de l'autre côté (#1538).
    posted: bool,
    /// Rapprochée d'une transaction du compte bancaire **de la page** (#2302).
    own_linked: bool,
    /// [`PROVIDER_LINK`] : rapprochée d'une transaction d'un compte de
    /// prestataire (Story 74-2).
    provider_linked: bool,
}

/// Ce que l'appelant de [`page_entry_rows`] lit des écritures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PageUse {
    /// Toutes les conditions, toutes les écritures (les décomptes du « déjà
    /// comptabilisé », [`count_already_booked_for_page`]).
    All,
    /// L'écriture déjà passée ([`posted_elsewhere_for_page`]) : `posted` et
    /// `own_linked` seuls (les autres conditions valent faux), et les seules
    /// écritures `posted`, ou libres (`own_linked` faux).
    Posted,
}

/// Une ligne brute de [`page_entry_rows`] : les conditions y sont des entiers.
#[derive(sqlx::FromRow)]
struct PageEntrySqlRow {
    id: i64,
    entry_date: NaiveDate,
    description: String,
    movement: Decimal,
    candidate: i64,
    linked: i64,
    posted: i64,
    own_linked: i64,
    provider_linked: i64,
}

impl PageEntryRow {
    /// [`EntrySqlMode::PostedByProvider`], lu sur la ligne : candidate,
    /// rapprochée, et rapprochée d'un compte de prestataire (le mouvement est
    /// comparé par l'appelant).
    fn posted_by_provider(&self) -> bool {
        self.candidate && self.linked && self.provider_linked
    }
}

/// Les écritures dont `M` égale l'un des montants `amounts` (conditions 2, 3,
/// 5, 6), avec, en colonnes, la condition 4 de la liste ([`linkable_side`]),
/// le lien existant ([`HAS_LINK`]), le lien à l'autre côté
/// ([`posted_elsewhere_side`]) et le lien au compte de la page — la lecture par page, **un seul texte**, de
/// [`count_already_booked_for_page`] et de [`posted_elsewhere_for_page`].
/// `amounts` non vide. Lecture ordinaire, sans verrou.
///
/// `usage` ([`PageUse`]) : l'écriture déjà passée ([`PageUse::Posted`]) ne lit
/// que ses deux colonnes, et écarte **en SQL** les écritures qu'elle n'emploie
/// pas — l'acceptation d'un lot fait cette lecture une fois par proposition
/// (#2302). ⚠️ En `HAVING` : voir [`posted_elsewhere_side`].
///
/// ⚠️ `bt.bank_account_id + 0` dans `own_linked` est une précaution : la somme
/// cache la colonne à l'optimiseur, pour qu'il prenne l'index de
/// `matched_entry_id`. Sans elle ni le `HAVING`, la lecture a été mesurée dix
/// fois plus lente par moments. La cause n'est pas établie : au relevé du plan,
/// la lecture prend cet index avec ou sans la somme (fiche #2302, *Coût*).
async fn page_entry_rows<'e, E>(
    executor: E,
    company_id: i64,
    bank_account_id: i64,
    bank_ledger_account_id: i64,
    ledger_currency: &str,
    amounts: &[Decimal],
    usage: PageUse,
) -> Result<Vec<PageEntryRow>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let placeholders = vec!["?"; amounts.len()].join(", ");
    let (candidate, linked, provider_linked, having) = match usage {
        PageUse::All => (linkable_side(), HAS_LINK, PROVIDER_LINK, ""),
        PageUse::Posted => (
            "0".to_string(),
            "0",
            "0",
            "HAVING posted <> 0 OR own_linked = 0",
        ),
    };
    let sql = format!(
        "SELECT e.id, e.entry_date, e.description, m.movement, \
                CAST(({candidate}) AS SIGNED) AS candidate, \
                CAST({linked} AS SIGNED) AS linked, \
                CAST({} AS SIGNED) AS posted, \
                CAST(EXISTS (SELECT 1 FROM bank_transactions bt \
                              WHERE bt.matched_entry_id = e.id \
                                AND bt.bank_account_id + 0 = ?) AS SIGNED) AS own_linked, \
                CAST({provider_linked} AS SIGNED) AS provider_linked \
         {} \
         WHERE e.company_id = ? \
           AND m.movement IN ({placeholders}) \
           AND {ENTRY_NOT_REVERSED_NOR_SETTLEMENT} \
         {having} \
         ORDER BY e.id",
        posted_elsewhere_side(),
        entry_movements(MovementKind::of(ledger_currency)),
    );
    // Ordre des `?` dans le texte : condition 4, si elle est lue (compte
    // bancaire, devise,
    // devise — la devise des transactions de la page, celle du compte du grand
    // livre après la condition 1), le lien à l'autre côté (les trois mêmes),
    // le lien au compte de la page (compte bancaire), `entry_movements` (grand
    // livre), société, montants, condition 6 (compte bancaire).
    let mut q = sqlx::query_as::<_, PageEntrySqlRow>(sqlx::AssertSqlSafe(sql.as_str()));
    if usage == PageUse::All {
        q = q
            .bind(bank_account_id)
            .bind(ledger_currency)
            .bind(ledger_currency);
    }
    q = q
        .bind(bank_account_id)
        .bind(ledger_currency)
        .bind(ledger_currency)
        .bind(bank_account_id)
        .bind(bank_ledger_account_id)
        .bind(company_id);
    for amount in amounts {
        q = q.bind(*amount);
    }
    let rows = q
        .bind(bank_account_id)
        .fetch_all(executor)
        .await
        .map_err(map_db_error)?;
    Ok(rows
        .into_iter()
        .map(|r| PageEntryRow {
            entry_id: r.id,
            entry_date: r.entry_date,
            description: r.description,
            movement: r.movement,
            candidate: r.candidate != 0,
            linked: r.linked != 0,
            posted: r.posted != 0,
            own_linked: r.own_linked != 0,
            provider_linked: r.provider_linked != 0,
        })
        .collect())
}

/// Une écriture rapprochée de l'autre côté ([`posted_elsewhere_for_page`]) :
/// son identifiant et son libellé (le filtre par le nom de l'appelant).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostedEntry {
    pub journal_entry_id: i64,
    pub description: String,
}

/// Une écriture **libre** pour le compte bancaire de la page (#2302) : aucune
/// transaction de ce compte ne lui est rapprochée, et elle n'est pas non plus
/// rapprochée de l'autre côté ([`PostedEntry`]). Une écriture passée à la main,
/// pas encore rattachée, en est une ; l'appelant ne la retient que si son
/// libellé nomme la transaction et que son mouvement en égale le montant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreeEntry {
    pub journal_entry_id: i64,
    pub entry_date: NaiveDate,
    /// Son mouvement sur le compte du plan, signé, dans la devise du compte.
    pub movement: Decimal,
    pub description: String,
}

/// Les écritures qui peuvent déjà comptabiliser les transactions d'une page
/// ([`posted_elsewhere_for_page`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostedForPage {
    /// Par transaction, les écritures rapprochées de **l'autre côté**, dans
    /// l'ordre : jours d'écart croissants, puis identifiant. Une transaction
    /// qui n'en a aucune est absente.
    pub elsewhere: std::collections::HashMap<i64, Vec<PostedEntry>>,
    /// Les écritures libres, **une fois pour toute la page** (et non par
    /// transaction : 600 paiements et 600 ventes du même montant feraient
    /// 360 000 libellés), par identifiant croissant.
    pub free: Vec<FreeEntry>,
}

/// Les écritures **qui peuvent être l'écriture déjà passée** des transactions
/// `transactions` (toutes du compte bancaire `bank_account_id`,
/// `DbError::Invariant` sinon) : un mouvement égal au montant sur le compte du
/// plan `bank_ledger_account_id`, ni contre-passée ni contre-passation, hors
/// règlement, et soit rapprochée de l'autre côté ([`posted_elsewhere_side`],
/// #1538), soit libre ([`FreeEntry`], #2302) — **sans plafond** : un plafond
/// pourrait écarter celle qui nomme la transaction. Une lecture par compte,
/// comme [`count_already_booked_for_page`]. Une transaction que la condition 1
/// écarte ([`transaction_can_be_linked_to_entry`]) n'a rien.
///
/// Ce n'est qu'une présélection : deux transactions de même montant y trouvent
/// les mêmes écritures ; le filtre par le nom est fait par l'appelant
/// (`kesh_reconciliation::provider_review::first_naming_entry`), le même à la
/// revue d'un prestataire et à son acceptation. Lecture ordinaire, sans verrou,
/// générique sur l'exécuteur.
pub async fn posted_elsewhere_for_page<'e, E>(
    executor: E,
    company_id: i64,
    bank_account_id: i64,
    bank_ledger_account_id: i64,
    ledger_currency: &str,
    transactions: &[BankTransaction],
) -> Result<PostedForPage, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let (linkable, amounts) = linkable_page(
        "posted_elsewhere_for_page",
        bank_account_id,
        ledger_currency,
        transactions,
    )?;
    let mut out = PostedForPage::default();
    if linkable.is_empty() {
        return Ok(out);
    }
    let rows = page_entry_rows(
        executor,
        company_id,
        bank_account_id,
        bank_ledger_account_id,
        ledger_currency,
        &amounts,
        PageUse::Posted,
    )
    .await?;
    for t in linkable {
        let paid = payment_date(t);
        let mut found: Vec<&PageEntryRow> = rows
            .iter()
            .filter(|r| r.movement == t.amount && r.posted)
            .collect();
        if found.is_empty() {
            continue;
        }
        found.sort_by_key(|r| ((r.entry_date - paid).num_days().abs(), r.entry_id));
        out.elsewhere.insert(
            t.id,
            found
                .into_iter()
                .map(|r| PostedEntry {
                    journal_entry_id: r.entry_id,
                    description: r.description.clone(),
                })
                .collect(),
        );
    }
    out.free = rows
        .into_iter()
        .filter(|r| !r.posted && !r.own_linked)
        .map(|r| FreeEntry {
            journal_entry_id: r.entry_id,
            entry_date: r.entry_date,
            movement: r.movement,
            description: r.description,
        })
        .collect();
    Ok(out)
}

/// Story 110-4 (#1850) — la fenêtre du « montant identique déjà comptabilisé » :
/// cinq jours au plus entre les dates comptables (`booking_date`) de la
/// proposition et de la réception (décision de Guy du 2026-12-08, « 5 jours
/// par exemple »).
pub const SAME_AMOUNT_WINDOW_DAYS: i64 = 5;

/// Une proposition de prestataire qui **débite** un compte bancaire de Kesh, vue
/// par [`received_elsewhere_for_page`] : sa transaction (montant signé, devise,
/// date comptable) et le compte du plan `L` qu'elle débite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebitedProposal {
    /// La transaction proposée (celle du compte du prestataire).
    pub bank_transaction_id: i64,
    /// Sa date comptable (`booking_date`).
    pub booking_date: NaiveDate,
    /// Son montant signé (négatif : la proposition débite).
    pub amount: Decimal,
    /// Sa devise.
    pub currency: String,
    /// Le compte du plan que la proposition débite.
    pub ledger_account_id: i64,
}

/// La réception déjà comptabilisée qu'a trouvée [`received_elsewhere_for_page`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceivedElsewhere {
    /// La transaction reçue.
    pub bank_transaction_id: i64,
    /// L'écriture qui la comptabilise.
    pub journal_entry_id: i64,
    /// Le numéro de cette écriture (séquentiel par exercice).
    pub entry_number: i64,
    /// La date comptable de la réception.
    pub booking_date: NaiveDate,
    /// Le compte bancaire de la réception.
    pub bank_account_id: i64,
    /// Le libellé de ce compte ([`super::bank_accounts::account_label`]).
    pub bank_account_label: String,
    /// Le montant reçu (positif).
    pub amount: Decimal,
}

/// Story 110-4 (#1850) — pour chaque proposition de `proposals` (toutes d'un
/// même compte bancaire `bank_account_id`, qui **débitent** : montant négatif),
/// **la première réception déjà comptabilisée** : une transaction `R` qui
///
/// - (a) est sur **un autre compte bancaire** de la société dont le compte du
///   plan est celui que débite la proposition ;
/// - (b) a pour montant `-t.amount`, dans la même devise ;
/// - (c) a une date comptable à [`SAME_AMOUNT_WINDOW_DAYS`] jours au plus de
///   celle de `t` ;
/// - (d) est rapprochée d'une écriture **vivante** (ni contre-passée, ni
///   contre-passation) ;
/// - (e) est **la seule transaction liée à cette écriture** (exclut l'écriture
///   d'un virement rapprochée des deux côtés).
///
/// « Première » : la date la plus proche, puis l'identifiant le plus petit.
/// Aucune exclusion de règlement : une réception qui a réglé une facture
/// compte. **Deux lectures par appel** (les autres comptes bancaires du compte
/// du plan, puis leurs transactions dans la fenêtre de dates ; un appel par
/// compte bancaire de la revue), ordinaires, sans verrou, filtrées par
/// `company_id` sur les trois tables ; sur la connexion de l'appelant (la revue
/// la fait dans sa transaction de lecture, à côté de
/// [`posted_elsewhere_for_page`]). Une proposition sans réception est absente
/// de la table.
///
/// Angle mort assumé : la requête de la lecture 2 porte un `?` par montant
/// distinct de la page ; au-delà de 65 535 paramètres d'une requête préparée,
/// elle échouerait ; cas rare d'une revue de plusieurs dizaines de milliers de
/// montants, non codé.
pub async fn received_elsewhere_for_page(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    bank_account_id: i64,
    proposals: &[DebitedProposal],
) -> Result<std::collections::HashMap<i64, ReceivedElsewhere>, DbError> {
    let mut out = std::collections::HashMap::new();
    // Une proposition qui ne débite pas n'a pas de réception à chercher.
    let debiting: Vec<&DebitedProposal> = proposals
        .iter()
        .filter(|p| p.amount < Decimal::ZERO)
        .collect();
    let (Some(first), Some(last)) = (
        debiting.iter().map(|p| p.booking_date).min(),
        debiting.iter().map(|p| p.booking_date).max(),
    ) else {
        return Ok(out);
    };
    let window = chrono::TimeDelta::days(SAME_AMOUNT_WINDOW_DAYS);
    let mut ledgers: Vec<i64> = debiting.iter().map(|p| p.ledger_account_id).collect();
    ledgers.sort_unstable();
    ledgers.dedup();
    let mut amounts: Vec<Decimal> = debiting.iter().map(|p| -p.amount).collect();
    amounts.sort_unstable();
    amounts.dedup();
    // 1 — les **autres** comptes bancaires de la société dont le compte du plan
    // est l'un de ceux que les propositions débitent. Deux lectures, non une
    // jointure : avec `r.bank_account_id <> ?` ou une jointure sur le compte, la
    // date n'arrête plus le parcours de l'index
    // `(company_id, bank_account_id, booking_date)` et la lecture suit tout
    // l'historique de la société (revue P1, M3) ; avec une liste d'identifiants
    // constants, c'est un parcours par plages de dates.
    let sql_accounts = format!(
        "SELECT id, journal_account_id, bank_name, description FROM bank_accounts \
         WHERE company_id = ? AND id <> ? AND journal_account_id IN ({})",
        vec!["?"; ledgers.len()].join(", "),
    );
    let mut qa = sqlx::query_as::<_, (i64, i64, String, Option<String>)>(sqlx::AssertSqlSafe(
        sql_accounts.as_str(),
    ))
    .bind(company_id)
    .bind(bank_account_id);
    for l in &ledgers {
        qa = qa.bind(*l);
    }
    let accounts = qa.fetch_all(&mut *conn).await.map_err(map_db_error)?;
    if accounts.is_empty() {
        return Ok(out);
    }
    // 2 — leurs transactions rapprochées, dans la fenêtre de dates. La société
    // est filtrée sur la transaction (`?`) et l'écriture (par égalité avec la
    // transaction) ; les comptes l'ont été à la lecture 1. La réception est
    // rapprochée d'une écriture **vivante** (ni contre-passée, ni
    // contre-passation) qui ne porte **que** elle (aucune autre transaction
    // liée). Aucune exclusion de règlement.
    let sql = format!(
        "SELECT r.id, r.bank_account_id, r.booking_date, r.amount, r.currency, \
                e.id, e.entry_number \
         FROM bank_transactions r \
         JOIN journal_entries e ON e.id = r.matched_entry_id AND e.company_id = r.company_id \
         WHERE r.company_id = ? \
           AND r.bank_account_id IN ({}) \
           AND r.booking_date BETWEEN ? AND ? \
           AND r.amount IN ({}) \
           AND e.reverses_entry_id IS NULL \
           AND NOT EXISTS (SELECT 1 FROM journal_entries x WHERE x.reverses_entry_id = e.id) \
           AND (SELECT COUNT(*) FROM bank_transactions o \
                 WHERE o.company_id = r.company_id AND o.matched_entry_id = e.id) = 1 \
         ORDER BY r.id",
        vec!["?"; accounts.len()].join(", "),
        vec!["?"; amounts.len()].join(", "),
    );
    let mut q = sqlx::query_as::<_, (i64, i64, NaiveDate, Decimal, String, i64, i64)>(
        sqlx::AssertSqlSafe(sql.as_str()),
    )
    .bind(company_id);
    for a in &accounts {
        q = q.bind(a.0);
    }
    q = q.bind(first - window).bind(last + window);
    for a in &amounts {
        q = q.bind(*a);
    }
    let rows = q.fetch_all(&mut *conn).await.map_err(map_db_error)?;
    let ledger_of: std::collections::HashMap<i64, i64> =
        accounts.iter().map(|a| (a.0, a.1)).collect();
    for p in debiting {
        // La première : la date comptable la plus proche, puis l'identifiant.
        let best = rows
            .iter()
            .filter(|r| {
                ledger_of.get(&r.1) == Some(&p.ledger_account_id)
                    && r.3 == -p.amount
                    && r.4 == p.currency
                    && (r.2 - p.booking_date).num_days().abs() <= SAME_AMOUNT_WINDOW_DAYS
            })
            .min_by_key(|r| ((r.2 - p.booking_date).num_days().abs(), r.0));
        if let Some(r) = best {
            // Inatteignable : le filtre ci-dessus a retenu `r` par `ledger_of`,
            // donc son compte est dans `accounts`. Un repli muet cacherait une
            // rupture de cette prémisse : on la journalise et on saute la ligne.
            let Some(account) = accounts.iter().find(|a| a.0 == r.1) else {
                tracing::warn!(
                    bank_account_id = r.1,
                    bank_transaction_id = r.0,
                    "montant identique : compte de la réception absent de la lecture 1"
                );
                continue;
            };
            out.insert(
                p.bank_transaction_id,
                ReceivedElsewhere {
                    bank_transaction_id: r.0,
                    journal_entry_id: r.5,
                    entry_number: r.6,
                    booking_date: r.2,
                    bank_account_id: r.1,
                    bank_account_label: super::bank_accounts::account_label(
                        &account.2,
                        account.3.as_deref(),
                    ),
                    amount: r.3,
                },
            );
        }
    }
    Ok(out)
}

/// Ce qu'on demande à [`link_entry_in_tx`].
#[derive(Debug, Clone, Copy)]
pub struct LinkEntryRequest<'a> {
    pub company_id: i64,
    /// Le compte bancaire de la transaction, lu au pré-vol.
    pub bank_account_id: i64,
    pub bank_transaction_id: i64,
    /// L'écriture désignée par le corps de la requête — candidate ou non.
    pub journal_entry_id: i64,
    /// Le compte du grand livre lié au compte bancaire, lu au pré-vol.
    pub bank_ledger_account_id: i64,
    /// Sa devise ([`bank_ledger_currency`], [`BASE_CURRENCY`] pour un compte
    /// sans devise), lue au pré-vol avec lui, sur le pool — jamais dans le
    /// geste, qui ne prend pas `accounts` (Story 38-11c1, AC-1).
    pub bank_ledger_currency: &'a str,
    pub user_id: i64,
    pub actor_api_key_id: Option<i64>,
}

/// Ce qu'a produit un rattachement à une écriture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryLinked {
    pub journal_entry_id: i64,
}

/// Verrouille (`FOR UPDATE`) les écritures `journal_entry_ids` de la société,
/// **une à une par identifiant croissant**, par clé primaire — la requête de
/// l'étape 4.2 de [`link_entry_in_tx`], rien d'autre : aucun verrou
/// d'intervalle sur un index secondaire (une écriture absente pose, comme à
/// l'étape 4.2, le seul verrou d'intervalle de la clé primaire). Rend les
/// identifiants trouvés. Le filtre `company_id` ne limite pas le verrou : la
/// ligne d'une autre société est verrouillée par sa clé primaire avant d'être
/// écartée (attente d'un commit, aucune fuite) ; l'appelant du lot ne passe que
/// des identifiants déjà reconnus de la société ([`super::provider_review::existing_entry_ids`]),
/// un absent ne posant ainsi aucun verrou d'intervalle.
///
/// ⛔ **À appeler avant la première lecture ordinaire de la transaction**
/// (voir le corollaire de [`link_entry_in_tx`]) : c'est ce qui fait naître la
/// vue **après** l'attente des contre-passations, modifications, suppressions
/// et rattachements concurrents de ces écritures, qui prennent tous `je`
/// `FOR UPDATE` en premier acte. Ordre des verrous : `je` (ici, croissants)
/// **puis** `t` (étape 4.1, sous le verrou nommé du compte de `t`, que
/// l'appelant tient déjà) : l'inverse de l'ordre du geste seul, sans cycle —
/// un geste qui tiendrait `t` en attendant `je` devrait tenir le verrou nommé
/// de son compte, que l'appelant tient (absence de cycle, ci-dessous).
pub async fn lock_entries_for_update(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    journal_entry_ids: &[i64],
) -> Result<Vec<i64>, DbError> {
    let mut ids = journal_entry_ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    let mut found = Vec::with_capacity(ids.len());
    for id in ids {
        let je: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM journal_entries WHERE id = ? AND company_id = ? FOR UPDATE",
        )
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?;
        found.extend(je);
    }
    Ok(found)
}

/// Les comptes bancaires de la société liés au compte du grand livre d'une
/// ligne de l'écriture `journal_entry_id`, clos et archivés compris, triés par
/// identifiant : ceux dont le rattachement prend le verrou nommé, en plus de
/// celui de la transaction. Plusieurs comptes bancaires peuvent partager un
/// compte du grand livre : tous sont rendus. Vide si l'écriture est absente ou
/// d'une autre société. Deux lectures ordinaires.
///
/// ⛔ Dans la transaction du rattachement, **jamais avant**
/// [`link_entry_in_tx`] (voir son corollaire).
pub async fn bank_accounts_of_entry(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    journal_entry_id: i64,
) -> Result<Vec<i64>, DbError> {
    let ledgers: Vec<i64> = sqlx::query_scalar(
        "SELECT DISTINCT jel.account_id FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE je.id = ? AND je.company_id = ?",
    )
    .bind(journal_entry_id)
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    super::provider_review::bank_accounts_on_ledgers(conn, company_id, &ledgers).await
}

/// Rattache la transaction à l'écriture désignée, **dans une transaction
/// fournie**, sous les verrous nommés que tient l'appelant
/// (`with_account_locks_past_commit`) : celui du compte de la transaction et,
/// pour la route `…/link-entry`, ceux des comptes bancaires de l'écriture
/// ([`bank_accounts_of_entry`]). Sans `BEGIN` ni `COMMIT`.
///
/// # Ordre des verrous (lock-order), imposé
///
/// verrous nommés (appelant, identifiants croissants) → `bank_transactions`
/// (`t`) → `journal_entries` (`je`) : **deux verrous de ligne par clé primaire, rien d'autre** ; puis la
/// première lecture ordinaire, `bank_accounts::ensure_open_in_tx`, qui fait
/// naître la vue — **après** le dernier verrou. L'étape 4.2 verrouille
/// l'écriture **désignée par le corps**, candidate ou non : le refus
/// `NotLinkable` des conditions 2 à 6 ne vient qu'en 4.4. Le geste ne prend
/// **jamais** `invoice_settlements`, `supplier_invoices`, `invoices`,
/// `bank_accounts` ni `fiscal_years` : il n'écrit rien au journal.
///
/// ⛔ **Aucune lecture verrouillante sur `matched_entry_id`** : sur cet index
/// secondaire non unique, un `FOR UPDATE` qui ne trouve rien pose un verrou
/// d'intervalle ; deux rattachements simultanés sur deux comptes dont les
/// écritures tombent dans le même intervalle s'interbloqueraient à l'`UPDATE`
/// (raison reprise de [`link_in_tx`]).
///
/// # Qui sérialise : le verrou de ligne de `je`
///
/// - les verrous nommés assurent une **exclusion mutuelle entre les gestes qui
///   tiennent un même compte** : `with_account_locks_past_commit` les rend
///   juste **après** le commit de la route ;
/// - deux rattachements de la même écriture par la route — du même compte, des
///   deux côtés d'un virement, ou de deux comptes bancaires partageant le
///   compte du grand livre (fiche, AC-2.12) — se croisent d'abord sur ces
///   verrous nommés. La ligne de `je` reste la garde, celle qui ne dépend pas
///   des liens des comptes bancaires : un second rattachement attend à
///   l'étape 4.2 que le premier **commite** ; sa vue naît après l'attente, à
///   l'étape 4.3 ; l'étape 4.4 voit donc le `matched_entry_id` commité par le premier : refus,
///   rien d'écrit. Le rattachement à un règlement ([`link_in_tx`]) prend lui
///   aussi `je` `FOR UPDATE` avant sa première lecture ordinaire : même
///   sérialisation ;
/// - une contre-passation, une modification ou une suppression de l'écriture
///   (`journal_entries::reverse_in_tx_inner`, `update_in_tx`, `delete_in_tx`)
///   prend `je` `FOR UPDATE` **en premier acte**, puis lit `bank_transactions`
///   sans verrou (`reversal_blockers` → `document_owners`, ou la garde
///   d'écriture) : elle attend le rattachement et voit son lien
///   (`MATCHED_BANK_TRANSACTION`), ou le rattachement l'attend et voit la
///   contre-passation (condition 5) ;
/// - ⚠️ `SELECT GET_LOCK` ne fait pas naître la vue, et les lectures du
///   pré-vol se font sur le pool : **raisonné sur le code et la documentation
///   d'InnoDB** ; l'entrelacement est forcé par le test T-race-3
///   (`reconciliation_link_entry_e2e.rs`) ;
/// - corollaire : **toute** lecture ordinaire déplacée avant l'étape 4.2
///   rouvre le double rattachement (mutation M10) — et, plus largement, toute
///   écriture contre-passée, modifiée ou rattachée par une transaction commitée
///   entre cette lecture et le verrou de `je` resterait invisible à
///   l'étape 4.4. Un appelant qui fait des lectures ordinaires **avant** ce
///   geste dans la même transaction (le lot de l'acceptation d'un prestataire,
///   Story 38-11c2, `routes::provider_accept`) prend donc `je` `FOR UPDATE`
///   **avant sa première lecture ordinaire** ([`lock_entries_for_update`]) :
///   la vue naît après l'attente, et l'étape 4.2 reprend un verrou déjà tenu
///   (revue P1 de la 38-11c2, H1 ; test d'entrelacement
///   `rattachement_d_une_vente_contre_passee_pendant_l_attente`,
///   `paypal_reconciliation_e2e.rs`).
///
/// # L'absence de cycle `t → je` (fiche v017-3a, AC-3 (b))
///
/// Ce geste prend `t` puis `je`. Un cycle exigerait un geste qui tienne `je`
/// puis attende `t`. Ceux qui créent une écriture **puis** mettent à jour une
/// transaction (les quatre acceptations du lot, le rapprochement et
/// l'éclatement manuels), et le lot qui lettre une facture avant la
/// transaction suivante, tiennent tous le **verrou nommé du compte de la
/// transaction qu'ils écrivent**, pris avant : ils s'excluent avec ce geste sur
/// le même compte, et n'écrivent aucune transaction d'un autre compte — sauf
/// l'acceptation d'un prestataire (Story 38-11c2, `routes::provider_accept`),
/// qui écrit des transactions de **plusieurs** comptes bancaires (les deux
/// moitiés d'une conversion) : elle tient alors le verrou nommé de **chacun**
/// (`with_account_locks_past_commit`, pris avant toute écriture), si bien qu'elle s'exclut
/// avec ce geste sur chacun des comptes qu'elle écrit. Elle prend aussi `je`
/// **avant** `t` ([`lock_entries_for_update`], au début de son lot) : sans
/// cycle pour la même raison — tout geste de rapprochement qui tient une
/// transaction `t` d'un de ses comptes tient le verrou nommé de ce compte,
/// qu'elle tient ; et les gestes sans verrou nommé (routes du journal,
/// suppression d'un import) ne tiennent jamais `t` en attendant `je` ni ne le
/// prennent après `je` (les routes du journal ne verrouillent pas `t`, la
/// suppression d'un import ne lit pas `journal_entries`). La suppression d'une écriture fait poser à
/// InnoDB, au titre de la clé étrangère `ON DELETE SET NULL` de
/// `matched_entry_id`, un verrou d'**intervalle** sur l'index qu'elle parcourt
/// (sans ligne trouvée : sa garde a refusé une écriture rapprochée) ; il
/// n'attend jamais, mais il peut **bloquer** l'`UPDATE` de l'étape 5
/// (insertion dans l'index secondaire) : le rattachement attend alors la fin de
/// la suppression, la suppression n'attend rien. Non prouvé par un test,
/// comme C-29-8-25.
///
/// # Étapes
///
/// 4.1 `t` `FOR UPDATE` → absente : [`LinkRefusal::NotFound`] ; rapprochée :
/// [`LinkRefusal::NotPending`] ; condition 1 fausse :
/// [`LinkRefusal::NotLinkable`] (avant toute lecture de l'écriture). 4.2 `je`
/// `FOR UPDATE` → absente ou d'une autre société : `NotFound`. 4.3
/// `ensure_open_in_tx` → `DbError::BankAccountClosed`. 4.4 la requête de la
/// règle restreinte à `e.id` → absente : `NotLinkable`. 5 `UPDATE` gardé
/// (`DbError::OptimisticLockConflict` si aucune ligne). 6 trace
/// `reconciliation.entry_linked`.
pub async fn link_entry_in_tx(
    tx: &mut Transaction<'_, MySql>,
    req: LinkEntryRequest<'_>,
) -> Result<Result<EntryLinked, LinkRefusal>, DbError> {
    // 4.1 — la transaction, verrouillée.
    let Some(t) = find_by_id_for_account_for_update(
        &mut **tx,
        req.company_id,
        req.bank_account_id,
        req.bank_transaction_id,
    )
    .await?
    else {
        return Ok(Err(LinkRefusal::NotFound));
    };
    if is_reconciled(t.status.as_str(), t.matched_entry_id) {
        return Ok(Err(LinkRefusal::NotPending));
    }
    if !transaction_can_be_linked_to_entry(&t, req.bank_ledger_currency) {
        return Ok(Err(LinkRefusal::NotLinkable));
    }

    // 4.2 — l'écriture désignée, verrouillée (candidate ou non).
    let je: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM journal_entries WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .bind(req.journal_entry_id)
    .bind(req.company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if je.is_none() {
        return Ok(Err(LinkRefusal::NotFound));
    }

    // 4.3 — garde non verrouillante, première lecture ordinaire : APRÈS le
    // dernier verrou (règle de placement de `ensure_open_in_tx`).
    super::bank_accounts::ensure_open_in_tx(tx, req.company_id, t.bank_account_id).await?;

    // 4.4 — la règle, restreinte à cette écriture.
    let candidate = query_entry_candidates(
        &mut **tx,
        req.company_id,
        &t,
        req.bank_ledger_account_id,
        req.bank_ledger_currency,
        Some(req.journal_entry_id),
    )
    .await?
    .into_iter()
    .next();
    let Some(candidate) = candidate else {
        return Ok(Err(LinkRefusal::NotLinkable));
    };

    // 5 — le lien. Les gardes `status` et `matched_entry_id IS NULL` sont des
    // défenses en profondeur : l'étape 4.1 a lu et refusé ces états sous le
    // verrou de la même ligne, tenu jusqu'au commit.
    let result = sqlx::query(
        "UPDATE bank_transactions \
         SET status = 'reconciled', matched_entry_id = ?, auto_match_rejected_at = NULL, \
             updated_at = NOW(3), version = version + 1 \
         WHERE id = ? AND company_id = ? AND status = 'pending' AND matched_entry_id IS NULL",
    )
    .bind(candidate.journal_entry_id)
    .bind(req.bank_transaction_id)
    .bind(req.company_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if result.rows_affected() != 1 {
        return Err(DbError::OptimisticLockConflict);
    }

    // 6 — la trace, dans la même transaction.
    let mut amount = t.amount;
    amount.rescale(2);
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::for_actor(
            req.user_id,
            req.actor_api_key_id,
            "reconciliation.entry_linked",
            "bank_transaction",
            req.bank_transaction_id,
            Some(serde_json::json!({
                "bank_transaction_id": req.bank_transaction_id,
                "journal_entry_id": candidate.journal_entry_id,
                "entry_number": candidate.entry_number,
                "fiscal_year_id": candidate.fiscal_year_id,
                "amount": amount.to_string(),
                "was_previously_rejected": t.auto_match_rejected_at.is_some(),
            })),
        ),
    )
    .await?;

    Ok(Ok(EntryLinked {
        journal_entry_id: candidate.journal_entry_id,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::bank_transaction::BankTransactionStatus;
    use std::str::FromStr;

    fn tx(amount: &str, currency: &str) -> BankTransaction {
        let now = chrono::Utc::now().naive_utc();
        BankTransaction {
            id: 1,
            company_id: 1,
            import_id: 1,
            bank_account_id: 1,
            booking_date: NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(),
            value_date: None,
            amount: Decimal::from_str(amount).unwrap(),
            currency: currency.into(),
            reference: None,
            details: String::new(),
            end_to_end_id: None,
            transaction_id: None,
            counterparty_iban: None,
            counterparty_name: None,
            status: BankTransactionStatus::Pending,
            matched_entry_id: None,
            auto_match_rejected_at: None,
            version: 1,
            created_at: now,
            updated_at: now,
            counterparty_email: None,
            provider_type: None,
        }
    }

    /// Condition 1 : un crédit en CHF, et rien d'autre (tue M6).
    #[test]
    fn transaction_can_be_linked_is_a_chf_credit() {
        assert!(transaction_can_be_linked(&tx("0.01", "CHF")));
        assert!(transaction_can_be_linked(&tx("108.10", "CHF")));
        assert!(!transaction_can_be_linked(&tx("0.00", "CHF")));
        assert!(!transaction_can_be_linked(&tx("-0.00", "CHF")));
        assert!(!transaction_can_be_linked(&tx("-108.10", "CHF")));
        assert!(!transaction_can_be_linked(&tx("108.10", "EUR")));
    }

    /// La requête restreinte et la liste ne diffèrent que par `s.id` : un seul
    /// texte pour les conditions 2 à 4 (C-29-8-9).
    #[test]
    fn the_restricted_query_is_the_list_query_plus_the_settlement() {
        let all = candidates_sql(false);
        let one = candidates_sql(true);
        assert_eq!(one.replace(" AND s.id = ?", ""), all);
        assert!(!all.contains("FOR UPDATE"), "lecture ordinaire (C-29-8-17)");
    }

    /// Story v017-3a, condition 1 : une transaction en CHF de montant non nul,
    /// crédit **ou débit** — `-0.00` compris comme nul (tue M8, M27). Story
    /// 38-11c1 : sur un compte CHF (devise du compte en second argument).
    #[test]
    fn transaction_can_be_linked_to_entry_is_a_non_zero_chf_amount() {
        let chf = BASE_CURRENCY;
        assert!(transaction_can_be_linked_to_entry(&tx("0.01", "CHF"), chf));
        assert!(transaction_can_be_linked_to_entry(
            &tx("-250.00", "CHF"),
            chf
        ));
        assert!(transaction_can_be_linked_to_entry(&tx("-0.01", "CHF"), chf));
        assert!(!transaction_can_be_linked_to_entry(&tx("0.00", "CHF"), chf));
        assert!(!transaction_can_be_linked_to_entry(
            &tx("-0.00", "CHF"),
            chf
        ));
        assert!(!transaction_can_be_linked_to_entry(
            &tx("-250.00", "EUR"),
            chf
        ));
        assert!(!transaction_can_be_linked_to_entry(
            &tx("250.00", "EUR"),
            chf
        ));
    }

    /// Story 38-11c1 (AC-1) : la condition 1 compare la devise de la
    /// transaction à celle du compte du grand livre — `EUR` sur compte EUR
    /// vrai, `EUR` sur compte CHF faux, `USD` sur compte EUR faux ; le montant
    /// nul reste refusé.
    #[test]
    fn transaction_can_be_linked_to_entry_follows_the_ledger_currency() {
        assert!(transaction_can_be_linked_to_entry(
            &tx("95.00", "EUR"),
            "EUR"
        ));
        assert!(transaction_can_be_linked_to_entry(
            &tx("-95.00", "EUR"),
            "EUR"
        ));
        assert!(!transaction_can_be_linked_to_entry(
            &tx("95.00", "EUR"),
            BASE_CURRENCY
        ));
        assert!(!transaction_can_be_linked_to_entry(
            &tx("95.00", "USD"),
            "EUR"
        ));
        assert!(!transaction_can_be_linked_to_entry(
            &tx("95.00", "CHF"),
            "EUR"
        ));
        assert!(!transaction_can_be_linked_to_entry(
            &tx("-0.00", "EUR"),
            "EUR"
        ));
    }

    /// Story 38-11c1 (AC-1) : le mouvement d'un compte CHF garde le texte
    /// d'avant ; celui d'un compte en devise somme les montants en devise, du
    /// signe de leur côté. Le filtre du compte reste dans les deux.
    #[test]
    fn the_movement_is_counted_in_the_ledger_currency() {
        let chf = entry_movements(MovementKind::Chf);
        let foreign = entry_movements(MovementKind::Foreign);
        assert!(chf.contains("SUM(l.debit) - SUM(l.credit) AS movement"));
        assert!(!chf.contains("amount_currency"));
        assert!(foreign.contains(
            "SUM(CASE WHEN l.debit > 0 THEN l.amount_currency ELSE -l.amount_currency END) AS movement"
        ));
        for m in [&chf, &foreign] {
            assert!(m.contains("WHERE l.account_id = ?"));
            assert_eq!(m.matches('?').count(), 1, "un paramètre : le compte");
        }
        assert_eq!(chf.replace(CHF_MOVEMENT_SUM, FOREIGN_MOVEMENT_SUM), foreign);
        assert_eq!(MovementKind::of(BASE_CURRENCY), MovementKind::Chf);
        assert_eq!(MovementKind::of("EUR"), MovementKind::Foreign);
    }

    /// Story v017-3a (AC-1) : la requête restreinte du geste est la requête de
    /// la liste plus `AND e.id = ?`, sans verrou — un seul texte pour les
    /// conditions 2 à 6.
    #[test]
    fn the_restricted_entry_query_is_the_list_query_plus_the_entry() {
        for kind in [MovementKind::Chf, MovementKind::Foreign] {
            let all = entry_sql(EntrySqlMode::List, kind);
            let one = entry_sql(EntrySqlMode::One(7), kind);
            assert_eq!(one.replace(" AND e.id = ?", ""), all);
            assert_ne!(one, all);
            assert!(!all.contains("FOR UPDATE"), "lecture ordinaire");
            assert!(!one.contains("FOR UPDATE"), "lecture ordinaire");
            assert!(all.contains(&entry_movements(kind)), "{kind:?}");
        }
    }

    /// Story 74-2 (#1596, D2) : la requête de la garde est le **même** texte que
    /// celle du second côté ([`EntrySqlMode::MatchedElsewhere`]), plus le seul
    /// prédicat [`PROVIDER_LINK`] — `providerPostedCount > 0` si et seulement si
    /// la garde refuse.
    #[test]
    fn the_posted_by_provider_query_is_the_matched_elsewhere_query_plus_the_provider_link() {
        for kind in [MovementKind::Chf, MovementKind::Foreign] {
            let elsewhere = entry_sql(EntrySqlMode::MatchedElsewhere, kind);
            let provider = entry_sql(EntrySqlMode::PostedByProvider, kind);
            assert!(!elsewhere.contains(PROVIDER_LINK));
            assert_eq!(
                provider.replace(&format!(" AND {PROVIDER_LINK}"), ""),
                elsewhere
            );
            assert!(!provider.contains("FOR UPDATE"), "lecture ordinaire");
        }
    }

    /// Story 34-4 (#828, AC-2), redéfinie par la Story 34-11b (#972, AC-10) :
    /// la requête du second côté est le **même** texte que la liste des
    /// candidates, plus le seul prédicat [`HAS_LINK`] — une partie de la liste,
    /// un mode du constructeur, non une copie.
    #[test]
    fn the_matched_elsewhere_query_is_the_list_query_plus_the_link() {
        for kind in [MovementKind::Chf, MovementKind::Foreign] {
            let list = entry_sql(EntrySqlMode::List, kind);
            let elsewhere = entry_sql(EntrySqlMode::MatchedElsewhere, kind);
            let side = linkable_side();
            assert_eq!(list.matches(side.as_str()).count(), 1);
            assert_eq!(elsewhere.matches(side.as_str()).count(), 1);
            assert!(!list.contains(HAS_LINK));
            assert_eq!(elsewhere.replace(&format!(" AND {HAS_LINK}"), ""), list);
            assert!(!elsewhere.contains("FOR UPDATE"), "lecture ordinaire");
        }
    }

    /// Story 34-11b (#972, AC-1) : la condition 4 et l'autre côté de
    /// l'annulation dérivent du **même** prédicat (C-e341-35) — un autre compte
    /// bancaire, un montant opposé —, sans aucun lien de compte à un grand livre.
    #[test]
    fn the_linkable_side_and_the_cancel_side_share_one_predicate() {
        let side = linkable_side();
        assert!(side.contains(&other_side_predicate("m.movement")));
        assert!(side.contains("bt.bank_account_id <> ?"));
        assert!(side.contains("bt.amount = -(m.movement)"));
        // Le plafond : défense en profondeur, mutation M2b équivalente (revue P1, E1-4).
        assert!(side.contains("<= 1"), "au plus une transaction déjà liée");
        assert!(!side.contains("journal_account_id"));
        let cancel = other_side_predicate("?");
        // Story 38-11c1 (AC-1b) : le texte commence par le compte, puis les
        // deux branches (auparavant `bt.amount = -(?)` seul).
        assert!(cancel.starts_with("(bt.bank_account_id <> ? "));
        // Revue P1 (E1-3) : jamais une écriture de règlement.
        assert!(cancel.contains("FROM invoice_settlements s2"));
        assert!(cancel.contains("FROM supplier_invoices si2"));
        assert_eq!(
            cancel.matches('?').count(),
            5,
            "cinq paramètres : compte, devise, montant, devise, montant (38-11c1)"
        );
    }

    /// Story 38-11c1 (AC-1b) : l'autre côté à **deux branches** — même devise
    /// et montant opposé, ou autre devise et signe opposé —, dans cet ordre de
    /// paramètres (entrelacés), sans `bt.currency = ?` isolé, et une seule
    /// occurrence de chaque exclusion de règlement.
    #[test]
    fn the_other_side_has_two_branches() {
        let p = other_side_predicate("M");
        let normal = p.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            normal.contains(
                "(bt.bank_account_id <> ? AND ((bt.currency = ? AND bt.amount = -(M)) \
                 OR (bt.currency <> ? AND SIGN(bt.amount) = -SIGN(M))) AND NOT EXISTS"
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .as_str()
            ),
            "{normal}"
        );
        assert_eq!(p.matches("bt.currency = ?").count(), 1);
        assert_eq!(p.matches("bt.currency <> ?").count(), 1);
        assert_eq!(p.matches("FROM invoice_settlements s2").count(), 1);
        assert_eq!(p.matches("FROM supplier_invoices si2").count(), 1);
        assert_eq!(p.matches("NOT EXISTS").count(), 2);
        // Ordre : compte, devise, (M), devise, (M).
        let cancel = other_side_predicate("?");
        let ordre: Vec<&str> = [
            "bt.bank_account_id <> ?",
            "bt.currency = ?",
            "bt.amount = -(?)",
            "bt.currency <> ?",
            "-SIGN(?)",
        ]
        .into_iter()
        .collect();
        let positions: Vec<usize> = ordre.iter().map(|m| cancel.find(m).unwrap()).collect();
        assert!(positions.windows(2).all(|w| w[0] < w[1]), "{positions:?}");
    }

    /// Les critères `colonne = membre` du `WHERE` d'une requête à un seul
    /// `WHERE` et des critères joints par `AND` (#1043) : blancs normalisés,
    /// texte après `WHERE` découpé sur ` AND `.
    fn criteres_where(sql: &str) -> Vec<(String, String)> {
        let normalise = sql.split_whitespace().collect::<Vec<_>>().join(" ");
        let (_, apres) = normalise
            .split_once(" WHERE ")
            .expect("la requête a un WHERE");
        apres
            .split(" AND ")
            .map(|critere| {
                let (colonne, membre) = critere
                    .split_once(" = ")
                    .unwrap_or_else(|| panic!("critère sans `=` : {critere}"));
                (colonne.trim().to_string(), membre.trim().to_string())
            })
            .collect()
    }

    /// Les critères du classement fournisseur que `predicat` ne reprend pas
    /// sous `si2.<colonne>`, membre droit transposé : un `?` lié à la société
    /// ou à l'écriture devient `bt.company_id` ou `bt.matched_entry_id`, un
    /// littéral reste identique. Un `?` d'une autre colonne n'a pas de
    /// transposition connue : il compte comme non couvert.
    fn criteres_non_couverts(classement: &str, predicat: &str) -> Vec<(String, String)> {
        let predicat = predicat.split_whitespace().collect::<Vec<_>>().join(" ");
        criteres_where(classement)
            .into_iter()
            .filter(|(colonne, membre)| {
                let transpose = match (colonne.as_str(), membre.as_str()) {
                    ("company_id", "?") => Some("bt.company_id"),
                    ("settlement_journal_entry_id", "?") => Some("bt.matched_entry_id"),
                    (_, "?") => None,
                    (_, litteral) => Some(litteral),
                };
                !transpose.is_some_and(|m| predicat.contains(&format!("si2.{colonne} = {m}")))
            })
            .collect()
    }

    /// Revue P2 (B2-3, E2-4), #1043 : le **bras fournisseur** de l'exclusion des
    /// règlements reprend chacun des critères du `WHERE` de
    /// `SUPPLIER_SETTLEMENT_CLASSIFY_SQL` (`company_id`,
    /// `settlement_journal_entry_id`, `status = 'paid'`), sous `si2.`, membre
    /// droit transposé. Un critère ajouté au classement rougit parce que le
    /// prédicat ne le porte pas. Le bras client n'est pas comparé ici (son
    /// classement s'écrit en ligne, sans constante) : les tests HTTP
    /// `s34_11b_b2_2_…` le gardent (mutation M13b de la 34-11b).
    #[test]
    fn the_settlement_exclusion_matches_the_classification() {
        use crate::repositories::reconciliation_cancel::SUPPLIER_SETTLEMENT_CLASSIFY_SQL as FOURNISSEUR;
        let p = other_side_predicate("?");
        assert!(FOURNISSEUR.contains("FROM supplier_invoices"));
        assert_eq!(
            criteres_where(FOURNISSEUR).len(),
            3,
            "montage : les trois critères du classement sont lus"
        );
        assert_eq!(
            criteres_non_couverts(FOURNISSEUR, &p),
            Vec::<(String, String)>::new(),
            "critères du classement fournisseur absents d'other_side_predicate"
        );
        assert!(p.contains("s2.company_id = bt.company_id"));
        assert!(p.contains("s2.journal_entry_id = bt.matched_entry_id"));
    }

    /// #1043 (a) — la lecture des critères ne dépend pas de la mise en forme :
    /// sauts de ligne et doubles espaces rendent les mêmes critères.
    #[test]
    fn criteres_where_ignores_layout() {
        use crate::repositories::reconciliation_cancel::SUPPLIER_SETTLEMENT_CLASSIFY_SQL as FOURNISSEUR;
        let reformate = "SELECT id, settlement_journal_entry_line_id\n  FROM supplier_invoices\n WHERE  company_id = ?\n   AND settlement_journal_entry_id = ?\n   AND  status = 'paid'";
        assert_eq!(criteres_where(reformate), criteres_where(FOURNISSEUR));
    }

    /// #1043 (b) — sonde positive, sur une **copie locale** du classement : un
    /// critère de plus n'est pas couvert par le prédicat, et la comparaison le
    /// rend.
    #[test]
    fn an_extra_classification_criterion_is_not_covered() {
        use crate::repositories::reconciliation_cancel::SUPPLIER_SETTLEMENT_CLASSIFY_SQL as FOURNISSEUR;
        let augmente = format!("{FOURNISSEUR} AND x = ?");
        assert_eq!(
            criteres_non_couverts(&augmente, &other_side_predicate("?")),
            vec![("x".to_string(), "?".to_string())]
        );
    }
}
