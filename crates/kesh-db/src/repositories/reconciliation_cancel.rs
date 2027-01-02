//! Annuler un rapprochement bancaire (Story 25-3-b, #418).
//!
//! ⛔ **Pourquoi ce geste existe.** Un rapprochement accepté ne se défaisait
//! pas : la contre-passation directe refuse une écriture rapprochée
//! (`ReversalBlocker::MatchedBankTransaction`), la même garde en interdit la
//! modification (Story 15-8a — une écriture rapprochée reste non modifiable,
//! `MATCHED_BANK_TRANSACTION`), et le règlement client né d'un rapprochement est refusé
//! par son propre geste d'annulation au rang 3. L'écriture était donc
//! **définitivement incorrigible**.
//!
//! ⛔ **Trois familles d'écritures, et seulement trois.** Des huit chemins qui
//! posent `bank_transactions.matched_entry_id`, deux **créent** un **règlement
//! client** (ligne `invoice_settlements`) ou en pointent un : l'acceptation
//! d'une proposition « facture » (`routes/reconciliation.rs`), qui le crée, et
//! le rattachement d'une transaction au règlement déjà saisi depuis la fiche
//! de la facture (Story 29-8, [`super::reconciliation_link::link_in_tx`]), qui
//! pointe son écriture existante. L'acceptation d'une proposition « facture
//! fournisseur » (Story 30-1b) **crée** un **règlement fournisseur**. Quatre
//! autres (éclatement, règle, rapprochement manuel, éclatement manuel) créent
//! une écriture que **seule la transaction** possède. Le huitième, le
//! rattachement à une **écriture déjà passée** (Story v017-3a, #671,
//! [`super::reconciliation_link::link_entry_in_tx`]), pointe une écriture
//! **existante** de l'une ou l'autre famille : l'écriture d'un règlement client
//! (par compte interne sur le compte de la banque, ou par virement sur un autre
//! compte bancaire qui partage le compte du grand livre), celle d'un règlement
//! fournisseur payé depuis la fiche ou par un lot, ou une écriture **saisie au
//! journal**, que rien d'autre ne possède. Le classement ci-dessous la lit
//! comme les autres. Le règlement client se défait par
//! [`invoice_settlements_write::cancel_settlement_in_tx`], **appelé, jamais
//! réécrit** ; l'écriture propre, par [`journal_entries::reverse_in_tx`].
//!
//! **L'écriture propre** est donc une écriture qu'**aucune pièce** ne possède —
//! ni règlement client, ni facture fournisseur payée : celle d'un éclatement,
//! d'une règle, d'un rapprochement manuel, d'un règlement fournisseur détaché,
//! et, depuis la v017-3a, une écriture saisie au journal puis rattachée. Toutes
//! sont **contre-passées** à l'annulation du rapprochement.
//!
//! ⛔ **La troisième : le règlement fournisseur** (Story 30-1a, #686) — une
//! écriture de règlement que pointent les colonnes `settlement_*` d'une facture
//! fournisseur **payée**. Deux chemins la rapprochent : l'acceptation d'une
//! facture fournisseur pour un débit (Story 30-1b), et le rattachement d'une
//! transaction à l'écriture du paiement saisi depuis la fiche ou par un lot
//! (Story v017-3a) ; ce geste a su la défaire **d'abord** (30-1a), pour qu'à
//! aucun commit un tel rapprochement ne soit produisible sans être défaisable.
//! Elle se défait par [`supplier_invoices::cancel_settlement_in_tx`],
//! **appelé, jamais réécrit**. Un règlement **détaché** (facture payée puis
//! annulée, colonnes à `NULL`) n'a plus de propriétaire : il est classé
//! écriture propre et contre-passé.
//!
//! **Le paiement d'une dette de TVA** (Story tva4b-4, #397) : l'écriture propre
//! (banque ↔ compte de décompte) qu'écrit l'acceptation d'une proposition
//! `vat_liability` est **désignée** par `payment_entry_id` d'une cible
//! ([`super::vat_liabilities`]). Classée `Entry`, elle est précisée en
//! [`ReconciliationKind::VatLiability`] après le verrou de l'exercice, se
//! contre-passe comme une écriture propre, et son annulation retire le
//! paiement de la cible — jamais un paiement orphelin.
//!
//! ⛔ **Le lien d'abord, la contre-passation ensuite.** Remettre
//! `matched_entry_id` à `NULL` dans la même transaction, **avant** de
//! contre-passer, fait disparaître le motif `MatchedBankTransaction` du socle —
//! sans aucune autorité nouvelle. Et **jamais par la suppression** : la FK est
//! `ON DELETE SET NULL`, le lien s'effacerait en silence.
//!
//! **Les états qui n'existent pas** (arbitrage Q1 de Guy, 2026-09-25 : Kesh
//! n'est pas en production, aucune donnée n'est à préserver) n'ont **aucun
//! chemin** : un lien antérieur à la Story 24-2, qui pointe sur l'écriture de
//! **vente**, tombe dans le cas « écriture propre » et est refusé par le socle
//! (`OWNED_BY_INVOICE`) — rien n'est écrit ; une transaction `reconciled` sans
//! lien est refusée en [`DbError::Invariant`].

use chrono::NaiveDate;
use sqlx::{MySqlConnection, MySqlPool};

use crate::entities::audit_log::{Acteur, NewAuditLogEntry};
use crate::entities::bank_transaction::{BankTransaction, BankTransactionStatus};
use crate::errors::{DbError, SettlementCancelBlocker, map_db_error};
use crate::repositories::journal_entries::{CancellationDating, Lecture};
use crate::repositories::settlement_cancellation::{
    SettlementCancelHit, settlement_entry_cancel_blocker,
};
use crate::repositories::vat_liabilities::{self, PayableFacts, VatLiabilityTarget};
use crate::repositories::{
    audit_log, bank_transactions, invoice_settlements_write, journal_entries, supplier_invoices,
};

/// Ce que possède l'écriture d'un rapprochement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReconciliationKind {
    /// Un **règlement client** (acceptation d'une proposition « facture », ou
    /// rattachement d'une transaction à un règlement saisi depuis la fiche —
    /// Story 29-8).
    InvoiceSettlement { invoice_id: i64, settlement_id: i64 },
    /// Un **règlement fournisseur** : l'écriture de règlement d'une facture
    /// fournisseur `paid` (Story 30-1a, #686). Il n'y a pas de seconde ligne :
    /// la facture **est** la ligne de règlement.
    SupplierSettlement { supplier_invoice_id: i64 },
    /// Un **règlement groupé** (Story 43-1a, #823) : au moins un règlement qui
    /// pointe l'écriture porte un identifiant de **ligne** (D3). ⛔ Sans `Vec`
    /// — le type reste `Copy` ; la liste des factures se lit à part
    /// ([`super::grouped_settlements`]). Se défait en entier
    /// ([`super::grouped_settlements::cancel_in_tx`]).
    GroupedSettlement { journal_entry_id: i64 },
    /// Une écriture qu'aucune pièce ne possède (éclatement, règle,
    /// rapprochement manuel ; une écriture saisie au journal puis rattachée —
    /// Story v017-3a) — ou un règlement fournisseur **détaché** de sa facture
    /// annulée.
    Entry,
    /// Story tva4b-4 (AC-12, C-4-12) — une écriture propre (banque ↔ compte de
    /// décompte) qui **paie** une dette envers l'administration fiscale : la
    /// cible porte `payment_entry_id` = l'écriture. Mêmes motifs et même
    /// contre-passation qu'[`Self::Entry`], puis le paiement retiré de la cible
    /// ([`vat_liabilities::clear_payment_in_tx`]). Jamais rendu par
    /// [`classify`] : précisé par [`refine_vat_liability`], **après** le verrou
    /// de l'exercice.
    VatLiability { target: VatLiabilityTarget },
}

impl ReconciliationKind {
    /// Code canonique, exposé par l'API et porté par l'audit.
    pub fn code(self) -> &'static str {
        match self {
            Self::InvoiceSettlement { .. } => "invoice_settlement",
            Self::SupplierSettlement { .. } => "supplier_settlement",
            Self::GroupedSettlement { .. } => "grouped_settlement",
            Self::Entry => "entry",
            Self::VatLiability { .. } => "vat_liability",
        }
    }
}

/// Précise une écriture propre (`Entry`) qui paie une cible de TVA en
/// [`ReconciliationKind::VatLiability`] (Story tva4b-4, AC-13) ; tout autre
/// genre est rendu tel quel. **Seul** site de la précision : [`cancel_in_tx`]
/// l'appelle en lecture verrouillante **après** le verrou de l'écriture et de
/// son exercice (étape 3) — et **sous la sentinelle de la société** (étape 3
/// zéro) dès que la lecture faite hors transaction
/// ([`read_payment_outside_tx`]) a vu une cible, ou ne porte plus sur
/// l'écriture tenue : sentinelle, puis rang 3, puis rang 4 des décomptes,
/// l'ordre de tous les gestes de décompte ; [`entry_cancel_outlook`] et
/// [`get_view`] en lecture ordinaire. `classify` ne lit pas `vat_returns` : il
/// précéderait le verrou de l'exercice, dans l'ordre inverse de celui du dépôt
/// des décomptes.
///
/// ⚠️ **Ce que les tests prouvent, et ce qu'ils ne prouvent pas** (revue de
/// code P2, M1) :
/// - contre un geste de décompte (dépôt, comptabilisation, `PUT …/payment`,
///   acceptation d'un paiement `vat_liability`), l'annulation d'un paiement de
///   TVA se sérialise sur la sentinelle, sans interblocage, dans les deux
///   ordres d'arrivée montés (tests `t31a_…`, `t31b_…`, deux connexions) ;
/// - l'annulation d'une écriture propre **ordinaire** ne prend pas la
///   sentinelle : contre une création d'écriture du même exercice qui tient
///   l'exercice avant elle, les deux aboutissent (test `t34a_…`, vrai
///   `create_in_tx`) ;
/// - l'annulation d'un **paiement de TVA** tient la sentinelle (exclusive)
///   avant l'exercice, et toute insertion d'une ligne de la société pose un
///   verrou **partagé** sur la ligne `companies` (contrôle de la clé
///   étrangère `company_id`). Contre une création d'écriture du même exercice
///   arrivée **après** elle, l'ordre sentinelle → exercice la fait aboutir la
///   première (test `t34b_…`) ; contre une création qui tient **déjà**
///   l'exercice, le cycle exercice ↔ sentinelle est réel : InnoDB le rompt,
///   et la victime, rejouée, aboutit (test `t34c_…`, rejeu fait par le test ;
///   les routes rejouent par `retry_app_on_deadlock` et `retry_on_deadlock`).
///   Ce cycle n'est pas fermé : il est rejoué. Il vaut pour tout créateur qui
///   tient l'exercice puis insère contre tout détenteur de la sentinelle qui
///   demande ensuite l'exercice — l'annulation **ordinaire** (étape 3 : exercice,
///   puis contre-passation) y est exposée contre un dépôt, une
///   comptabilisation, un `lock_for_payment_in_tx` ou un lot `vat_liability`,
///   comme l'annulation d'un paiement de TVA l'est contre une création ; rejoué
///   des deux côtés (`retry_app_on_deadlock`), sans test pour l'annulation
///   ordinaire ;
/// - les cycles qui passent par les verrous d'intervalle du classement
///   (étape 2) restent possibles, sans test (doc de [`cancel_in_tx`],
///   étape 3 zéro).
async fn refine_vat_liability(
    conn: &mut MySqlConnection,
    company_id: i64,
    entry_id: i64,
    kind: ReconciliationKind,
    lecture: Lecture,
) -> Result<ReconciliationKind, DbError> {
    match kind {
        ReconciliationKind::Entry => Ok(
            match vat_liabilities::find_by_payment_entry(conn, company_id, entry_id, lecture)
                .await?
            {
                Some(target) => ReconciliationKind::VatLiability { target },
                None => ReconciliationKind::Entry,
            },
        ),
        ReconciliationKind::InvoiceSettlement { .. }
        | ReconciliationKind::SupplierSettlement { .. }
        | ReconciliationKind::GroupedSettlement { .. }
        | ReconciliationKind::VatLiability { .. } => Ok(kind),
    }
}

/// Ce que l'appelant a lu, **hors de la transaction d'annulation**, de
/// l'écriture rapprochée d'une transaction bancaire et de la cible de TVA
/// qu'elle paie (Story tva4b-4, revue de code P2, M1) — rendu par
/// [`read_payment_outside_tx`], passé à [`cancel_in_tx`], qui n'en tire
/// qu'une décision : prendre ou non la sentinelle de la société (étape 3
/// zéro). Jamais le genre du rapprochement : il se juge sous verrou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaymentReadOutsideTx {
    /// L'écriture liée lue (`matched_entry_id`) ; `None` si la transaction
    /// n'était pas rapprochée (ou introuvable) à la lecture.
    entry_id: Option<i64>,
    /// Cette écriture paie une cible de TVA (`payment_entry_id` = elle).
    pays_vat_target: bool,
}

/// Les deux seules façons de fabriquer une lecture sans passer par
/// [`read_payment_outside_tx`] — **réservées aux tests** (revue de code P3,
/// L3) : la feature `test-support` n'entre dans aucune construction de
/// production, si bien qu'un appelant de production qui passerait `NOT_READ`
/// (le coût de la revue P2, M1, reviendrait sans signal) ou une lecture forgée
/// (sentinelle omise, ou arrêt `Invariant`) **ne compile pas**. Les champs sont
/// privés : aucun littéral hors du module.
#[cfg(any(test, feature = "test-support"))]
impl PaymentReadOutsideTx {
    /// Rien lu (tests) : aucune écriture n'est nommée, si bien que
    /// [`cancel_in_tx`] prend la sentinelle pour toute écriture propre —
    /// l'ordre prudent, celui de la revue P1.
    pub const NOT_READ: Self = Self {
        entry_id: None,
        pays_vat_target: false,
    };

    /// Une lecture fabriquée (tests : lecture fausse ou périmée).
    pub const fn fabrique(entry_id: Option<i64>, pays_vat_target: bool) -> Self {
        Self {
            entry_id,
            pays_vat_target,
        }
    }
}

/// Lit, sur une connexion **à part** du pool (autocommit, lecture ordinaire),
/// l'écriture liée de `bank_transaction_id` et si elle paie une cible de TVA
/// (revue de code P2, M1). L'appelant la fait **avant** d'ouvrir la
/// transaction d'annulation : elle ne fige aucun instantané de celle-ci (la
/// règle « aucune lecture ordinaire avant l'étape 3 » reste tenue), ne
/// demande aucun verrou, et ne tient pas de seconde connexion pendant que la
/// transaction est ouverte.
///
/// **Pourquoi hors transaction, et pas une lecture verrouillante dedans** :
/// une lecture verrouillante ne fige pas l'instantané, mais le fait ne vit que
/// dans `vat_returns.payment_entry_id` ; le lire en verrouillant avant la
/// sentinelle tiendrait une ligne (ou un intervalle) de `vat_returns` avant
/// elle — l'ordre inverse de tous les gestes de décompte, le cycle même que
/// la revue P1 a fermé.
///
/// **Sans course** : `payment_entry_id = E` n'est posé que par la
/// transaction qui **crée** E (`mark_paid_in_tx` après `create_in_tx`, même
/// lot) — une écriture existante ne se met donc jamais à payer une cible — et
/// n'est retiré que par [`cancel_in_tx`] (étape 6 ter), sous le verrou nommé
/// du compte à la route. Ce qui peut changer entre la lecture et le verrou de
/// la transaction bancaire (étape 1), c'est l'écriture liée elle-même
/// (dé-rapprochement puis nouveau rapprochement par un autre geste du compte
/// avant que la route ait son verrou nommé) : [`cancel_in_tx`] le revoit sous
/// verrou et prend alors la sentinelle, comme si une cible avait été lue.
pub async fn read_payment_outside_tx(
    pool: &MySqlPool,
    company_id: i64,
    bank_transaction_id: i64,
) -> Result<PaymentReadOutsideTx, DbError> {
    let mut conn = pool.acquire().await.map_err(map_db_error)?;
    let entry_id: Option<i64> = sqlx::query_scalar(
        "SELECT matched_entry_id FROM bank_transactions WHERE id = ? AND company_id = ?",
    )
    .bind(bank_transaction_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?
    .flatten();
    let pays_vat_target = match entry_id {
        Some(entry_id) => vat_liabilities::find_by_payment_entry(
            &mut conn,
            company_id,
            entry_id,
            Lecture::Conseil,
        )
        .await?
        .is_some(),
        None => false,
    };
    Ok(PaymentReadOutsideTx {
        entry_id,
        pays_vat_target,
    })
}

/// La lecture qui reconnaît un **règlement fournisseur** (Story 30-1a, AC-a1),
/// sans son éventuel ` FOR UPDATE` — publique pour le test de son plan
/// (`EXPLAIN`, T-a12).
///
/// ⚠️ **Le plan doit passer par l'index de la clé étrangère**
/// `fk_supplier_invoices_settlement_je` : en forme verrouillante, un parcours
/// par `idx_supplier_invoices_company_status` verrouillerait **toutes** les
/// factures payées de la société. Le test du plan l'asserte.
///
/// `status = 'paid'` : une facture qui quitte `paid` remet la colonne à `NULL`
/// (annulation du règlement, annulation de la facture) — le filtre ne fait que
/// le redire, et un règlement détaché reste ainsi une écriture propre.
pub const SUPPLIER_SETTLEMENT_CLASSIFY_SQL: &str = "SELECT id, settlement_journal_entry_line_id \
     FROM supplier_invoices \
     WHERE company_id = ? AND settlement_journal_entry_id = ? AND status = 'paid'";

/// Classe l'écriture liée `entry_id` : un règlement client la porte-t-il, puis
/// un règlement fournisseur ? Sinon, c'est une écriture propre.
///
/// `for_update` : le geste la lit en **verrouillant** — cf. [`cancel_in_tx`],
/// étape 2 : une lecture non verrouillante à cet endroit figerait l'instantané
/// de la transaction AVANT le verrou de l'exercice. Les deux bras ont la
/// **même** forme (verrouillante ou non).
///
/// ⚠️ **Ordre des bras, et son coût** (Story 30-1a, AC-a1, AC-a4) : règlement
/// client, puis règlement fournisseur, puis écriture propre. Une écriture ne
/// peut pas être à la fois l'une et l'autre ; l'ordre ne change que
/// l'empreinte des verrous. Le bras fournisseur n'est lu qu'après un échec du
/// bras client, donc pour un rapprochement fournisseur ou une écriture propre ;
/// sur une écriture propre, la lecture verrouillante qui ne trouve rien pose un
/// **verrou d'intervalle** sur `fk_supplier_invoices_settlement_je` — même
/// coût que la lecture de `invoice_settlements` sur une écriture propre. Une
/// écriture propre récente (identifiant supérieur à tous les
/// `settlement_journal_entry_id`) tient l'intervalle de queue : un `pay_in_tx`
/// concurrent (étape 6, `UPDATE … SET settlement_journal_entry_id = <écriture
/// neuve>`) **attend** la fin du dé-rapprochement. Cycle possible avec le
/// verrou de l'exercice (`pay_in_tx` le tient par
/// `fiscal_years::find_open_covering_date … FOR UPDATE` avant son `UPDATE` ; le
/// dé-rapprochement tient l'intervalle avant l'exercice, étape 3) : **rejoué
/// des deux côtés** — `retry_app_on_deadlock` pour le dé-rapprochement,
/// `retry_on_deadlock` pour le paiement depuis la fiche et pour la
/// confirmation d'un lot.
///
/// ⚠️ **Second cycle, constaté au développement** (Story 30-1a, T-a6,
/// C-30-1-42) : la lecture verrouillante passe par l'index secondaire et tient
/// son enregistrement **avant** la ligne de la facture. Un geste qui tient la
/// facture par sa **clé primaire** puis réécrit `settlement_journal_entry_id`
/// — l'annulation de la facture (`supplier_invoices::cancel_in_tx`, qui
/// détache le règlement) — demande ensuite cet enregistrement : `1213`. C'est
/// le prix déjà assumé côté client (étape 2 de [`cancel_in_tx`] : la ligne de
/// règlement avant la facture), et le même remède : les deux routes
/// **rejouent**, et l'issue rejouée est cohérente — dé-rapprochement puis
/// annulation d'une facture `open`, ou annulation puis dé-rapprochement d'un
/// règlement détaché (écriture propre).
async fn classify(
    conn: &mut MySqlConnection,
    company_id: i64,
    entry_id: i64,
    for_update: bool,
) -> Result<ReconciliationKind, DbError> {
    // Story 43-1a (#823, AC7) : une écriture règle UNE facture, ou un GROUPE —
    // toutes ses lignes `invoice_settlements` sont lues (verrouillées en forme
    // `for_update`), par la clé `uq_invoice_settlements_entry_invoice`
    // (`journal_entry_id`, `invoice_id`). Groupée dès qu'une ligne porte un
    // identifiant de ligne d'écriture (D3).
    let sql = format!(
        "SELECT id, invoice_id, journal_entry_line_id FROM invoice_settlements \
         WHERE company_id = ? AND journal_entry_id = ? ORDER BY journal_entry_id, invoice_id{}",
        if for_update { " FOR UPDATE" } else { "" }
    );
    let rows: Vec<(i64, i64, Option<i64>)> = sqlx::query_as(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(entry_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(map_db_error)?;
    if rows.iter().any(|(_, _, line)| line.is_some()) {
        return Ok(ReconciliationKind::GroupedSettlement {
            journal_entry_id: entry_id,
        });
    }
    match rows.as_slice() {
        [] => {}
        [(settlement_id, invoice_id, None)] => {
            return Ok(ReconciliationKind::InvoiceSettlement {
                invoice_id: *invoice_id,
                settlement_id: *settlement_id,
            });
        }
        _ => {
            return Err(DbError::Invariant(format!(
                "rapprochement : l'écriture {entry_id} porte plusieurs règlements sans ligne"
            )));
        }
    }
    // Story 30-1a (#686, AC-a1) — le règlement fournisseur, dans la MÊME forme ;
    // groupé (Story 43-1b) dès qu'une facture porte sa ligne de règlement.
    let sql = format!(
        "{SUPPLIER_SETTLEMENT_CLASSIFY_SQL}{}",
        if for_update { " FOR UPDATE" } else { "" }
    );
    let supplier: Vec<(i64, Option<i64>)> = sqlx::query_as(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(entry_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(map_db_error)?;
    if supplier.iter().any(|(_, line)| line.is_some()) {
        return Ok(ReconciliationKind::GroupedSettlement {
            journal_entry_id: entry_id,
        });
    }
    Ok(match supplier.as_slice() {
        [] => ReconciliationKind::Entry,
        [(supplier_invoice_id, None)] => ReconciliationKind::SupplierSettlement {
            supplier_invoice_id: *supplier_invoice_id,
        },
        _ => {
            return Err(DbError::Invariant(format!(
                "rapprochement : l'écriture {entry_id} règle plusieurs factures fournisseur \
                 sans ligne"
            )));
        }
    })
}

/// L'écriture liée d'une transaction `reconciled` — ou l'invariant rompu.
fn matched_entry(bt: &BankTransaction) -> Result<i64, DbError> {
    bt.matched_entry_id.ok_or_else(|| {
        DbError::Invariant(format!(
            "transaction bancaire {} rapprochée sans écriture liée",
            bt.id
        ))
    })
}

/// Lit une transaction bancaire de la société, sans verrou.
async fn find(
    conn: &mut MySqlConnection,
    company_id: i64,
    bank_transaction_id: i64,
    for_update: bool,
) -> Result<BankTransaction, DbError> {
    let sql = format!(
        "SELECT {} FROM bank_transactions WHERE id = ? AND company_id = ?{}",
        bank_transactions::COLUMNS,
        if for_update { " FOR UPDATE" } else { "" }
    );
    sqlx::query_as::<_, BankTransaction>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(bank_transaction_id)
        .bind(company_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_db_error)?
        .ok_or(DbError::NotFound)
}

/// Le premier motif qui empêche de dé-rapprocher la transaction `bt`, ou
/// `None`.
///
/// ⛔ **Une seule précédence, pas de jumeau** : rang 0 ici
/// (`BankTransactionNotReconciled`) ; pour un règlement client, le rang 1 et la
/// queue par [`invoice_settlements_write::settlement_cancel_blocker_unlinking`] ;
/// pour un règlement fournisseur (Story 30-1a), le rang 1 et la queue par
/// [`supplier_invoices::supplier_settlement_cancel_blocker_unlinking`] ;
/// pour une écriture propre, la queue commune directement. Dans les trois cas,
/// avec l'**exemption étroite** du rang 3 pour **cette** transaction — c'est
/// elle qu'on défait —, une autre transaction pointant la même écriture restant
/// un refus.
///
/// ⛔ **La seule fonction qui calcule les motifs** : [`get_view`] l'appelle pour
/// la lecture (l'écran, au clic), [`cancel_in_tx`] pour refuser, sur la
/// transaction qu'il vient de verrouiller. Elle prend la transaction déjà lue,
/// pour que chaque appelant choisisse sa lecture (verrouillante ou non). Après
/// le rang 0, elle délègue à [`entry_cancel_outlook`] — la même lecture que la
/// liste des écritures candidates (Story v017-3a, D14).
///
/// Aucune date du jour (Story 53-6a, D6) : la contre-passation est datée de
/// l'écriture, la queue est jugée sous `OriginDate`.
async fn cancel_blocker(
    conn: &mut MySqlConnection,
    company_id: i64,
    bt: &BankTransaction,
) -> Result<CancelOutlook, DbError> {
    if bt.status != BankTransactionStatus::Reconciled {
        return Ok(CancelOutlook {
            blocker: Some((
                SettlementCancelBlocker::BankTransactionNotReconciled,
                None,
                None,
            )),
            unlink_only: false,
            blocked_invoice: None,
        });
    }
    entry_cancel_outlook(conn, company_id, matched_entry(bt)?, bt).await
}

/// Ce qui décide de l'annulation d'un rapprochement (Story 34-11b, revue P1
/// B1-4) : **une** lecture de l'autre côté, d'où sortent ensemble le motif et
/// le retrait seul — jamais deux lectures qui pourraient se contredire
/// (`blocker: None` et `unlink_only: false` pour un retrait seul).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CancelOutlook {
    /// Le premier motif qui refuse l'annulation, ou `None`.
    pub blocker: Option<SettlementCancelHit>,
    /// L'écriture est aussi rapprochée de l'**autre côté** d'un virement :
    /// l'annulation ne retirerait que le lien (`blocker` vaut alors `None`).
    pub unlink_only: bool,
    /// Pour un **règlement groupé** (Story 43-1a, AC7) : la facture qui porte
    /// le premier motif (la première par identifiant croissant), pour que
    /// l'écran la nomme (`cancelBlockedInvoice`, 43-2). `None` sinon.
    pub blocked_invoice: Option<super::grouped_settlements::GroupedPiece>,
}

/// Ce qui déciderait de l'annulation d'un rapprochement **dont l'écriture
/// serait `entry_id`** ([`CancelOutlook`] : le premier motif, ou `None`, et le
/// retrait seul) — classement puis bras client,
/// fournisseur ou écriture propre, rangs 1 à 5 (Story v017-3a, D14 : extraite
/// de [`cancel_blocker`], qui l'appelle après le rang 0).
///
/// `concerned` : la transaction **concernée** — celle dont on défait le lien
/// (`cancel_blocker`, qui sert `cancel_in_tx` et `get_view`), ou la
/// transaction **prospective** dont on liste les candidates
/// (`GET …/entry-candidates`). ⛔ **Une seule précédence**, et, depuis la
/// Story 34-11b (#972, C-e341-35, choix C-e34b-3), **en tête** :
///
/// 0. si l'écriture est aussi rapprochée de l'**autre côté** d'un virement de
///    `concerned` ([`super::reconciliation_link::transfer_other_side`]),
///    l'annulation ne retire que le lien de `concerned` — aucune écriture
///    n'est touchée, **aucun** rang 1 à 5 ne s'applique : `None` (le compte
///    bancaire clos, seul refus restant, se contrôle au geste,
///    `ensure_open_in_tx`) ;
/// 1. sinon, la chaîne d'aujourd'hui, avec l'**exemption étroite** du rang 3
///    pour `concerned.id` (cf. `settlement_entry_cancel_blocker`) : pour une
///    transaction liée, c'est celle qu'on défait ; pour une prospective, non
///    liée, l'exemption n'exclut rien, et toute transaction liée à une
///    candidate qui n'est pas l'autre côté l'aurait écartée de la liste
///    (condition 4).
///
/// ⚠️ **`None` strict, hors d'ici** : les écrans de facture (annulation d'un
/// règlement client, dévalidation fournisseur) appellent directement
/// `settlement_cancel_blocker_unlinking(…, None)` ou la queue commune — ils
/// contre-passent l'écriture et gardent le rang 3 strict ; la décision « autre
/// côté » ne les atteint jamais. Les trois motifs fournisseur de tête
/// (`SUPPLIER_INVOICE_NOT_PAID`, `…_CANCELLED`, `…_IN_PAYMENT_BATCH`) ne
/// sortent pas pour une candidate : le classement exige une facture `paid`
/// ([`SUPPLIER_SETTLEMENT_CLASSIFY_SQL`]), et une facture payée n'est dans
/// aucun lot `generated`.
///
/// ⚠️ **Un instantané** : le motif peut apparaître après la lecture (clôture
/// d'exercice, borne du verrou posée) ou disparaître (réouverture, compte
/// réactivé, verrou reculé) ; s'y ajoutent l'angle mort documenté de la queue
/// commune (exercice postérieur clos — #568) et les motifs de propriété
/// qu'elle ignore. Le verrou de période n'en est plus un (Story 53-6a) : la
/// contre-passation étant datée de l'écriture, la queue juge celle-ci contre la
/// borne (rang `PeriodLocked`). Lecture non verrouillante, sans écriture.
///
/// Aucune date du jour (Story 53-6a, D6) : la queue est jugée sous
/// `OriginDate`.
pub async fn entry_cancel_outlook(
    conn: &mut MySqlConnection,
    company_id: i64,
    entry_id: i64,
    concerned: &BankTransaction,
) -> Result<CancelOutlook, DbError> {
    let kind = classify(conn, company_id, entry_id, false).await?;
    // Story tva4b-4 (AC-13) — précision ordinaire (instantané de la vue).
    let kind = refine_vat_liability(conn, company_id, entry_id, kind, Lecture::Conseil).await?;
    // Story 43-1a (AC7) — un règlement groupé n'est jamais un retrait seul : le
    // rang 0 ne s'applique pas ; ses motifs se lisent facture par facture.
    if let ReconciliationKind::GroupedSettlement { .. } = kind {
        let hit = super::grouped_settlements::group_cancel_blocker(
            conn,
            company_id,
            entry_id,
            concerned.id,
        )
        .await?;
        let (blocker, blocked_invoice) = match hit {
            Some((hit, piece)) => (Some(hit), Some(piece)),
            None => (None, None),
        };
        return Ok(CancelOutlook {
            blocker,
            unlink_only: false,
            blocked_invoice,
        });
    }
    // 0 — en tête : l'autre côté d'un virement (Story 34-11b, C-e341-35).
    if super::reconciliation_link::transfer_other_side(conn, company_id, entry_id, concerned)
        .await?
        .is_some()
    {
        return Ok(CancelOutlook {
            blocker: None,
            unlink_only: true,
            blocked_invoice: None,
        });
    }
    let blocker = entry_cancel_chain(conn, company_id, entry_id, kind, concerned.id).await?;
    Ok(CancelOutlook {
        blocker,
        unlink_only: false,
        blocked_invoice: None,
    })
}

/// Les rangs 1 à 4 et `PeriodLocked`, avec l'exemption étroite du rang 3 pour
/// `unlinking` : bras client, fournisseur ou écriture propre, selon le
/// classement `kind` (un groupe est traité par l'appelant). Datation
/// `OriginDate` : le rang 5 y est inatteignable (Story 53-6a, D5).
async fn entry_cancel_chain(
    conn: &mut MySqlConnection,
    company_id: i64,
    entry_id: i64,
    kind: ReconciliationKind,
    unlinking: i64,
) -> Result<Option<SettlementCancelHit>, DbError> {
    if let ReconciliationKind::GroupedSettlement { .. } = kind {
        return super::grouped_settlements::group_cancel_blocker(
            conn, company_id, entry_id, unlinking,
        )
        .await
        .map(|hit| hit.map(|(h, _)| h));
    }
    let unlinking = Some(unlinking);
    match kind {
        // Inatteignable (retour anticipé ci-dessus) ; revue P1, B-6 : un bras
        // silencieux masquerait une régression, comme à l'étape (6) du geste.
        ReconciliationKind::GroupedSettlement { .. } => Err(DbError::Invariant(
            "dé-rapprochement : un règlement groupé n'atteint pas la queue unitaire".into(),
        )),
        ReconciliationKind::InvoiceSettlement { settlement_id, .. } => {
            invoice_settlements_write::settlement_cancel_blocker_unlinking(
                conn,
                company_id,
                settlement_id,
                unlinking,
                CancellationDating::OriginDate,
            )
            .await
        }
        ReconciliationKind::SupplierSettlement {
            supplier_invoice_id,
        } => {
            supplier_invoices::supplier_settlement_cancel_blocker_unlinking(
                conn,
                company_id,
                supplier_invoice_id,
                unlinking,
                CancellationDating::OriginDate,
            )
            .await
        }
        // Story tva4b-4 (AC-12) — l'écriture d'un paiement de TVA est une
        // écriture propre : mêmes motifs, même exemption étroite du rang 3.
        ReconciliationKind::Entry | ReconciliationKind::VatLiability { .. } => {
            settlement_entry_cancel_blocker(
                conn,
                company_id,
                entry_id,
                unlinking,
                CancellationDating::OriginDate,
            )
            .await
        }
    }
}

/// Une transaction bancaire et ce qui décide de l'annulation de son
/// rapprochement — **lus dans un seul instantané** (la leçon de la revue de la
/// 25-3-a-2 : une réponse qui mêle deux lectures peut se contredire).
#[derive(Debug, Clone)]
pub struct ReconciliationView {
    pub bank_transaction: BankTransaction,
    /// `None` si la transaction n'est pas rapprochée.
    pub kind: Option<ReconciliationKind>,
    /// Le numéro de la facture réglée, pour un règlement client.
    pub invoice_number: Option<String>,
    /// Le numéro (celui du fournisseur, libre) de la facture fournisseur
    /// réglée, pour un règlement fournisseur (Story 30-1a).
    pub supplier_invoice_number: Option<String>,
    /// Le numéro interne de cette facture (Story 33-1b, #926).
    pub internal_number: Option<String>,
    /// Story tva4b-4 (AC-15) — les faits d'affichage de la cible d'un paiement
    /// de TVA (genre `vat_liability`), lus dans le même instantané ; `None`
    /// sinon.
    pub vat_liability_facts: Option<PayableFacts>,
    /// Le premier motif qui refuse l'annulation, ou `None`.
    pub cancel_blocker: Option<SettlementCancelHit>,
    /// Story 34-11b (#972, AC-4b) — l'écriture est aussi rapprochée de
    /// l'**autre côté** d'un virement : l'annulation ne retirera que le lien
    /// de cette transaction ([`cancel_in_tx`]). `false` si elle n'est pas
    /// rapprochée.
    pub unlink_only: bool,
    /// Story 43-1a (AC7) — les factures d'un **règlement groupé**, par
    /// identifiant croissant (`groupedInvoices`, 43-2) ; vide sinon.
    pub grouped_invoices: Vec<super::grouped_settlements::GroupedViewInvoice>,
    /// Story 43-1a (AC7) — la facture du groupe qui porte le premier motif
    /// (`cancelBlockedInvoice`, 43-2) ; `None` sinon.
    pub cancel_blocked_invoice: Option<super::grouped_settlements::GroupedPiece>,
    /// Story 43-1a — le compte de l'écart d'un groupe, relu sur sa ligne
    /// d'écart (`differenceAccountId`, 43-2) ; `None` sans écart ou hors groupe.
    pub grouped_difference_account_id: Option<i64>,
    /// Story 53-6a (#1674, D4) — la date dont la contre-passation serait datée :
    /// celle de l'écriture du rapprochement (`reversalDate`). `None` pour une
    /// transaction non rapprochée ou un retrait seul (rien n'est contre-passé).
    pub reversal_date: Option<NaiveDate>,
    /// Story 53-6a (D4) — le nom de l'exercice de cette écriture, où la
    /// contre-passation serait passée (`reversalFiscalYearName`) ; `None` comme
    /// [`Self::reversal_date`].
    pub reversal_fiscal_year_name: Option<String>,
}

/// Le numéro (nullable) d'une pièce, par `sql` (`… WHERE id = ? AND
/// company_id = ?`), dans l'instantané de la vue.
async fn number_of(
    conn: &mut MySqlConnection,
    sql: &'static str,
    id: i64,
    company_id: i64,
) -> Result<Option<String>, DbError> {
    Ok(sqlx::query_scalar::<_, Option<String>>(sql)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_db_error)?
        .flatten())
}

/// Lit une transaction et sa vue d'annulation dans une transaction de lecture
/// (instantané `REPEATABLE READ`, aucune lecture verrouillante), ou `None` si
/// elle n'existe pas pour cette société.
///
/// Aucune date du jour (Story 53-6a, D6) : la contre-passation serait datée de
/// l'écriture, dont la date et l'exercice sont rendus (D4).
pub async fn get_view(
    pool: &MySqlPool,
    company_id: i64,
    bank_transaction_id: i64,
) -> Result<Option<ReconciliationView>, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let bt = match find(&mut tx, company_id, bank_transaction_id, false).await {
        Ok(bt) => bt,
        Err(DbError::NotFound) => return Ok(None),
        Err(e) => return Err(e),
    };
    let (kind, invoice_number, supplier_invoice_number, internal_number) =
        if bt.status == BankTransactionStatus::Reconciled {
            let entry_id = matched_entry(&bt)?;
            let kind = classify(&mut tx, company_id, entry_id, false).await?;
            // Story tva4b-4 (AC-13) — précision ordinaire (instantané de la vue).
            let kind =
                refine_vat_liability(&mut tx, company_id, entry_id, kind, Lecture::Conseil).await?;
            match kind {
                ReconciliationKind::InvoiceSettlement { invoice_id, .. } => {
                    let number = number_of(
                        &mut tx,
                        "SELECT invoice_number FROM invoices WHERE id = ? AND company_id = ?",
                        invoice_id,
                        company_id,
                    )
                    .await?;
                    (Some(kind), number, None, None)
                }
                ReconciliationKind::SupplierSettlement {
                    supplier_invoice_id,
                } => {
                    let number = number_of(
                        &mut tx,
                        "SELECT supplier_invoice_number FROM supplier_invoices \
                         WHERE id = ? AND company_id = ?",
                        supplier_invoice_id,
                        company_id,
                    )
                    .await?;
                    let interne = number_of(
                        &mut tx,
                        "SELECT internal_number FROM supplier_invoices \
                         WHERE id = ? AND company_id = ?",
                        supplier_invoice_id,
                        company_id,
                    )
                    .await?;
                    (Some(kind), None, number, interne)
                }
                ReconciliationKind::GroupedSettlement { .. }
                | ReconciliationKind::Entry
                | ReconciliationKind::VatLiability { .. } => (Some(kind), None, None, None),
            }
        } else {
            (None, None, None, None)
        };
    // Story tva4b-4 (AC-15) — les faits de la cible d'un paiement de TVA.
    let vat_liability_facts = match kind {
        Some(ReconciliationKind::VatLiability { target }) => {
            vat_liabilities::facts_of(&mut tx, company_id, target).await?
        }
        _ => None,
    };
    let (grouped_invoices, grouped_difference_account_id) = match kind {
        Some(ReconciliationKind::GroupedSettlement { journal_entry_id }) => (
            super::grouped_settlements::view_members(&mut tx, company_id, journal_entry_id).await?,
            super::grouped_settlements::difference_account_of(
                &mut tx,
                company_id,
                journal_entry_id,
            )
            .await?,
        ),
        _ => (Vec::new(), None),
    };
    let outlook = cancel_blocker(&mut tx, company_id, &bt).await?;
    // Story 53-6a (D4) — la date et l'exercice de la contre-passation : ceux de
    // l'écriture liée, dans le même instantané ; rien pour un retrait seul.
    let (reversal_date, reversal_fiscal_year_name) =
        if bt.status == BankTransactionStatus::Reconciled && !outlook.unlink_only {
            let (date, name): (NaiveDate, String) = sqlx::query_as(
                "SELECT je.entry_date, fy.name FROM journal_entries je \
                 JOIN fiscal_years fy ON fy.id = je.fiscal_year_id \
                 WHERE je.id = ? AND je.company_id = ?",
            )
            .bind(matched_entry(&bt)?)
            .bind(company_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?
            .ok_or(DbError::NotFound)?;
            (Some(date), Some(name))
        } else {
            (None, None)
        };
    tx.commit().await.map_err(map_db_error)?;
    Ok(Some(ReconciliationView {
        reversal_date,
        reversal_fiscal_year_name,
        bank_transaction: bt,
        kind,
        invoice_number,
        supplier_invoice_number,
        internal_number,
        vat_liability_facts,
        cancel_blocker: outlook.blocker,
        unlink_only: outlook.unlink_only,
        grouped_invoices,
        cancel_blocked_invoice: outlook.blocked_invoice,
        grouped_difference_account_id,
    }))
}

/// Ce que rend l'annulation d'un rapprochement.
#[derive(Debug, Clone)]
pub struct ReconciliationCancellation {
    /// La transaction relue, revenue à `pending`.
    pub bank_transaction: BankTransaction,
    /// L'écriture inverse, datée de l'écriture du rapprochement, dans son
    /// exercice (Story 53-6a, #1674) — `None` quand seul le lien a été retiré
    /// (Story 34-11b : l'autre côté d'un virement reste rapproché).
    pub reversal_journal_entry_id: Option<i64>,
    /// La facture dont le règlement a été retiré, pour un règlement client.
    pub invoice_id: Option<i64>,
    /// La facture fournisseur dont le paiement a été retiré, pour un règlement
    /// fournisseur (Story 30-1a).
    pub supplier_invoice_id: Option<i64>,
    /// Story 43-1a — les factures d'un **règlement groupé** défait (vide
    /// sinon) ; `invoice_id` et `supplier_invoice_id` restent alors `None`.
    pub grouped_invoices: Vec<super::grouped_settlements::GroupedViewInvoice>,
    /// Story 43-2 (#823) — le genre du rapprochement défait, tel que le geste
    /// l'a classé (y compris quand seul le lien a été retiré, où
    /// `invoice_id` et `supplier_invoice_id` restent `None`) : le `kind` de la
    /// réponse de `POST …/cancel`.
    pub kind: ReconciliationKind,
    /// Story tva4b-4 (AC-15) — les faits d'affichage de la cible d'un paiement
    /// de TVA défait (genre `vat_liability`) ; `None` sinon.
    pub vat_liability_facts: Option<PayableFacts>,
    /// Story 87-6c — la TVA que l'annulation du règlement (unitaire ou groupé)
    /// remet au différé après une transition reçu → convenu passée ; vide sinon,
    /// et toujours pour un retrait seul, une écriture propre ou un paiement de TVA.
    pub transition_notices: Vec<super::vat_mode_transitions::AvisAnnulation>,
}

/// Annule le rapprochement de `bank_transaction_id` **dans une transaction
/// fournie**, sans `BEGIN` ni `COMMIT` (Story 25-3-b, #418).
///
/// Dans cet ordre, qui est porteur :
/// 1. verrou de la transaction bancaire ; non rapprochée → refus (rang 0) ;
/// 2. classement du lien par une lecture **verrouillante** de la ligne de
///    règlement, puis verrou de la facture. ⛔ **Aucune lecture non
///    verrouillante avant l'étape 3** : sous `REPEATABLE READ`, l'instantané se
///    fige à la PREMIÈRE d'entre elles, et une lecture faite ici figerait l'état
///    d'avant une clôture concurrente — le rang 2, relu après avoir attendu le
///    verrou de l'exercice, verrait encore l'exercice ouvert (défaut trouvé par
///    le test d'entrelacement, au développement). ⚠️ **Prix assumé** : la ligne
///    de règlement est verrouillée avant la facture, l'inverse de
///    `cancel_settlement_in_tx` ; les deux ne se croisent que sur le **même**
///    règlement annulé au même instant depuis la fiche facture et depuis
///    l'import — l'interblocage (1213) est alors rejoué par la route du
///    dé-rapprochement, et côté fiche facture par celle de l'annulation du
///    règlement (Story 15-5e1, #463). **Règlement fournisseur** (Story 30-1a,
///    AC-a4) : la lecture verrouillante du classement verrouille la ligne
///    `supplier_invoices` — c'est **la** ligne de règlement du fournisseur, il
///    n'y en a pas de seconde à verrouiller ensuite —, par l'index de
///    `settlement_journal_entry_id` ; la facture est ainsi tenue **avant**
///    l'écriture, comme dans `supplier_invoices::cancel_settlement_in_tx`
///    (facture → écriture) : même ordre que le geste appelé ;
///
///    3 zéro. (Story tva4b-4, revues de code P1 et P2) pour une écriture
///    propre (`Entry`, le seul genre que la précision peut changer) **qui
///    paie une cible de TVA**, la **sentinelle de la société** est prise
///    **avant** le verrou de l'exercice : l'annulation entre alors dans
///    l'ordre de tous les gestes de décompte — sentinelle → exercice →
///    `vat_returns` → écritures —, au lieu de demander une ligne `vat_returns`
///    en exclusif après un exercice tenu sans sentinelle (interblocage contre
///    la localisation partagée d'un geste de décompte, tests `t31a_…`,
///    `t31b_…`). Le savoir avant l'étape 3 exigerait une lecture ordinaire,
///    interdite ici : il se lit donc **hors de la transaction**, avant elle
///    ([`read_payment_outside_tx`], argument `lu`), et se revoit sous verrou —
///    si l'écriture tenue n'est plus celle qu'a lue l'appelant, la sentinelle
///    est prise comme si une cible avait été lue ; si la précision trouve une
///    cible sans que la sentinelle ait été prise, le geste s'arrête
///    ([`DbError::Invariant`], jamais poursuivi sans sentinelle — inatteignable
///    par la doc de [`read_payment_outside_tx`]). Une annulation **ordinaire**
///    ne prend donc pas la sentinelle et garde l'ordre d'avant la story
///    (test `t34a_…`). **Prix, pour le seul paiement de TVA** : l'annulation
///    tient la sentinelle (exclusive) jusqu'à sa fin ; elle fait attendre les
///    gestes qui la prennent (décomptes, réglages de TVA, comptes bancaires,
///    projets, niveaux de relance) **et toute insertion d'une ligne de la
///    société** (le contrôle de la clé étrangère `company_id → companies`
///    pose un verrou partagé sur la ligne de la société) ; elle attend
///    elle-même la fin de toute transaction qui a inséré une ligne de la
///    société, en gardant à la route le verrou nommé du compte (les autres
///    gestes de réconciliation du compte tombent alors en
///    `ReconciliationAccountLocked`, et elle-même en 1205, non rejoué, au-delà
///    de `innodb_lock_wait_timeout`). Contre une création d'écriture du même
///    exercice qui tient déjà l'exercice, le cycle exercice ↔ sentinelle est
///    réel et **rejoué** (test `t34c_…`), non fermé. Il vaut aussi dans
///    l'autre sens pour l'annulation **ordinaire** : elle tient l'exercice
///    (étape 3) puis insère la contre-passation, et se trouve donc exposée au
///    même cycle contre tout détenteur de la sentinelle qui demande ensuite
///    l'exercice (dépôt, comptabilisation, `lock_for_payment_in_tx`, lot
///    `vat_liability`) ; rejoué des deux côtés, sans test (revue de code P3,
///    L1). ⚠️ **Cycles du
///    classement, rejoués et non testés** : la lecture verrouillante du
///    classement (étape 2) pose, sur une écriture propre, un verrou
///    d'intervalle sur l'index de `invoice_settlements` (règlements clients)
///    et sur celui de `supplier_invoices.settlement_journal_entry_id`
///    (règlements fournisseur) **avant** la sentinelle et l'exercice ; un
///    geste qui tient l'un ou l'autre — un lot d'acceptation qui porte une
///    proposition `vat_liability` (sentinelle), un paiement de facture (exercice,
///    doc de `classify`) — et qui insère un règlement client, ou pose le
///    règlement d'une facture fournisseur, dans cet intervalle forme un cycle :
///    InnoDB le rompt, les deux routes rejouent (`retry_app_on_deadlock`,
///    `retry_with`, `retry_on_deadlock`). Le cycle par l'exercice préexistait
///    à la story ; celui par la sentinelle n'existe, côté classement, que pour
///    le paiement de TVA (l'annulation ordinaire ne la prend pas) ;
/// 3. verrou de l'écriture **et de son exercice** avant de juger — sans lui,
///    une clôture validée entre la lecture du rang 2 et la contre-passation
///    passerait inaperçue (leçon de la revue de la 25-3-a-1) ; puis (Story
///    tva4b-4, AC-13) la précision d'une écriture propre qui paie une cible de
///    TVA ([`refine_vat_liability`] : lecture **ordinaire** par l'index de
///    `payment_entry_id`, puis verrou de la seule ligne trouvée) : la
///    sentinelle et l'exercice sont tenus avant la ligne du décompte, dans
///    l'ordre du dépôt des décomptes ;
///
///    3 bis. (Story 34-11b, #972) l'autre côté d'un virement, par une lecture
///    **ordinaire** après ce verrou : s'il existe, seul le lien est retiré
///    (étapes 4 et 6 sautées, 5, 6 bis, 7 communes), `reversal_journal_entry_id`
///    vaut `None` et la trace porte `unlinkOnly: true` ;
/// 4. les motifs, par [`cancel_blocker`] **exempté** pour cette transaction :
///    le geste refuse lui-même les rangs 0, 2 et 2 bis — le lettrage de pièce
///    figé par la période, Story 15-1a2-0
///    ([`DbError::ReconciliationNotCancellable`]) ; le rang 1 est refusé par
///    le geste du règlement, les rangs 3, 4 et `PeriodLocked` (Story 53-6a)
///    par la contre-passation (`400 PERIOD_LOCKED` du socle) — une seule garde
///    par motif ;
/// 5. le lien défait, **avant** toute contre-passation, et le marqueur de
///    rejet remis à `NULL` — sans quoi la transaction ne reviendrait jamais
///    dans les propositions ;
/// 6. le règlement annulé — client par
///    [`invoice_settlements_write::cancel_settlement_in_tx`], fournisseur par
///    [`supplier_invoices::cancel_settlement_in_tx`] (Story 30-1a), **appelés,
///    jamais réécrits** —, ou l'écriture contre-passée ; dans les trois cas,
///    **à la date de l'écriture, dans son exercice**
///    ([`CancellationDating::OriginDate`], Story 53-6a, #1674 : annuler puis
///    refaire un rapprochement ne fausse jamais deux exercices) ;
///
///    6 ter. (Story tva4b-4, AC-14) pour le paiement d'une cible de TVA, le
///    paiement retiré de la cible ([`vat_liabilities::clear_payment_in_tx`],
///    ligne déjà tenue : aucun verrou neuf) — placé **avant** 6 bis dans le
///    corps, qui reste la dernière acquisition de verrou ;
///
///    6 bis. la revérification **verrouillante** du compte clos
///    ([`super::bank_accounts::recheck_open_locked_in_tx`], Story 29-4b, #651),
///    **dernière acquisition de verrou** : un partagé sur la ligne du compte,
///    qui attend une clôture en cours. La route l'exécute sous le verrou nommé
///    du compte (`with_account_lock_past_commit`, `GET_LOCK`) : cette attente se fait
///    **en gardant** `GET_LOCK`, si bien que les autres gestes de
///    réconciliation du même compte échouent pendant ce temps en
///    `ReconciliationAccountLocked` au bout du délai du verrou nommé ;
/// 7. l'audit `reconciliation.cancelled`, par `NewAuditLogEntry::par(acteur, …)`
///    — précédé, pour le paiement d'une cible de TVA, de
///    `vat_return.payment_cancelled` (constructeur de la cible).
///
/// `acteur` est l'auteur du geste, clé d'API comprise : il est passé à
/// l'annulation du règlement client ou fournisseur (délettrage, contre-passation
/// et entrée du geste appelé, Story 36-4, #1131), à la contre-passation d'une
/// écriture seule (Story 35-8a2) et à l'entrée `reconciliation.cancelled`.
///
/// ⚠️ Au rang 1, `cancel_settlement_in_tx` refuse **après** que le lien a été
/// défait : l'erreur remonte, et le rollback de l'appelant rétablit le lien.
///
/// `lu` : ce que l'appelant a lu **avant** d'ouvrir `tx`, par
/// [`read_payment_outside_tx`] (revue de code P2, M1) — il ne décide que de
/// la sentinelle (étape 3 zéro).
///
/// N'exécute **pas** de rollback : l'appelant, propriétaire de la
/// transaction, en est responsable.
pub async fn cancel_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    bank_transaction_id: i64,
    acteur: Acteur,
    expect_unlink_only: Option<bool>,
    lu: PaymentReadOutsideTx,
) -> Result<ReconciliationCancellation, DbError> {
    // (1) Verrou de la transaction bancaire.
    let bt = find(tx, company_id, bank_transaction_id, true).await?;
    if bt.status != BankTransactionStatus::Reconciled {
        return Err(DbError::ReconciliationNotCancellable {
            blocker: SettlementCancelBlocker::BankTransactionNotReconciled,
        });
    }
    let entry_id = matched_entry(&bt)?;

    // (2) Classement par lecture VERROUILLANTE (la ligne de règlement), puis
    //     verrou de la facture client. ⛔ Aucune lecture non verrouillante
    //     avant (3). Pour un règlement fournisseur (Story 30-1a), la ligne
    //     verrouillée par le classement EST la facture : rien de plus à tenir.
    let kind = classify(tx, company_id, entry_id, true).await?;
    // Story 43-1a (AC7) — un règlement groupé se défait en entier, par son
    // propre geste, dans l'ordre de l'unitaire (factures, écriture et exercice,
    // compte ouvert, refus, lien, délettrage, retrait, contre-passation).
    if let ReconciliationKind::GroupedSettlement { journal_entry_id } = kind {
        let done = super::grouped_settlements::cancel_in_tx(
            tx,
            company_id,
            &bt,
            journal_entry_id,
            acteur,
            expect_unlink_only,
        )
        .await?;
        let bank_transaction = find(tx, company_id, bank_transaction_id, false).await?;
        return Ok(ReconciliationCancellation {
            bank_transaction,
            reversal_journal_entry_id: Some(done.reversal_journal_entry_id),
            invoice_id: None,
            supplier_invoice_id: None,
            grouped_invoices: done.invoices,
            kind,
            vat_liability_facts: None,
            transition_notices: done.transition_notices,
        });
    }
    if let ReconciliationKind::InvoiceSettlement { invoice_id, .. } = kind {
        sqlx::query("SELECT id FROM invoices WHERE id = ? AND company_id = ? FOR UPDATE")
            .bind(invoice_id)
            .bind(company_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?
            .ok_or(DbError::NotFound)?;
    }

    // (3 zéro) Story tva4b-4 (revues de code P1 et P2) — une écriture propre
    //     qui paie une cible de TVA : la sentinelle de la société d'abord,
    //     comme tout geste de décompte (sentinelle → exercice → `vat_returns`).
    //     Le fait est lu HORS de la transaction (`lu`) ; revu ici sous le
    //     verrou de la transaction bancaire (1) : si l'écriture tenue n'est
    //     plus celle qu'a lue l'appelant, la sentinelle est prise comme si une
    //     cible avait été lue. Une annulation ordinaire ne la prend pas (ordre
    //     d'avant la story) ; les autres genres ne touchent jamais `vat_returns`.
    let sentinelle_tenue = matches!(kind, ReconciliationKind::Entry)
        && (lu.pays_vat_target || lu.entry_id != Some(entry_id));
    if sentinelle_tenue {
        super::bank_accounts::acquire_company_sentinel_lock(tx, company_id).await?;
    }

    // (3) ⛔ Verrou de l'écriture ET de son exercice, avant de juger.
    sqlx::query(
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

    // (3, suite) Story tva4b-4 (AC-13, C-4-13) — la précision d'une écriture
    //     propre qui paie une cible de TVA, sous la sentinelle (3 zéro), APRÈS
    //     le verrou de l'exercice (rang 3 avant le rang 4 de l'ordre des
    //     décomptes) et avant les motifs (3 bis), qui doivent voir le genre
    //     précisé : lecture ordinaire par l'index de `payment_entry_id`, puis
    //     verrou de la seule ligne trouvée (`Lecture::Verrouillante`). C'est la
    //     première lecture ordinaire du geste : la vue naît ici, après
    //     l'exercice (et la sentinelle, pour un paiement de TVA), que tiennent
    //     les deux seuls écrivains de `payment_entry_id` — aucune course ne
    //     s'ouvre entre la lecture et le verrou. Sans sentinelle (annulation
    //     ordinaire), la lecture ne peut rien trouver : `payment_entry_id = E`
    //     ne se pose que dans la transaction qui crée E (doc de
    //     `read_payment_outside_tx`). Une cible trouvée sans sentinelle
    //     arrête le geste — jamais poursuivi hors de l'ordre des décomptes.
    let kind = refine_vat_liability(tx, company_id, entry_id, kind, Lecture::Verrouillante).await?;
    if matches!(kind, ReconciliationKind::VatLiability { .. }) && !sentinelle_tenue {
        return Err(DbError::Invariant(format!(
            "dé-rapprochement : l'écriture {entry_id} paie une cible de TVA que la lecture \
             hors transaction n'a pas vue (sentinelle non tenue)"
        )));
    }

    // Story 28-4a (#642, W9) — compte clos : lecture non verrouillante APRÈS
    // (3), avant les motifs de (4) — « aucune lecture non verrouillante avant
    // l'étape 3 » (doc ci-dessus) ; règle de placement de
    // `bank_accounts::ensure_open_in_tx`. Ne lit pas `archived`. Revérifiée sous
    // verrou après l'étape (6) (Story 29-4b, #651).
    super::bank_accounts::ensure_open_in_tx(tx, company_id, bt.bank_account_id).await?;

    // (3 bis) Story 34-11b (#972, C-e341-23, C-e341-35) — l'autre côté d'un
    //     virement : si l'écriture est aussi rapprochée d'une transaction d'un
    //     autre compte bancaire, de montant opposé, seul le lien de `bt` est
    //     retiré — aucune contre-passation, aucun rang 1 à 5 (rien n'est écrit
    //     au journal ; le compte clos vient d'être contrôlé) : les étapes (4)
    //     et (6) sont sautées, (5), (6 bis) et (7) restent — un seul `UPDATE`,
    //     une seule revérification, une seule trace pour les deux chemins
    //     (inventaire `bank_account_closed_inventory`). ⛔ Lecture
    //     ORDINAIRE, APRÈS le verrou de l'écriture (3) : la vue naît ici, après
    //     l'attente ; deux annulations simultanées des deux côtés se
    //     sérialisent sur l'écriture, et la seconde voit le lien que la première
    //     a retiré — elle contre-passe (test
    //     `s34_11b_ac4_deux_annulations_simultanees`, mutation M5). Une lecture
    //     VERROUILLANTE de la ligne de l'autre côté attendrait l'annulation
    //     concurrente, qui la tient en exclusif (étape 1) et attend l'écriture :
    //     un interblocage à chaque double annulation.
    //     Une seule lecture (revue P1, B1-4) : la décision et les motifs sortent
    //     ensemble de `cancel_blocker` ([`CancelOutlook`]).
    let outlook = cancel_blocker(tx, company_id, &bt).await?;
    let unlink_only = outlook.unlink_only;

    // (3 ter) Revue P1 (E1-1, E1-2) — la décision confirmée à l'écran
    //     (`expect_unlink_only`, lue par la vue) doit être celle du geste : si
    //     l'autre côté a été rattaché ou annulé entre-temps, rien n'est écrit,
    //     `409 RECONCILIATION_CANCEL_CHANGED`, l'écran relit la vue. Dans les
    //     deux sens : une contre-passation que la confirmation excluait, un
    //     retrait seul qu'elle n'annonçait pas. `None` (client qui n'envoie
    //     rien) : pas de contrôle, comme avant.
    if let Some(attendu) = expect_unlink_only
        && attendu != unlink_only
    {
        return Err(DbError::ReconciliationCancelChanged { unlink_only });
    }

    // (4) Les motifs — forme EXEMPTÉE : le lien existe encore, et la forme
    //     non exemptée refuserait chaque dé-rapprochement sur son propre lien.
    //     Motif LIÉ (`blocker @`), jamais écrit en dur dans l'erreur : le rang
    //     2 bis (Story 15-1a2-0) est refusé ici, dans SA famille, AVANT que le
    //     lien soit défait — sans lui, il remonterait de
    //     `cancel_settlement_in_tx` sous le texte « ce règlement ». Aucun motif
    //     pour un retrait seul (3 bis) : rien n'est écrit au journal.
    if let Some((
        blocker @ (SettlementCancelBlocker::FiscalYearClosed
        | SettlementCancelBlocker::DocumentLetteringInClosedPeriods),
        _,
        _,
    )) = outlook.blocker
    {
        return Err(DbError::ReconciliationNotCancellable { blocker });
    }

    // (5) Le lien défait, AVANT la contre-passation.
    let updated = sqlx::query(
        "UPDATE bank_transactions \
         SET matched_entry_id = NULL, status = 'pending', auto_match_rejected_at = NULL, \
             version = version + 1, updated_at = NOW(3) \
         WHERE id = ? AND company_id = ? AND status = 'reconciled' AND version = ?",
    )
    .bind(bank_transaction_id)
    .bind(company_id)
    .bind(bt.version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if updated.rows_affected() != 1 {
        return Err(DbError::OptimisticLockConflict);
    }

    // (5 bis) Story 39-11c (amendement A-1, A-2) — un paiement par carte Wise
    //     groupé : **une** écriture, rapprochée de **plusieurs** transactions
    //     (une par solde débité, et leurs frais), toutes au débit : aucune
    //     n'est l'autre côté d'une autre (3 bis), l'écriture est donc
    //     contre-passée. Les autres transactions encore rattachées à
    //     l'écriture **du même compte de prestataire**
    //     ([`PROVIDER_GROUP_SIBLING`]) redeviennent en attente avec elle, dans
    //     le même geste — jamais rapprochées d'une écriture contre-passée.
    //     Toute autre transaction rattachée (état forgé : aucun chemin ne le
    //     produit) reste refusée au rang 3, comme avant
    //     (`MATCHED_BANK_TRANSACTION`). Inerte hors prestataire et hors groupe.
    //     Lecture ordinaire des identifiants, puis verrou de leurs lignes,
    //     APRÈS le verrou de l'écriture (3) ; leurs comptes doivent être ouverts
    //     (W9). Une annulation concurrente d'une autre ligne du groupe tient sa
    //     ligne (étape 1) et attend l'écriture : InnoDB rompt l'interblocage,
    //     la route rejoue (`Rejouee`).
    let siblings: Vec<(i64, i64)> = if unlink_only {
        Vec::new()
    } else {
        provider_group_siblings(tx, company_id, entry_id, bank_transaction_id).await?
    };
    for (_, account) in &siblings {
        super::bank_accounts::ensure_open_in_tx(tx, company_id, *account).await?;
    }
    for (sibling, _) in &siblings {
        sqlx::query(
            "UPDATE bank_transactions \
             SET matched_entry_id = NULL, status = 'pending', auto_match_rejected_at = NULL, \
                 version = version + 1, updated_at = NOW(3) \
             WHERE id = ? AND company_id = ? AND status = 'reconciled' AND matched_entry_id = ?",
        )
        .bind(sibling)
        .bind(company_id)
        .bind(entry_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    }

    // (6) Le règlement annulé — geste de la 25-3-a-1 (client) ou de la
    //     25-3-a-2 (fournisseur, Story 30-1a), appelé —, ou l'écriture
    //     contre-passée. Rien pour un retrait seul (3 bis) : l'écriture reste
    //     celle de l'autre côté.
    let supplier_invoice_id = match kind {
        ReconciliationKind::SupplierSettlement {
            supplier_invoice_id,
        } if !unlink_only => Some(supplier_invoice_id),
        _ => None,
    };
    // Story 87-6c : ce que l'annulation du règlement remet au différé, s'il y en a un.
    let mut transition_notices = Vec::new();
    let (reversal_journal_entry_id, invoice_id, settlement_id) = match kind {
        _ if unlink_only => (None, None, None),
        ReconciliationKind::InvoiceSettlement {
            invoice_id,
            settlement_id,
        } => {
            let done = invoice_settlements_write::cancel_settlement_in_tx(
                tx,
                company_id,
                invoice_id,
                settlement_id,
                acteur,
                CancellationDating::OriginDate,
            )
            .await?;
            transition_notices = done.transition_notices;
            (
                Some(done.reversal_journal_entry_id),
                Some(invoice_id),
                Some(settlement_id),
            )
        }
        ReconciliationKind::SupplierSettlement {
            supplier_invoice_id: id,
        } => {
            let done = supplier_invoices::cancel_settlement_in_tx(
                tx,
                company_id,
                id,
                acteur,
                CancellationDating::OriginDate,
            )
            .await?;
            transition_notices = done.transition_notices;
            (Some(done.reversal_journal_entry_id), None, None)
        }
        // Aiguillé avant l'étape (3) vers `grouped_settlements::cancel_in_tx`.
        ReconciliationKind::GroupedSettlement { .. } => {
            return Err(DbError::Invariant(
                "dé-rapprochement : un règlement groupé n'atteint pas l'étape (6)".into(),
            ));
        }
        // Story tva4b-4 (AC-14) — le paiement d'une cible de TVA : la MÊME
        // contre-passation qu'une écriture propre ; le paiement est retiré de
        // la cible à l'étape (6 ter).
        ReconciliationKind::Entry | ReconciliationKind::VatLiability { .. } => {
            // Story 35-8a2 (#431) : la contre-passation d'une écriture rapprochée
            // seule porte la clé du dé-rapprochement, quand il en a une.
            let reversal = journal_entries::reverse_in_tx(
                tx,
                company_id,
                entry_id,
                acteur,
                CancellationDating::OriginDate,
            )
            .await?;
            (Some(reversal.entry.id), None, None)
        }
    };

    // (6 ter) Story tva4b-4 (AC-14) — le paiement retiré de la cible (la ligne
    //     est déjà tenue par la précision verrouillante : aucun verrou neuf),
    //     AVANT la revérification (6 bis), qui reste la dernière acquisition de
    //     verrou. Rien pour un retrait seul : l'écriture reste rapprochée de
    //     l'autre côté (inatteignable pour un paiement de TVA, mais gardé).
    let paid_target = match kind {
        ReconciliationKind::VatLiability { target } if !unlink_only => Some(target),
        ReconciliationKind::InvoiceSettlement { .. }
        | ReconciliationKind::SupplierSettlement { .. }
        | ReconciliationKind::GroupedSettlement { .. }
        | ReconciliationKind::Entry
        | ReconciliationKind::VatLiability { .. } => None,
    };
    if let Some(target) = paid_target {
        vat_liabilities::clear_payment_in_tx(tx, company_id, target, entry_id).await?;
    }

    // (6 bis) Story 29-4b (#651, W9, AC6) — revérification VERROUILLANTE du
    //     compte clos (`closed_on` seul, jamais `archived`), en DERNIÈRE
    //     acquisition de verrou : après toutes les écritures (le règlement
    //     annulé, dont la revérification de W25 sur le compte du règlement —
    //     le même pour un règlement né d'un rapprochement : redemande d'un
    //     partagé tenu —, ou la contre-passation), avant l'audit. ⚠️ Limite :
    //     « le même compte » tient à la construction de l'acceptation
    //     (`routes/reconciliation.rs`, `SettlementChoice::BankTransfer` avec le
    //     compte de l'import), non à une contrainte du schéma. Un règlement
    //     dont le compte différerait de celui de la transaction (donnée
    //     héritée ou restaurée — et, depuis la Story v017-3a, le
    //     rattachement à l'écriture d'un règlement par virement sur un AUTRE
    //     compte bancaire qui partage le compte du grand livre, fiche v017-3a
    //     AC-2.12, angle mort L3) ferait prendre
    //     deux partagés neufs sur deux comptes : la revérification de W25 ne
    //     serait plus la dernière acquisition, et un cycle à quatre (deux
    //     annulations croisées, deux clôtures en file) deviendrait possible,
    //     dont les clôtures, les plus légères, seraient victimes et rejouées
    //     (raisonné, non joué). Règlement fournisseur (Story 30-1a) : même
    //     limite — la revérification de W29 porte sur
    //     `settlement_bank_account_id`, le compte de l'import pour
    //     l'acceptation de la 30-1b (même construction) ; avant elle, seul un
    //     état posé par un test rapproche un règlement fournisseur.
    //     Une clôture commitée depuis la naissance de la vue (garde de la 28-4)
    //     est vue ici ; une clôture qui attend encore voit, à son tour, la
    //     transaction redevenue `pending`. ⚠️ La route exécute ce geste sous le
    //     verrou nommé du compte (`with_account_lock_past_commit`) : pendant qu'une clôture
    //     en file attend derrière un écrivain long, cette revérification attend
    //     **en gardant** `GET_LOCK`, et les autres gestes de réconciliation du
    //     compte échouent en `ReconciliationAccountLocked` au bout du délai.
    //     Aucun cycle mixte (raisonné) : aucun détenteur d'un partagé du compte
    //     ne demande ensuite `GET_LOCK`, les routes de réconciliation le prenant
    //     en tête. Voir `bank_accounts::recheck_open_locked_in_tx` (dont son
    //     angle mort `innodb_snapshot_isolation`).
    super::bank_accounts::recheck_open_locked_in_tx(tx, company_id, bt.bank_account_id).await?;

    // (7) L'audit du geste. ⚠️ Pour un règlement client qui avait soldé la
    //     facture, six lignes au total, toutes au même acteur (Story 36-4,
    //     relevé des tests `INVOICE_UNRECONCILE_ACTIONS`,
    //     `crates/kesh-api/tests/reconciliation_e2e.rs`) : le délettrage de la
    //     pièce (`lettering.removed`, absent d'un règlement partiel), la
    //     contre-passation (`journal_entry.created` de l'inverse,
    //     `journal_entry.reversed`, un `lettering.created` par ligne libre d'un
    //     compte lettrable), `invoice.settlement_cancelled` et celle-ci ;
    //     chacune nomme son objet. Un simple détachement (`unlink_only`)
    //     n'écrit que celle-ci. Pour un
    //     règlement fournisseur (Story 30-1a, AC-a5), `supplierInvoiceId` est
    //     posé, `invoiceId` et `settlementId` restent nuls — contrat additif ;
    //     le geste appelé écrit `supplier_invoice.settlement_cancelled`.
    //     Story tva4b-4 (AC-14) : pour le paiement d'une cible de TVA,
    //     `vat_return.payment_cancelled` d'abord (constructeur de la cible, clés
    //     en `snake_case`, C-4-19), puis celle-ci, qui porte la clé additive
    //     `vatLiabilityTarget` (`null` pour les autres genres).
    if let Some(target) = paid_target {
        audit_log::insert_in_tx(
            tx,
            target.payment_cancelled_audit_entry(
                acteur.user_id,
                acteur.api_key_id,
                serde_json::json!({
                    "bank_transaction_id": bank_transaction_id,
                    "payment_entry_id": entry_id,
                    "reversal_journal_entry_id": reversal_journal_entry_id,
                }),
            ),
        )
        .await?;
    }
    let vat_liability_target = match kind {
        ReconciliationKind::VatLiability { target } => Some(serde_json::json!({
            "kind": target.code(),
            "id": target.id(),
        })),
        ReconciliationKind::InvoiceSettlement { .. }
        | ReconciliationKind::SupplierSettlement { .. }
        | ReconciliationKind::GroupedSettlement { .. }
        | ReconciliationKind::Entry => None,
    };
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            "reconciliation.cancelled",
            "bank_transaction",
            bank_transaction_id,
            Some(serde_json::json!({
                "kind": kind.code(),
                "matchedEntryId": entry_id,
                "reversalJournalEntryId": reversal_journal_entry_id,
                "unlinkOnly": unlink_only,
                "invoiceId": invoice_id,
                "settlementId": settlement_id,
                "supplierInvoiceId": supplier_invoice_id,
                "vatLiabilityTarget": vat_liability_target,
                "amount": bt.amount,
                "wasPreviouslyRejected": bt.auto_match_rejected_at.is_some(),
            })),
        ),
    )
    .await?;
    // (7 bis) Story 39-11c — les autres lignes d'un paiement groupé, remises en
    //     attente à l'étape (5 bis), chacune tracée sous le même acteur.
    for (sibling, _) in &siblings {
        audit_log::insert_in_tx(
            tx,
            NewAuditLogEntry::par(
                acteur,
                "reconciliation.cancelled",
                "bank_transaction",
                *sibling,
                Some(serde_json::json!({
                    "kind": kind.code(),
                    "matchedEntryId": entry_id,
                    "reversalJournalEntryId": reversal_journal_entry_id,
                    "unlinkOnly": false,
                    "groupedWith": bank_transaction_id,
                })),
            ),
        )
        .await?;
    }

    let bank_transaction = find(tx, company_id, bank_transaction_id, false).await?;
    // Story tva4b-4 (AC-15) — les faits de la cible, pour la réponse.
    let vat_liability_facts = match kind {
        ReconciliationKind::VatLiability { target } => {
            vat_liabilities::facts_of(tx, company_id, target).await?
        }
        ReconciliationKind::InvoiceSettlement { .. }
        | ReconciliationKind::SupplierSettlement { .. }
        | ReconciliationKind::GroupedSettlement { .. }
        | ReconciliationKind::Entry => None,
    };
    Ok(ReconciliationCancellation {
        bank_transaction,
        reversal_journal_entry_id,
        invoice_id,
        supplier_invoice_id,
        grouped_invoices: Vec::new(),
        kind,
        vat_liability_facts,
        transition_notices,
    })
}

/// Story 39-11c (amendement A-2) — prédicat SQL sur `bt` (une transaction
/// liée à l'écriture, son compte bancaire joint en `ba`) : `bt` est sur un
/// compte du **même compte de prestataire** (`provider`, `provider_account`)
/// que la transaction `?` qu'on dé-rapproche — une autre ligne d'un paiement
/// par carte Wise groupé. **Une** définition : l'exemption du rang 3
/// (`settlement_cancellation::settlement_entry_cancel_blocker`, la vue et le
/// geste) et l'étape (5 bis) de [`cancel_in_tx`] la lisent. Lien : un `?`,
/// l'identifiant de la transaction dé-rapprochée.
pub(crate) const PROVIDER_GROUP_SIBLING: &str = "EXISTS (SELECT 1 FROM bank_transactions u \
     JOIN bank_accounts ua ON ua.id = u.bank_account_id \
     WHERE u.id = ? AND ua.provider IS NOT NULL AND ua.provider_account IS NOT NULL \
       AND ba.provider = ua.provider AND ba.provider_account = ua.provider_account)";

/// Les **autres** transactions rapprochées de l'écriture `entry_id` qui sont
/// des lignes du même paiement de prestataire que `unlinking`
/// ([`PROVIDER_GROUP_SIBLING`]) : `(identifiant, compte bancaire)`, leurs lignes
/// verrouillées (`FOR UPDATE`, après une lecture ordinaire qui les désigne).
async fn provider_group_siblings(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    entry_id: i64,
    unlinking: i64,
) -> Result<Vec<(i64, i64)>, DbError> {
    let ids: Vec<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT bt.id FROM bank_transactions bt \
         JOIN bank_accounts ba ON ba.id = bt.bank_account_id \
         WHERE bt.company_id = ? AND bt.matched_entry_id = ? AND bt.id <> ? \
           AND bt.status = 'reconciled' AND {PROVIDER_GROUP_SIBLING} \
         ORDER BY bt.id"
    )))
    .bind(company_id)
    .bind(entry_id)
    .bind(unlinking)
    .bind(unlinking)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let row: Option<(i64, i64)> = sqlx::query_as(
            "SELECT id, bank_account_id FROM bank_transactions \
             WHERE id = ? AND company_id = ? AND matched_entry_id = ? AND status = 'reconciled' \
             FOR UPDATE",
        )
        .bind(id)
        .bind(company_id)
        .bind(entry_id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?;
        out.extend(row);
    }
    Ok(out)
}

/// Annule un rapprochement, transaction comprise — mince enveloppement de
/// [`cancel_in_tx`], sans verrou de compte ni rejeu (réservés à la route).
///
/// **Aucun appelant de production** : les tests seuls l'emploient ; la route
/// (`post_cancel_reconciliation`) appelle [`cancel_in_tx`] sous son verrou de
/// compte. Elle prend l'`acteur` entier, clé comprise (Story 36-4, #1131,
/// C-36-4-2), pour qu'aucun `None` positionnel ne fasse perdre la clé à un
/// appelant futur. Lit, comme la route, l'écriture liée et sa cible hors de
/// la transaction, avant de l'ouvrir ([`read_payment_outside_tx`]).
pub async fn cancel(
    pool: &MySqlPool,
    company_id: i64,
    bank_transaction_id: i64,
    acteur: Acteur,
) -> Result<ReconciliationCancellation, DbError> {
    let lu = read_payment_outside_tx(pool, company_id, bank_transaction_id).await?;
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    match cancel_in_tx(&mut tx, company_id, bank_transaction_id, acteur, None, lu).await {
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
