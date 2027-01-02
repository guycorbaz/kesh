//! Règlements d'une facture client — Story 24-2 (#371).
//!
//! ⚠️ **Le scoping multi-tenant passe par `company_id`, porté par la table
//! elle-même** (patron `invoice_reminders`, l'autre enfant récent de
//! `invoices`). Toute lecture le filtre explicitement : ne jamais se reposer sur
//! la seule jointure vers `invoices`.
//!
//! ⚠️ **Aucune fonction ici ne dit si une facture est soldée.** Le résiduel se
//! calcule depuis la comptabilité — cf. [`INVOICE_SETTLED_SUBQUERY_SQL`] — et
//! `paid_at` en est la **projection**, posée par l'appelant quand le solde
//! atteint zéro.

use rust_decimal::Decimal;

/// Colonnes de la table, dans l'ordre attendu par `FromRow`. Centralisées :
/// une colonne ajoutée sans passer par ici casse la compilation, pas le runtime.
const COLUMNS: &str = "id, company_id, invoice_id, journal_entry_id, amount, fee_amount, settled_on, \
     settlement_type, settlement_bank_account_id, settlement_account_id, \
     write_off_nature, write_off_vat, journal_entry_line_id, created_at";

use crate::entities::{InvoiceSettlement, NewInvoiceSettlement, NewJournalEntryLine};
use crate::errors::{ClaimSide, DbError, SettlementAccountRole, map_db_error};
use crate::repositories::invoices::line_ttc_selon_regle_sql;

/// Forme **scalaire par facture** du total réglé — sous-requête corrélée.
/// **Prérequis : alias `i` sur `invoices`.**
///
/// Miroir exact de [`INVOICE_SETTLED_DERIVED_JOIN_SQL`], qui en est la forme
/// agrégée. Les deux doivent rester d'accord : c'est ce que vérifie le test de
/// parité (`tests/invoice_amount_due_parity.rs`).
///
/// ⚠️ Même discipline que `INVOICE_TTC_SUBQUERY_SQL` (`invoices.rs`) : la forme
/// corrélée sert **une** facture, jamais une liste — elle y serait ré-évaluée
/// par ligne, c'est-à-dire un N+1 déguisé en SQL.
pub const INVOICE_SETTLED_SUBQUERY_SQL: &str =
    "(SELECT COALESCE(SUM(s.amount), 0) FROM invoice_settlements s WHERE s.invoice_id = i.id)";

/// Forme **agrégat multi-factures** du total réglé — table dérivée à joindre
/// (alias `st`), puis `COALESCE(st.settled, 0)` côté requête externe.
/// **Prérequis : alias `i` sur `invoices`.**
pub const INVOICE_SETTLED_DERIVED_JOIN_SQL: &str = "LEFT JOIN (SELECT invoice_id, SUM(amount) AS settled \
     FROM invoice_settlements GROUP BY invoice_id) st ON st.invoice_id = i.id";

/// Forme **scalaire par facture** de l'avoir émis, **TTC** — `0` s'il n'y en
/// a pas. **Prérequis : alias `i` sur `invoices`.**
///
/// ⛔ **TTC, selon la règle de l'avoir** (par ligne pour `per_line`, par taux pour
/// `per_rate`, Story 85-3) — la grandeur que l'écriture de l'avoir porte au crédit
/// de la créance (`credit_notes::generate_credit_note_journal_lines` :
/// `total_ht + total_vat`, la TVA contre-passée étant celle du pied de la facture).
/// Le résiduel soustrait ce terme d'un TTC : il doit être dans la même unité.
/// **Jamais `credit_notes.total_amount`**, qui est **HT** (miroir de
/// `invoices.total_amount`) : le lire ici laissait la TVA d'une facture
/// créditée en reste dû (#455, Story 25-4-a).
///
/// ⚠️ **Seul un avoir `issued` compte.** Les statuts sont
/// `draft / issued / cancelled` (`chk_credit_notes_status`) : un brouillon n'a
/// pas d'écriture et n'éteint donc rien. `credit_notes.invoice_id` est
/// `NOT NULL UNIQUE` — au plus un avoir par facture, la somme est donc une
/// commodité de forme, pas un cumul réel.
///
/// ⛔ **Arrondi figé de l'avoir compris** (Story 25-4-c4-a, #494) : l'avoir
/// recopie `rounding_amount` de sa facture, si bien qu'un avoir total éteint
/// exactement le TTC arrondi. Le terme d'arrondi se somme sur `credit_notes`,
/// **hors** de la somme des lignes — qui le compterait une fois par ligne.
///
/// Story 85-3 (AC-6, AC-13) : la TVA suit la règle de l'avoir (`cn.vat_rounding`,
/// recopiée de sa facture), par [`line_ttc_selon_regle_sql!`].
pub const INVOICE_CREDITED_SUBQUERY_SQL: &str = concat!(
    "((SELECT COALESCE(SUM(",
    line_ttc_selon_regle_sql!(
        "cn.vat_rounding",
        "credit_note_lines",
        "cl",
        "cl.",
        "credit_note_id"
    ),
    "), 0) FROM credit_note_lines cl \
     INNER JOIN credit_notes cn ON cn.id = cl.credit_note_id \
     WHERE cn.invoice_id = i.id AND cn.status = 'issued') \
     + (SELECT COALESCE(SUM(cn.rounding_amount), 0) FROM credit_notes cn \
     WHERE cn.invoice_id = i.id AND cn.status = 'issued'))"
);

/// Le TTC **par avoir**, forme jointe (Story 90-1, #1874) : `LEFT JOIN` de la
/// table dérivée `cl_ttc` (somme des lignes TTC de chaque avoir, arrondies par
/// ligne par `line_ttc_sql!`). **Prérequis : alias `cn` sur `credit_notes`.**
/// À lire avec [`credit_note_ttc_sql!`], qui y ajoute l'arrondi recopié.
///
/// Une macro et non une constante : `concat!` n'assemble que des littéraux.
/// Source unique de [`INVOICE_CREDITED_DERIVED_JOIN_SQL`] (avoir émis d'une
/// facture) et de la projection `total_ttc` de `credit_notes::list` (liste des
/// avoirs) : les deux formes ne peuvent pas diverger.
///
/// Story 85-3 (AC-6) : la dérivée joint l'en-tête de l'avoir (`hc`) pour lire sa
/// règle ; `cl_ttc.ttc` est le TTC des lignes selon cette règle.
macro_rules! credit_note_ttc_derived_sql {
    () => {
        concat!(
            "LEFT JOIN (SELECT cl.credit_note_id, SUM(",
            $crate::repositories::invoices::line_ttc_selon_regle_sql!(
                "hc.vat_rounding",
                "credit_note_lines",
                "cl",
                "cl.",
                "credit_note_id"
            ),
            ") AS ttc FROM credit_note_lines cl INNER JOIN credit_notes hc \
             ON hc.id = cl.credit_note_id GROUP BY cl.credit_note_id) cl_ttc \
             ON cl_ttc.credit_note_id = cn.id"
        )
    };
}
pub(crate) use credit_note_ttc_derived_sql;

/// Le TTC d'un avoir sur la table de [`credit_note_ttc_derived_sql!`] :
/// lignes TTC + arrondi recopié de la facture (Story 25-4-c4-a), ajouté **hors**
/// de la somme des lignes. ⛔ `COALESCE` : un avoir sans ligne garde son arrondi.
macro_rules! credit_note_ttc_sql {
    () => {
        "(COALESCE(cl_ttc.ttc, 0) + cn.rounding_amount)"
    };
}
pub(crate) use credit_note_ttc_sql;

/// Forme **agrégat multi-factures** de l'avoir émis, **TTC** — table dérivée
/// à joindre (alias `cnt`), puis `COALESCE(cnt.credited, 0)` côté requête
/// externe. **Prérequis : alias `i` sur `invoices`.**
///
/// Miroir exact de [`INVOICE_CREDITED_SUBQUERY_SQL`] — même unité, même
/// arrondi ; les deux sont tenues d'accord par le test de parité
/// (`tests/invoice_amount_due_parity.rs`).
///
/// L'arrondi figé de l'avoir (Story 25-4-c4-a) s'ajoute **par avoir**, après la
/// somme de ses lignes (table dérivée `cl_ttc`), puis se somme par facture.
/// ⛔ `LEFT JOIN` + `COALESCE` : un avoir sans ligne garde son arrondi, comme dans
/// la forme scalaire — un `INNER JOIN` l'écarterait d'une seule des deux formes
/// (revue de code P1 de la 25-4-c4-a).
pub const INVOICE_CREDITED_DERIVED_JOIN_SQL: &str = concat!(
    "LEFT JOIN (SELECT cn.invoice_id, SUM(",
    credit_note_ttc_sql!(),
    ") AS credited FROM credit_notes cn ",
    credit_note_ttc_derived_sql!(),
    " WHERE cn.status = 'issued' GROUP BY cn.invoice_id) cnt ON cnt.invoice_id = i.id"
);

/// Les trois tables dérivées du **reste dû sous forme jointe** — TTC (`lt`),
/// avoir émis (`cnt`), réglé (`st`) — à placer après `FROM invoices i …`
/// (Story 25-4-b1, #416). **Prérequis : alias `i` sur `invoices`.**
///
/// ⛔ Forme des **listes et agrégats** : la forme scalaire
/// ([`amount_due`]) y serait réévaluée par ligne — un N+1 déguisé (24-2, D3).
/// Les deux formes sont tenues d'accord par `tests/invoice_amount_due_parity.rs`.
///
/// Une fonction et non une constante : les trois jointures sont elles-mêmes des
/// constantes, que `concat!` ne sait pas assembler.
pub fn amount_due_derived_joins() -> String {
    format!(
        "{} {INVOICE_CREDITED_DERIVED_JOIN_SQL} {INVOICE_SETTLED_DERIVED_JOIN_SQL}",
        crate::repositories::invoices::INVOICE_TTC_DERIVED_JOIN_SQL
    )
}

/// Le **reste dû** d'une ligne, sur les tables de
/// [`amount_due_derived_joins`] : `TTC − avoir émis − Σ règlements`, trois
/// termes TTC. Miroir exact de [`amount_due`]. ⛔ Ne pas le réécrire à la main
/// dans une requête : c'est ainsi que les agrégats ont sommé le TTC pendant
/// un mois après la 24-2 (#416).
pub const INVOICE_AMOUNT_DUE_DERIVED_SQL: &str = "(COALESCE(lt.ttc, 0) + i.rounding_amount - COALESCE(cnt.credited, 0) - COALESCE(st.settled, 0))";

/// Le **total réglé** d'une ligne, sur les tables de [`amount_due_derived_joins`].
pub const INVOICE_AMOUNT_SETTLED_DERIVED_SQL: &str = "COALESCE(st.settled, 0)";

// ---------------------------------------------------------------------------
// Story 25-4-c3-b (#476) — le reste dû au centime, et l'écart d'arrondi
// ---------------------------------------------------------------------------

/// Le reste dû **au centime** — la seule définition (AC 1).
///
/// `line_total` porte quatre décimales, la TVA seule est arrondie à deux : le
/// reste dû calculé ([`amount_due`], [`INVOICE_AMOUNT_DUE_DERIVED_SQL`]) peut
/// valoir 10.0050, alors que la QR, les rappels et le dialogue réclament 10.01.
/// Toute comparaison d'un paiement au reste dû, et tout affichage de ce reste,
/// passe par ici.
///
/// ⛔ Le reste dû **calculé** n'est jamais arrondi : seules les comparaisons et
/// l'affichage le sont. Et la stratégie n'est pas recopiée : c'est celle de
/// [`kesh_core::types::Money::round_to_centimes`] (`MidpointAwayFromZero`).
pub fn amount_due_to_centime(raw: Decimal) -> Decimal {
    kesh_core::types::Money::new(raw)
        .round_to_centimes()
        .amount()
}

/// Ce que devient un paiement face au reste dû **brut** (AC 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaymentAgainstDue {
    /// Règlement au montant payé, deux lignes : partiel, ou solde exact quand le
    /// paiement égale le reste brut.
    Ordinary,
    /// Le paiement égale le reste **arrondi**, qui diffère du brut : le règlement
    /// s'enregistre au **brut** — le reste dû tombe à zéro exactement — et
    /// `paid − raw_due` passe en troisième ligne, sur le compte de différences
    /// d'arrondi.
    SettlesWithRounding { raw_due: Decimal },
    /// Règlement **avec frais de rappel** (Story 67-1a, règle 3) : le paiement
    /// dépasse le reste dû, l'excédent sur le reste **arrondi** (`fee`, au plus les
    /// frais non annulés) va au produit. Le règlement s'enregistre au **brut**
    /// (`settled`) — le reste dû tombe à zéro exactement — et l'éventuel écart
    /// d'arrondi `arrondi − brut` passe sur le compte de différences d'arrondi :
    /// l'écriture porte alors quatre lignes (règle 4).
    SettlesWithFees { settled: Decimal, fee: Decimal },
    /// Trop-perçu : refusé, jamais écrit.
    Overpayment,
}

/// Classe un paiement contre le reste dû brut (AC 3), dans cet ordre :
///
/// 1. `paid == arrondi` et `arrondi != brut` → [`PaymentAgainstDue::SettlesWithRounding`],
///    y compris quand l'arrondi est **inférieur** au brut (10.00 sur 10.004) ;
/// 2. `paid > brut` : **avec frais** (`fees` > 0, reste arrondi > 0) et
///    `arrondi < paid ≤ arrondi + fees` → [`PaymentAgainstDue::SettlesWithFees`]
///    (Story 67-1a, règle 3 : excédent = `paid − arrondi`, au produit) ; sinon
///    [`PaymentAgainstDue::Overpayment`] ;
/// 3. sinon → [`PaymentAgainstDue::Ordinary`].
///
/// `fees` : les frais de rappel **non annulés cumulés, tous niveaux** (un niveau
/// ré-émis compte une fois, `invoice_reminders::sum_fees_deduped`). `0` quand la
/// facture n'a aucun rappel : le comportement d'avant la story. Un paiement
/// `paid ≤ brut` reste un paiement ordinaire même quand des frais sont dus : il
/// s'impute d'abord sur la facture (D9).
///
/// ⛔ **Les deux bornes.** Comparer à l'arrondi seul laissait un paiement
/// **strictement entre** le brut et l'arrondi (10.008 sur 10.0050) passer en
/// partiel : le reste dû devenait négatif, `paid_at` se posait sans écart, et la
/// créance restait créditrice (validation P1 de la story, F1).
///
/// Un reste brut nul ou négatif, ou inférieur au demi-centime (arrondi nul),
/// refuse tout paiement positif en trop-perçu — limite connue, #490.
///
/// Réciproque : [`least_due_without_overpayment`] — la proposition de la
/// réconciliation ne charge que les factures que cette fonction ne classe pas
/// en trop-perçu (#665).
pub fn classify_payment(paid: Decimal, raw_due: Decimal, fees: Decimal) -> PaymentAgainstDue {
    let rounded = amount_due_to_centime(raw_due);
    if paid == rounded && rounded != raw_due {
        PaymentAgainstDue::SettlesWithRounding { raw_due }
    } else if paid > raw_due {
        // Règle 3 : l'excédent sur le reste ARRONDI, borné par les frais. Un reste
        // arrondi nul (facture soldée, reste sous le demi-centime) n'a rien à
        // régler : pas de règlement de frais seuls (`amount > 0`, CHECK).
        if fees > Decimal::ZERO
            && rounded > Decimal::ZERO
            && paid > rounded
            && paid - rounded <= fees
        {
            PaymentAgainstDue::SettlesWithFees {
                settled: raw_due,
                fee: paid - rounded,
            }
        } else {
            PaymentAgainstDue::Overpayment
        }
    } else {
        PaymentAgainstDue::Ordinary
    }
}

/// Le demi-centime, `0.005` — l'écart le plus grand entre un reste brut à
/// quatre décimales et son arrondi au centime qui ne fait pas un trop-perçu.
/// `Decimal::from_parts` parce qu'elle est `const` (`Decimal::new` ne l'est
/// pas, et `dec!` n'est disponible qu'en test).
pub const HALF_CENTIME: Decimal = Decimal::from_parts(5, 0, 0, false, 3);

/// Le plus petit reste dû **brut** contre lequel un paiement `paid` n'est
/// **pas** un trop-perçu : `paid − 0.005` (Story 29-6, #665).
///
/// **Qui la lit** : la borne basse du reste dû de
/// [`crate::repositories::reconciliation::find_unpaid_invoices_for_window`] —
/// la proposition ne charge ainsi que les factures que l'acceptation
/// ([`classify_payment`]) admet. La valeur est calculée ici et **liée** à la
/// requête : la règle de l'arrondi garde une seule définition, pas de `ROUND`
/// en SQL.
///
/// **Démonstration** — pour `R` le reste brut :
/// `classify_payment(P, R) == Overpayment` ⇔ `P > R` et non
/// (`P = arrondi(R)` et `arrondi(R) ≠ R`). L'arrondi est `MidpointAwayFromZero`
/// au centime ([`amount_due_to_centime`]) : pour `R ≥ 0`,
/// `arrondi(R) = P` ⇔ `R ∈ [P − 0.005 ; P + 0.005[`. Sur `R < P`, l'égalité
/// `arrondi(R) = P` vaut donc exactement pour `R ∈ [P − 0.005 ; P[`, où
/// `arrondi(R) ≠ R` est vrai (`R` n'est pas au centime `P`). Reste :
/// `Overpayment` ⇔ `R < P − 0.005`. Pour `R < 0`, `R < P − 0.005` aussi, et
/// `classify_payment` rend `Overpayment` : l'équivalence tient.
///
/// **Précondition** : `paid > 0`, au centime — la colonne
/// `bank_transactions.amount` est `DECIMAL(18,2)`, et la proposition ne cherche
/// de facture que pour un crédit. Hors précondition, l'équivalence n'est pas
/// promise. Le test `least_due_without_overpayment_is_the_exact_overpayment_bound`
/// tient le lien entre les deux fonctions sur une grille au dix-millième.
pub fn least_due_without_overpayment(paid: Decimal) -> Decimal {
    paid - HALF_CENTIME
}

/// La part de **frais de rappel** d'un règlement : le compte de produit qui la
/// reçoit et son montant, strictement positif (Story 67-1a, D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeeLine {
    pub account_id: i64,
    pub amount: Decimal,
}

/// Les lignes de l'écriture d'un règlement (AC 3) : débit de la contrepartie du
/// montant **payé**, crédit de la créance du montant **réglé**, et — s'ils
/// diffèrent — l'écart sur `rounding_account_id` : au **crédit** si le paiement
/// dépasse le réglé, au **débit** sinon. Équilibrée par construction, sans ligne
/// à zéro (`chk_jel_debit_credit_exclusive`).
///
/// Un écart sans compte d'arrondi est une erreur de l'appelant
/// ([`DbError::Invariant`]) : c'est à lui d'avoir obtenu le compte, ou refusé.
///
/// Si le compte d'arrondi est aussi la contrepartie (compte interne choisi au
/// règlement), l'écriture porte deux lignes sur le même compte : équilibrée,
/// comptablement exacte, laissée telle quelle (revue P1 de la 25-4-c3-b).
///
/// Story 67-1a : un règlement **avec frais** ajoute au crédit la part de frais sur
/// son compte de produit (`fee`), entre la créance et l'écart d'arrondi ; l'écart
/// est alors `payé − réglé − frais`. Sans frais, l'écriture est celle d'avant.
pub fn settlement_journal_lines(
    counterparty_account_id: i64,
    receivable_account_id: i64,
    paid: Decimal,
    settled: Decimal,
    rounding_account_id: Option<i64>,
    fee: Option<FeeLine>,
) -> Result<Vec<NewJournalEntryLine>, DbError> {
    let mut lines = vec![
        NewJournalEntryLine {
            account_id: counterparty_account_id,
            debit: paid,
            credit: Decimal::ZERO,
            project_id: None,
            // Story 37-3a (AC-5) : les chemins automatiques n'écrivent qu'en CHF.
            foreign: None,
            vat: None,
        },
        NewJournalEntryLine {
            account_id: receivable_account_id,
            debit: Decimal::ZERO,
            credit: settled,
            project_id: None,
            foreign: None,
            vat: None,
        },
    ];
    let mut fee_amount = Decimal::ZERO;
    if let Some(fee) = fee {
        if fee.amount <= Decimal::ZERO {
            return Err(DbError::Invariant(format!(
                "règlement : la part de frais ({}) n'est pas positive",
                fee.amount
            )));
        }
        fee_amount = fee.amount;
        lines.push(NewJournalEntryLine {
            account_id: fee.account_id,
            debit: Decimal::ZERO,
            credit: fee.amount,
            project_id: None,
            foreign: None,
            vat: None,
        });
    }
    let gap = paid - settled - fee_amount;
    if !gap.is_zero() {
        let account_id = rounding_account_id.ok_or_else(|| {
            DbError::Invariant("écart d'arrondi sans compte de différences d'arrondi".into())
        })?;
        lines.push(NewJournalEntryLine {
            account_id,
            debit: if gap < Decimal::ZERO {
                -gap
            } else {
                Decimal::ZERO
            },
            credit: if gap > Decimal::ZERO {
                gap
            } else {
                Decimal::ZERO
            },
            project_id: None,
            foreign: None,
            vat: None,
        });
    }
    Ok(lines)
}

/// Les lignes de l'écriture d'un **solde** (Story 25-4-d2a, #384) : débit du
/// compte de la nature `arrondi(amount) − Σ TVA`, débit de la TVA par taux
/// (une ligne par part, chacune sur le compte de TVA **que la vente a crédité**
/// pour ce taux, Story 85-1), crédit de la créance
/// `amount` — le reste **exact**, qui peut porter quatre décimales.
///
/// La **fraction de centime** (`amount − arrondi(amount)`, un demi-centime au
/// plus) va au compte de différences d'arrondi `rounding_account_id`, au débit
/// si elle est positive, au crédit sinon — même convention que le règlement au
/// centime ([`settlement_journal_lines`]) : un compte de charge ou de produit ne
/// reçoit pas de fraction de centime. Équilibrée par construction ; le reliquat
/// de centimes du prorata reste sur le compte de la nature.
///
/// ⛔ Garde `Σ TVA < amount` → [`DbError::Invariant`] : le débit du compte de la
/// nature doit rester strictement positif (`chk_jel_debit_credit_exclusive`).
/// Inatteignable par le prorata ([`kesh_core::accounting::vat::write_off_vat_shares`]),
/// elle protège la fonction de ce qu'on lui passe. Chaque part porte son compte
/// ([`PartDeSolde`]) : une part sans compte est irreprésentable.
///
/// Story 85-5 (AC-6) : une part **codée** porte ses attributs de TVA (code de la
/// vente, rôle lu sur la ligne de TVA de la vente, groupe propre à l'écriture du
/// solde, base déclarée = la base de la part) ; la ligne de la nature et la
/// fraction de centime restent sans code (C-5-1). C'est aussi la forme du
/// **repli recodé** du correctif #2167 (document non codé, vente recodée) : les
/// parts du repli portent les attributs de la ligne de TVA de la vente de leur
/// taux, comptes, montants et ordre inchangés.
///
/// Story 85-5, revue de code P1 (H1, C-5-21) : `bases_codees` — la base d'une
/// part **sans TVA** (exportation, prestation à l'étranger, exclue), en **ligne
/// de base codée au débit du compte de la nature**, prélevée sur son débit, pour
/// que le formulaire réduise le chiffre de la vente. Vide pour le repli et pour
/// une nature de type charge (l'appelant décide). Le reste du débit de la
/// nature, s'il en reste, demeure une ligne sans code.
pub fn write_off_journal_lines(
    nature_account_id: i64,
    receivable_account_id: i64,
    rounding_account_id: Option<i64>,
    amount: Decimal,
    vat_shares: &[PartDeSolde],
    bases_codees: &[BaseDeSolde],
) -> Result<Vec<NewJournalEntryLine>, DbError> {
    let total_vat: Decimal = vat_shares.iter().map(|p| p.share.vat_amount).sum();
    if total_vat >= amount {
        return Err(DbError::Invariant(format!(
            "solde : la TVA corrigée ({total_vat}) atteint le montant soldé ({amount})"
        )));
    }
    // La fraction de centime sort du compte de la nature — sauf quand celui-ci
    // EST le compte de différences d'arrondi (nature `rounding`) : elle y reste.
    let gap = amount - amount_due_to_centime(amount);
    let separate_gap = !gap.is_zero() && rounding_account_id != Some(nature_account_id);
    let nature_debit = if separate_gap {
        amount - gap - total_vat
    } else {
        amount - total_vat
    };
    // Un reste inférieur au demi-centime (0.0040) s'arrondit à zéro : il n'y a
    // rien à imputer à la nature, tout le reste est une fraction de centime et
    // va au compte d'arrondi (#490 — revue de code P2). Le cas « débit nul sans
    // écart séparé » est inatteignable — il vaudrait `total_vat == amount`,
    // déjà refusé plus haut — et gardé par défense (revue de code P3).
    if nature_debit < Decimal::ZERO || (nature_debit.is_zero() && !separate_gap) {
        return Err(DbError::Invariant(format!(
            "solde : le débit du compte de la nature ({nature_debit}) n'est pas positif"
        )));
    }
    // Les bases codées des parts sans TVA sont prélevées sur le débit de la
    // nature ; elles ne peuvent pas le dépasser.
    let total_bases: Decimal = bases_codees.iter().map(|b| b.montant).sum();
    let reste_de_la_nature = nature_debit - total_bases;
    if reste_de_la_nature < Decimal::ZERO || bases_codees.iter().any(|b| b.montant <= Decimal::ZERO)
    {
        return Err(DbError::Invariant(format!(
            "solde : les bases codées ({total_bases}) dépassent le débit de la nature \
             ({nature_debit}) ou ne sont pas positives"
        )));
    }
    let mut lines = Vec::new();
    lines.extend(bases_codees.iter().map(|b| NewJournalEntryLine {
        account_id: nature_account_id,
        debit: b.montant,
        credit: Decimal::ZERO,
        project_id: None,
        foreign: None,
        vat: Some(b.vat.clone()),
    }));
    if !reste_de_la_nature.is_zero() {
        lines.push(NewJournalEntryLine {
            account_id: nature_account_id,
            debit: reste_de_la_nature,
            credit: Decimal::ZERO,
            project_id: None,
            foreign: None,
            vat: None,
        });
    }
    if separate_gap {
        let account_id = rounding_account_id.ok_or_else(|| {
            DbError::Invariant(
                "solde : fraction de centime sans compte de différences d'arrondi".into(),
            )
        })?;
        lines.push(NewJournalEntryLine {
            account_id,
            debit: if gap > Decimal::ZERO {
                gap
            } else {
                Decimal::ZERO
            },
            credit: if gap < Decimal::ZERO {
                -gap
            } else {
                Decimal::ZERO
            },
            project_id: None,
            foreign: None,
            vat: None,
        });
    }
    lines.extend(vat_shares.iter().map(|p| NewJournalEntryLine {
        account_id: p.account_id,
        debit: p.share.vat_amount,
        credit: Decimal::ZERO,
        project_id: None,
        foreign: None,
        vat: p.vat.clone(),
    }));
    lines.push(NewJournalEntryLine {
        account_id: receivable_account_id,
        debit: Decimal::ZERO,
        credit: amount,
        project_id: None,
        foreign: None,
        vat: None,
    });
    Ok(lines)
}

/// Une part de TVA d'un solde, avec le compte qu'elle débite (Story 85-1 : le
/// compte de TVA de la vente) et, pour une part codée, ses attributs de TVA
/// (Story 85-5, AC-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartDeSolde {
    /// La part (taux, base, TVA, code).
    pub share: kesh_core::accounting::vat::VatRateShare,
    /// Le compte de TVA débité.
    pub account_id: i64,
    /// Les attributs de la ligne de TVA, `None` pour une part non codée.
    pub vat: Option<kesh_core::accounting::vat_lines::LineVat>,
}

/// La base d'une part **sans TVA** d'un solde codé, écrite en ligne de base
/// codée au débit du compte de la nature (Story 85-5, revue de code P1, H1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseDeSolde {
    /// La base de la part, au centime, strictement positive.
    pub montant: Decimal,
    /// Les attributs : code de la vente, rôle `base`, groupe propre à l'écriture.
    pub vat: kesh_core::accounting::vat_lines::LineVat,
}

/// La ventilation figée d'un solde, telle que persistée en `write_off_vat` :
/// `[{ratePercent, baseHt, vatAmount, vatCodeId?}]`, montants en chaînes
/// décimales ; `vatCodeId` (nombre) seulement pour une part codée (Story 85-5,
/// AC-8 : clé additive, la forme d'avant reste lisible par un lecteur ancien).
pub fn write_off_vat_json(
    shares: &[kesh_core::accounting::vat::VatRateShare],
) -> serde_json::Value {
    serde_json::Value::Array(
        shares
            .iter()
            .map(|s| {
                let mut v = serde_json::json!({
                    "ratePercent": s.rate_percent.to_string(),
                    "baseHt": s.base_ht.to_string(),
                    "vatAmount": s.vat_amount.to_string(),
                });
                if let (Some(code), Some(o)) = (s.vat_code_id, v.as_object_mut()) {
                    o.insert("vatCodeId".into(), code.into());
                }
                v
            })
            .collect(),
    )
}

/// Relit la ventilation figée d'un solde (`write_off_vat`), telle que l'écrit
/// [`write_off_vat_json`] — la forme ne vit qu'ici (Story 25-4-d2c, #384).
/// Lit l'ancienne forme (sans `vatCodeId`, part non codée) et la neuve (Story
/// 85-5, AC-8).
///
/// Une forme fausse — pas un tableau, clé de montant absente, valeur non chaîne,
/// décimal illisible, `vatCodeId` présent mais non entier — est une **erreur**
/// (message décrivant le défaut), jamais un zéro : la syntaxe JSON, elle, est
/// garantie par la contrainte `json_valid` de la base.
pub fn parse_write_off_vat(
    value: &serde_json::Value,
) -> Result<Vec<kesh_core::accounting::vat::VatRateShare>, String> {
    let items = value
        .as_array()
        .ok_or_else(|| format!("write_off_vat n'est pas un tableau : {value}"))?;
    items
        .iter()
        .map(|item| {
            let field = |key: &str| -> Result<Decimal, String> {
                let raw = item.get(key).and_then(|v| v.as_str()).ok_or_else(|| {
                    format!("write_off_vat : clé « {key} » absente ou non chaîne dans {item}")
                })?;
                raw.parse::<Decimal>()
                    .map_err(|e| format!("write_off_vat : « {key} » illisible ({raw}) : {e}"))
            };
            let vat_code_id = match item.get("vatCodeId") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(v.as_i64().ok_or_else(|| {
                    format!("write_off_vat : « vatCodeId » non entier dans {item}")
                })?),
            };
            Ok(kesh_core::accounting::vat::VatRateShare {
                rate_percent: field("ratePercent")?,
                base_ht: field("baseHt")?,
                vat_amount: field("vatAmount")?,
                vat_code_id,
            })
        })
        .collect()
}

/// Enregistre un règlement dans la transaction courante.
///
/// ⚠️ **Ne pose PAS `paid_at`** : c'est à l'appelant de le faire, et seulement
/// si le résiduel atteint zéro. Séparer les deux gestes est délibéré — le
/// premier est un fait comptable, le second une conclusion qu'on en tire.
pub async fn create_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    new: NewInvoiceSettlement,
) -> Result<InvoiceSettlement, DbError> {
    // ⚠️ Le mode et sa contrepartie sortent du MÊME `SettlementChoice` — les
    // dissocier rouvrirait la possibilité d'un `bank_transfer` sans compte
    // bancaire, que `chk_invoice_settlements_counterparty` refuse de toute
    // façon, mais en 500 plutôt qu'en erreur métier.
    let (bank_account_id, account_id) = new.kind.counterparty_refs();
    // Story 25-4-d2a : nature et ventilation, ssi c'est un solde
    // (`chk_invoice_settlements_write_off_nature`).
    let (nature, vat) = match &new.kind {
        crate::entities::SettlementKind::WriteOff { nature, vat, .. } => {
            (Some(nature.as_str()), Some(vat.clone()))
        }
        crate::entities::SettlementKind::Choice(_) => (None, None),
    };
    let id: u64 = sqlx::query(
        "INSERT INTO invoice_settlements \
         (company_id, invoice_id, journal_entry_id, amount, fee_amount, settled_on, \
          settlement_type, settlement_bank_account_id, settlement_account_id, \
          write_off_nature, write_off_vat, journal_entry_line_id) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new.company_id)
    .bind(new.invoice_id)
    .bind(new.journal_entry_id)
    .bind(new.amount)
    .bind(new.fee_amount)
    .bind(new.settled_on)
    .bind(new.kind.type_str())
    .bind(bank_account_id)
    .bind(account_id)
    .bind(nature)
    .bind(vat)
    .bind(new.journal_entry_line_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .last_insert_id();

    sqlx::query_as::<_, InvoiceSettlement>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM invoice_settlements WHERE id = ?"
    )))
    .bind(id as i64)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Les règlements d'une facture, du plus ancien au plus récent.
pub async fn list_for_invoice<'e, E>(
    executor: E,
    company_id: i64,
    invoice_id: i64,
) -> Result<Vec<InvoiceSettlement>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, InvoiceSettlement>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM invoice_settlements WHERE company_id = ? AND invoice_id = ? \
         ORDER BY settled_on ASC, id ASC"
    )))
    .bind(company_id)
    .bind(invoice_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// L'expression **scalaire par facture** du reste dû — `TTC − avoir émis −
/// Σ règlements`, trois sous-requêtes corrélées, **prérequis : alias `i` sur
/// `invoices`**. Celle d'[`amount_due`], écrite une fois ; la vue des postes
/// ouverts (Story 15-1b, AC8) l'emploie pour les factures d'une page, où les
/// tables dérivées de [`amount_due_derived_joins`] agrégeraient des tables
/// entières (`EXPLAIN` mesuré : `credit_note_lines` lue en entier). Miroir de
/// [`INVOICE_AMOUNT_DUE_DERIVED_SQL`], tenu d'accord par
/// `tests/invoice_amount_due_parity.rs` (par [`amount_due`]).
pub fn amount_due_scalar_sql() -> String {
    format!(
        "({} - {INVOICE_CREDITED_SUBQUERY_SQL} - {INVOICE_SETTLED_SUBQUERY_SQL})",
        crate::repositories::invoices::INVOICE_TTC_SUBQUERY_SQL
    )
}

/// Ce qui reste dû sur une facture : `TTC − avoir émis − Σ règlements`.
///
/// ⛔ **Trois termes TTC.** Le TTC de la facture et celui de l'avoir suivent la
/// règle de leur pièce par la même formule (`line_ttc_selon_regle_sql!`) ; les
/// règlements sont des montants encaissés, donc TTC par nature.
///
/// ⚠️ **Calculé, jamais stocké.** C'est la seule source de vérité du « combien
/// reste-t-il ? », et elle est adossée aux mêmes données que le grand livre.
///
/// Peut être **négatif** si un trop-perçu a été enregistré — ce que
/// l'encaissement refuse d'écrire, mais qu'un import ou une correction manuelle
/// pourrait produire. L'appelant qui affiche ce montant doit donc le traiter
/// comme une anomalie visible, pas l'écrêter à zéro : masquer un solde
/// créditeur, c'est reproduire le défaut que cette vague corrige.
pub async fn amount_due<'e, E>(executor: E, invoice_id: i64) -> Result<Decimal, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_scalar::<_, Decimal>(sqlx::AssertSqlSafe(format!(
        "SELECT {} FROM invoices i WHERE i.id = ?",
        amount_due_scalar_sql()
    )))
    .bind(invoice_id)
    .fetch_one(executor)
    .await
    .map_err(map_db_error)
}

/// Total déjà réglé sur une facture — `0` s'il n'y a aucun règlement.
///
/// Distinct d'[`amount_due`] à dessein : l'un dit ce qui est entré, l'autre ce
/// qui manque. Les afficher tous les deux évite au lecteur de faire la
/// soustraction de tête, et rend visible le cas « avoir sans encaissement ».
pub async fn amount_settled<'e, E>(executor: E, invoice_id: i64) -> Result<Decimal, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_scalar::<_, Decimal>(sqlx::AssertSqlSafe(format!(
        "SELECT {INVOICE_SETTLED_SUBQUERY_SQL} FROM invoices i WHERE i.id = ?"
    )))
    .bind(invoice_id)
    .fetch_one(executor)
    .await
    .map_err(map_db_error)
}

/// La part de **frais de rappel encaissée** d'une facture : `Σ fee_amount` de ses
/// règlements (Story 67-1a, D12). Un règlement annulé disparaît (la ligne est retirée
/// avec son écriture) : la somme n'a pas à les écarter. Scopé société.
pub async fn collected_fees<'e, E>(
    executor: E,
    company_id: i64,
    invoice_id: i64,
) -> Result<Decimal, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(fee_amount), 0) FROM invoice_settlements \
         WHERE company_id = ? AND invoice_id = ?",
    )
    .bind(company_id)
    .bind(invoice_id)
    .fetch_one(executor)
    .await
    .map_err(map_db_error)
}

// ---------------------------------------------------------------------------
// Story 15-6a (#473, #523) — les comptes de la vente, lus sur son écriture
// ---------------------------------------------------------------------------

/// Le compte de **créance** d'une facture, lu sur son **écriture de vente** —
/// jamais sur les réglages (Story 15-6a, #473).
///
/// ⛔ **La créance se lit sur l'écriture de vente, jamais sur les réglages.**
/// Les réglages disent quel compte la *prochaine* facture débitera ; une
/// facture déjà validée a débité le compte que portait son écriture, et tout
/// geste qui la solde — règlement, solde du reste, encaissement par
/// rapprochement, avoir — doit créditer **ce** compte-là, pour qu'il revienne
/// à zéro quoi qu'il soit arrivé à la configuration entre-temps.
///
/// La créance est la **première** ligne au débit de l'écriture — d'où
/// `ORDER BY jel.id LIMIT 1`. Pas la **seule** : un arrondi à 5 centimes
/// **négatif** (Story 25-4-c4-a) ajoute une ligne de débit, toujours **après**
/// elle (`invoices::generate_invoice_journal_lines_rounded`). L'ordre est celui
/// de `jel.id`, qui suit l'ordre d'insertion des lignes ; une écriture
/// enregistrée ne se modifie plus (gardes de `journal_entries::update` et
/// `delete_in_tx` sur une écriture possédée par une pièce).
///
/// Portée par `je.company_id` (anti-IDOR) : une écriture d'une autre société
/// rend `None`, comme une écriture sans ligne de débit. Chaque appelant garde
/// **son** refus pour `None` (`DbError::Invariant` pour le règlement, le solde
/// du reste et l'avoir ; `INVOICE_SALE_ENTRY_MALFORMED` en `failed[]` pour le
/// rapprochement). Ne prend aucun verrou : les lignes d'une écriture de vente
/// sont gelées.
pub async fn sale_receivable_account(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    sale_entry_id: i64,
) -> Result<Option<i64>, DbError> {
    sqlx::query_scalar(
        "SELECT jel.account_id FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE jel.entry_id = ? AND je.company_id = ? AND jel.debit > 0 \
         ORDER BY jel.id LIMIT 1",
    )
    .bind(sale_entry_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Le compte d'**arrondi à 5 centimes** d'une facture, lu sur la **dernière**
/// ligne de son écriture de vente et **recoupé** avec l'arrondi figé sur la
/// facture (Story 15-6a, #523).
///
/// La validation pousse l'écart d'arrondi en **dernière** ligne
/// (`invoices::generate_invoice_journal_lines_rounded`) : au **crédit** si
/// l'arrondi est positif, au **débit** s'il est négatif. L'avoir le contre-passe
/// sur **ce** compte, non sur celui que les réglages désignent au moment de
/// l'avoir — sinon l'ancien compte garderait l'écart et le nouveau prendrait
/// l'opposé.
///
/// **Pourquoi le recoupement** : un lecteur positionnel qui ne vérifierait rien
/// rendrait en silence n'importe quelle ligne (une écriture retouchée, une
/// ligne ajoutée après l'arrondi). La dernière ligne doit donc porter
/// exactement l'arrondi : `rounding_amount > 0` ⇒ `credit = rounding_amount`
/// et `debit = 0` ; `rounding_amount < 0` ⇒ `debit = −rounding_amount` et
/// `credit = 0`. Toute autre forme — pas de ligne, sens ou montant différent —
/// est un [`DbError::Invariant`].
///
/// **Pourquoi pas `usable_designated_account`** : celle-ci contrôle un compte
/// **désigné** (type charge ou produit, actif, imputable). La doctrine de la
/// contre-passation est « mêmes comptes que l'origine, seule l'inactivité
/// bloque » (6 ter de la Story 16-1a) : l'état actif du compte rendu ici est
/// contrôlé par l'appelant, sous verrou.
///
/// À n'appeler que si `rounding_amount ≠ 0` : une facture émise sans arrondi
/// n'a pas de ligne d'arrondi. Portée par `je.company_id`. Aucun verrou.
pub async fn sale_rounding_account(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    sale_entry_id: i64,
    rounding_amount: Decimal,
) -> Result<i64, DbError> {
    let last: Option<(i64, Decimal, Decimal)> = sqlx::query_as(
        "SELECT jel.account_id, jel.debit, jel.credit FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE jel.entry_id = ? AND je.company_id = ? \
         ORDER BY jel.id DESC LIMIT 1",
    )
    .bind(sale_entry_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let matches = |debit: Decimal, credit: Decimal| {
        if rounding_amount > Decimal::ZERO {
            credit == rounding_amount && debit.is_zero()
        } else if rounding_amount < Decimal::ZERO {
            debit == -rounding_amount && credit.is_zero()
        } else {
            false
        }
    };
    match last {
        Some((account_id, debit, credit)) if matches(debit, credit) => Ok(account_id),
        _ => Err(DbError::Invariant(format!(
            "écriture de vente {sale_entry_id} : la dernière ligne n'est pas l'arrondi de la \
             facture ({rounding_amount})"
        ))),
    }
}

// ---------------------------------------------------------------------------
// Story 85-1 (#525, #1198) — la TVA d'une vente se lit sur son écriture
// ---------------------------------------------------------------------------

/// Les rôles de ligne que le lecteur [`sale_vat_lines`] reconnaît comme lignes de
/// TVA d'une vente **codée** : **une seule constante** (Story 85-1, C-1-10). La
/// requête du lecteur la reçoit comme liste de valeurs (chacune liée par
/// `as_str()`) ; aucun rôle n'est écrit en dur dans la requête ni dans une
/// comparaison. Elle porte la TVA ordinaire et la TVA **différée** d'une vente
/// d'une année en contre-prestations reçues (Story 87-1a, AC-7 (a)) ; le lecteur
/// rend le rôle de chaque ligne, et l'avoir, son miroir et son recoupement
/// reconnaissent ainsi la TVA d'une vente différée.
pub const SALE_VAT_LINE_ROLES: [kesh_core::accounting::vat_lines::VatLineRole; 2] = [
    kesh_core::accounting::vat_lines::VatLineRole::Tax,
    kesh_core::accounting::vat_lines::VatLineRole::TaxDeferred,
];

/// Une ligne de TVA de l'écriture de vente, telle que l'avoir et le solde la
/// contre-passent (Story 85-1, AC-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaleVatLine {
    /// Le compte que la vente a crédité.
    pub account_id: i64,
    /// Le crédit de la ligne.
    pub amount: Decimal,
    /// Le taux de la ligne, en **forme positionnelle** seulement (la ligne y est
    /// appariée à un taux de la TVA attendue) ; `None` en forme codée (une ligne
    /// par code : pas de taux à lire, la ventilation par code est à la 85-5).
    pub rate_percent: Option<Decimal>,
    /// Le code TVA de la ligne, en forme codée.
    pub vat_code_id: Option<i64>,
    /// Le groupe de la ligne, en forme codée.
    pub vat_group: Option<i16>,
    /// Le rôle porté **par la ligne** en forme codée (jamais supposé d'après la
    /// constante) ; `None` en forme positionnelle, même si la ligne porte un rôle
    /// en base (recodage partiel : ce rôle n'a pas servi à la lecture).
    pub vat_role: Option<kesh_core::accounting::vat_lines::VatLineRole>,
}

/// Les lignes de TVA de l'écriture de vente `sale_entry_id`, lues pour que
/// l'avoir et le solde les contre-passent **sur leur compte** (Story 85-1) —
/// [`sale_vat_lines_with_roles`] avec [`SALE_VAT_LINE_ROLES`].
///
/// `expected` : la TVA attendue par taux — la projection du pied de la facture
/// **selon la règle de la facture** (`Pied::tva_attendue_par_taux`, Story 85-3 :
/// montants > 0, taux croissants) ; `rounding_amount` :
/// l'arrondi figé de la facture (sans lui, la dernière ligne d'une facture
/// arrondie serait prise pour de la TVA).
pub async fn sale_vat_lines(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    sale_entry_id: i64,
    expected: &std::collections::BTreeMap<Decimal, Decimal>,
    rounding_amount: Decimal,
) -> Result<Vec<SaleVatLine>, DbError> {
    sale_vat_lines_with_roles(
        conn,
        company_id,
        sale_entry_id,
        expected,
        rounding_amount,
        &SALE_VAT_LINE_ROLES,
    )
    .await
}

/// Le cœur de [`sale_vat_lines`], avec les rôles lus en paramètre (la constante
/// [`SALE_VAT_LINE_ROLES`] en est l'unique source de production).
///
/// - **Facture sans TVA** (`expected` vide) : liste vide, **aucune lecture**.
/// - **Forme codée** : l'écriture porte des lignes dont le rôle est l'un des
///   `roles`, toutes au crédit, **dont la somme égale celle de `expected`** :
///   ce sont ces lignes, telles quelles. La comparaison est une **somme**, non un
///   taux par ligne : tant que la 85-5 n'a pas ventilé par code, ce que la forme
///   codée peut garantir, c'est le total.
/// - **Forme positionnelle** (toute écriture non codée, et toute écriture dont
///   les lignes de rôle lu ne passent pas le test précédent — recodage partiel) :
///   avec `n` lignes, `r = 1` si l'arrondi est non nul, `K` taux attendus, il faut
///   `n ≥ 2 + K + r` ; les `K` lignes qui précèdent l'arrondi éventuel doivent
///   avoir `debit = 0` et `credit` égal au montant du taux correspondant, par
///   taux croissant. Même doctrine que [`sale_rounding_account`] : un lecteur
///   positionnel **recoupe** ce qu'il lit.
///
/// Sinon : [`DbError::SaleVatNotFound`]. Portée par `je.company_id`. Aucun
/// verrou : les lignes d'une écriture de vente sont gelées pour leurs comptes et
/// leurs montants (leurs attributs de TVA, non : le recodage les pose en place,
/// d'où la recoupe par la somme).
///
/// **Réservée aux tests** (`pub` parce que les tests d'intégration sont un autre
/// crate) : aucun appelant de production ne passe d'autres rôles que
/// [`SALE_VAT_LINE_ROLES`] ; le test `lecteur_roles_lus_par_une_seule_constante`
/// le garde.
#[doc(hidden)]
pub async fn sale_vat_lines_with_roles(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    sale_entry_id: i64,
    expected: &std::collections::BTreeMap<Decimal, Decimal>,
    rounding_amount: Decimal,
    roles: &[kesh_core::accounting::vat_lines::VatLineRole],
) -> Result<Vec<SaleVatLine>, DbError> {
    use kesh_core::accounting::vat_lines::VatLineRole;
    if expected.is_empty() {
        return Ok(Vec::new());
    }
    let not_found = || DbError::SaleVatNotFound {
        sale_entry_id,
        expected: expected.iter().map(|(r, a)| (*r, *a)).collect(),
    };
    let expected_sum: Decimal = expected.values().copied().sum();

    // Forme codée : les lignes dont le rôle est l'un des rôles lus.
    if !roles.is_empty() {
        let mut qb: sqlx::QueryBuilder<sqlx::MySql> = sqlx::QueryBuilder::new(
            "SELECT jel.account_id, jel.debit, jel.credit, jel.vat_code_id, jel.vat_role, \
             jel.vat_group FROM journal_entry_lines jel \
             JOIN journal_entries je ON je.id = jel.entry_id \
             WHERE jel.entry_id = ",
        );
        qb.push_bind(sale_entry_id)
            .push(" AND je.company_id = ")
            .push_bind(company_id)
            .push(" AND jel.vat_role IN (");
        {
            let mut sep = qb.separated(", ");
            for role in roles {
                sep.push_bind(role.as_str());
            }
        }
        qb.push(") ORDER BY jel.id");
        #[allow(clippy::type_complexity)]
        let coded: Vec<(
            i64,
            Decimal,
            Decimal,
            Option<i64>,
            Option<String>,
            Option<i16>,
        )> = qb
            .build_query_as()
            .fetch_all(&mut *conn)
            .await
            .map_err(map_db_error)?;
        let credit_sum: Decimal = coded.iter().map(|l| l.2).sum();
        if !coded.is_empty() && coded.iter().all(|l| l.1.is_zero()) && credit_sum == expected_sum {
            return coded
                .into_iter()
                .map(|(account_id, _, credit, code, role, group)| {
                    let vat_role = role
                        .as_deref()
                        .map(str::parse::<VatLineRole>)
                        .transpose()
                        .map_err(|e| DbError::Invariant(format!("écriture de vente : {e}")))?;
                    Ok(SaleVatLine {
                        account_id,
                        amount: credit,
                        rate_percent: None,
                        vat_code_id: code,
                        vat_group: group,
                        vat_role,
                    })
                })
                .collect();
        }
    }

    // Forme positionnelle, recoupée.
    let all: Vec<(i64, Decimal, Decimal)> = sqlx::query_as(
        "SELECT jel.account_id, jel.debit, jel.credit FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE jel.entry_id = ? AND je.company_id = ? ORDER BY jel.id",
    )
    .bind(sale_entry_id)
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let n = all.len();
    let r = usize::from(!rounding_amount.is_zero());
    let k = expected.len();
    if n < 2 + k + r {
        return Err(not_found());
    }
    let window = &all[n - r - k..n - r];
    let mut lines = Vec::with_capacity(k);
    for ((rate, amount), (account_id, debit, credit)) in expected.iter().zip(window) {
        if !debit.is_zero() || credit != amount {
            return Err(not_found());
        }
        lines.push(SaleVatLine {
            account_id: *account_id,
            amount: *credit,
            rate_percent: Some(*rate),
            vat_code_id: None,
            vat_group: None,
            vat_role: None,
        });
    }
    Ok(lines)
}

// ---------------------------------------------------------------------------
// Story 85-5 (refs #391) — les lignes de l'écriture de vente, telles quelles
// ---------------------------------------------------------------------------

/// Une ligne de l'écriture de vente, avec ses attributs de TVA (Story 85-5,
/// AC-3) : ce que l'avoir d'une vente codée contre-passe ligne par ligne, et ce
/// que la décision de codage d'une diminution lit (présence d'un attribut).
///
/// Le rôle est porté par `vat` sous le type [`kesh_core::accounting::vat_lines::VatLineRole`],
/// **lu** sur la ligne et jamais supposé : 87-1a y lira les rôles différés sans
/// changement de ce lecteur ni du miroir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaleEntryLine {
    /// Le compte de la ligne.
    pub account_id: i64,
    /// Le débit.
    pub debit: Decimal,
    /// Le crédit.
    pub credit: Decimal,
    /// Les attributs de TVA (code, rôle, groupe, base déclarée), `None` pour une
    /// ligne sans code.
    pub vat: Option<kesh_core::accounting::vat_lines::LineVat>,
}

/// Sonde de comptage des lectures de [`sale_entry_lines`] (Story 85-5, test de
/// la lecture unique de la décision, M10). **Réservée aux tests** : aucune
/// logique ne la lit.
#[doc(hidden)]
pub static SALE_ENTRY_LINES_READS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// Les lignes de l'écriture de vente `sale_entry_id`, dans l'ordre de `jel.id`,
/// avec leurs attributs de TVA (Story 85-5, AC-3) — **lecteur unique**, à côté
/// de [`sale_vat_lines`] et mêmes conventions : portée par `je.company_id`
/// (une écriture d'une autre société rend une liste vide), aucun verrou (les
/// comptes et montants d'une écriture de vente sont gelés).
///
/// L'appelant (avoir, solde) le lit **une seule fois** et passe le résultat à la
/// décision de codage ([`super::diminutions_tva`]) : aucune étape ne le relit.
/// Un attribut de TVA incomplet (code sans rôle ou sans groupe, rôle inconnu)
/// est un [`DbError::Invariant`] (les contraintes de la base l'excluent).
pub async fn sale_entry_lines(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    sale_entry_id: i64,
) -> Result<Vec<SaleEntryLine>, DbError> {
    SALE_ENTRY_LINES_READS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    lire_sale_entry_lines(conn, company_id, sale_entry_id).await
}

/// Story 86-4a (AC-22) — le corps de [`sale_entry_lines`], **sans la sonde** :
/// la fiche d'une facture (lecture hors de toute diminution) lit la forme de la
/// vente par ce même lecteur, sans fausser le comptage de la lecture unique
/// d'une diminution (M10 de 85-5).
pub(crate) async fn lire_sale_entry_lines(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    sale_entry_id: i64,
) -> Result<Vec<SaleEntryLine>, DbError> {
    use kesh_core::accounting::vat_lines::{LineVat, VatLineRole};
    #[allow(clippy::type_complexity)]
    let rows: Vec<(
        i64,
        Decimal,
        Decimal,
        Option<i64>,
        Option<String>,
        Option<i16>,
        Option<Decimal>,
    )> = sqlx::query_as(
        "SELECT jel.account_id, jel.debit, jel.credit, jel.vat_code_id, jel.vat_role, \
         jel.vat_group, jel.vat_base_amount FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE jel.entry_id = ? AND je.company_id = ? ORDER BY jel.id",
    )
    .bind(sale_entry_id)
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    rows.into_iter()
        .map(|(account_id, debit, credit, code, role, group, base)| {
            let vat = match code {
                None => None,
                Some(code_id) => {
                    let invariant = |quoi: &str| {
                        DbError::Invariant(format!(
                            "écriture de vente {sale_entry_id} : ligne codée sans {quoi}"
                        ))
                    };
                    let role = role
                        .as_deref()
                        .ok_or_else(|| invariant("rôle"))?
                        .parse::<VatLineRole>()
                        .map_err(|e| DbError::Invariant(format!("écriture de vente : {e}")))?;
                    Some(LineVat {
                        code_id,
                        role,
                        group: group.ok_or_else(|| invariant("groupe"))?,
                        base_amount: base,
                        activity_id: None,
                    })
                }
            };
            Ok(SaleEntryLine {
                account_id,
                debit,
                credit,
                vat,
            })
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Story 15-6b (#474) — un règlement ne vise pas le compte qu'il solde
// ---------------------------------------------------------------------------

/// Constat **pur** qu'un compte coïncide avec le compte soldé — rendu par
/// [`ensure_not_claim_account`], consommé par [`claim_account_refusal`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaimAccountClash {
    /// Le compte en cause (égal au compte soldé).
    pub account_id: i64,
}

/// Le **compte désigné** dans les réglages qu'un geste écrit en face du compte
/// soldé (Story 15-6b, AC3 bis). Sous-ensemble de [`SettlementAccountRole`].
/// Le côté soldé suit le rôle ([`ClaimSubject::claim`]) : les comptes d'écart,
/// de frais et de TVA due d'un règlement client sont comparés à la **créance**
/// client ; depuis la Story 87-2b (C-2b-8, C-2b-11), les comptes de TVA du
/// transfert d'un paiement **fournisseur** (impôt préalable, TVA due d'une
/// acquisition) sont comparés à la **dette** fournisseur.
///
/// ⚠️ Nommé `GapAccountRole`, et non `DesignatedRole` comme l'écrivait la fiche
/// (signature indicative ; choix C-15-6b-2) : un `DesignatedRole` existe déjà
/// dans `company_invoice_settings` (Story 15-5d), qui désigne les quatre champs
/// que la validation et la saisie fournisseur écrivent — un autre ensemble.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GapAccountRole {
    /// `default_rounding_account_id`, quel que soit le geste.
    Rounding,
    /// Le compte d'une nature `discount`, `bank_fees` ou `bad_debt`.
    WriteOffNature,
    /// `company_dunning_settings.fee_income_account_id` : le compte de produit
    /// des frais de rappel encaissés (Story 67-1a, D2, M4).
    DunningFeeIncome,
    /// Story 87-2a (AC-10) — `default_vat_payable_account_id` : le compte de TVA
    /// due qui reçoit le **transfert** d'un règlement d'une facture client en
    /// contre-prestations reçues (retiré par la Story 85-1, recréé ici).
    VatPayable,
    /// Story 87-2b (AC-7, C-2b-8) — `default_vat_recoverable_account_id` : le
    /// compte d'impôt préalable qui reçoit le **transfert** du paiement d'une
    /// facture fournisseur en contre-prestations reçues ; comparé à la dette.
    VatRecoverable,
    /// Story 87-2b (AC-7, C-2b-11) — `default_vat_payable_account_id` lu pour la
    /// part « TVA due » d'une **acquisition** différée, transférée au paiement
    /// d'une facture fournisseur ; comparé à la dette (rôle exposé
    /// `vat_payable`, comme [`Self::VatPayable`], côté `payable`).
    AcquisitionVatPayable,
}

/// Le **sujet** d'une comparaison au compte soldé (Story 15-6b, AC1 ; finding
/// F5 de la P5) : la contrepartie (son côté porté par la variante), ou un
/// compte désigné, dont le côté suit le rôle (Story 87-2b, C-2b-8 : la
/// combinaison « dette fournisseur + compte désigné », irreprésentable avant
/// elle, l'est désormais pour les comptes de TVA du transfert).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimSubject {
    /// La contrepartie choisie, ou celle que porte le compte bancaire du geste.
    Counterparty(ClaimSide),
    /// Un compte désigné dans les réglages — comparé à la créance client.
    Designated(GapAccountRole),
}

impl ClaimSubject {
    /// Le côté soldé : celui de la contrepartie ; pour un compte désigné, celui
    /// de son rôle — la dette pour les comptes de TVA du paiement fournisseur
    /// (Story 87-2b), la créance pour les autres.
    pub fn claim(self) -> ClaimSide {
        match self {
            Self::Counterparty(side) => side,
            Self::Designated(
                GapAccountRole::VatRecoverable | GapAccountRole::AcquisitionVatPayable,
            ) => ClaimSide::Payable,
            Self::Designated(
                GapAccountRole::Rounding
                | GapAccountRole::WriteOffNature
                | GapAccountRole::DunningFeeIncome
                | GapAccountRole::VatPayable,
            ) => ClaimSide::Receivable,
        }
    }

    /// Le rôle exposé (`details.role`), qui porte le remède.
    pub fn role(self) -> SettlementAccountRole {
        match self {
            Self::Counterparty(_) => SettlementAccountRole::Counterparty,
            Self::Designated(GapAccountRole::Rounding) => SettlementAccountRole::Rounding,
            Self::Designated(GapAccountRole::WriteOffNature) => {
                SettlementAccountRole::WriteOffNature
            }
            Self::Designated(GapAccountRole::DunningFeeIncome) => {
                SettlementAccountRole::DunningFeeIncome
            }
            Self::Designated(
                GapAccountRole::VatPayable | GapAccountRole::AcquisitionVatPayable,
            ) => SettlementAccountRole::VatPayable,
            Self::Designated(GapAccountRole::VatRecoverable) => {
                SettlementAccountRole::VatRecoverable
            }
        }
    }
}

/// Compare un compte que le geste écrit **en face** du compte soldé à ce compte
/// soldé (Story 15-6b, #474). **Pure** : ni I/O ni transaction — c'est la seule
/// partie que la 15-6d emprunte (sa garde compare la contrepartie au compte de
/// banque).
///
/// ⛔ Une écriture `D X / C X` s'équilibre : rien, au grand livre, ne la refuse.
/// Seule cette comparaison d'**identifiants** la ferme — le contrôle de type
/// d'un compte désigné ne suffit pas, le type d'un compte qui porte des
/// écritures se changeant avec confirmation.
pub fn ensure_not_claim_account(
    account_id: i64,
    claim_account_id: i64,
) -> Result<(), ClaimAccountClash> {
    if account_id == claim_account_id {
        Err(ClaimAccountClash { account_id })
    } else {
        Ok(())
    }
}

/// Construit le refus [`DbError::SettlementCounterpartyIsClaimAccount`] —
/// **seule** construction de la variante hors de l'interception de
/// `payment_batches::confirm_batch` (qui la reconstruit avec son lot).
///
/// Appelée **à l'échec seulement** : elle lit le numéro du compte dans la
/// transaction de l'appelant (`accounts::number_in_company`, partagé avec les
/// refus de configuration de la Story 15-6c). Une erreur SQL de cette lecture est rendue
/// telle quelle — c'est alors elle, et non le refus, que l'appelant propage.
/// `batch` vaut toujours `None` ici.
pub async fn claim_account_refusal(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    clash: ClaimAccountClash,
    subject: ClaimSubject,
) -> DbError {
    match super::accounts::number_in_company(conn, company_id, clash.account_id).await {
        Ok(account_number) => DbError::SettlementCounterpartyIsClaimAccount {
            account_id: clash.account_id,
            account_number,
            claim: subject.claim(),
            role: subject.role(),
            batch: None,
        },
        Err(e) => e,
    }
}

/// Garde complète d'un site : [`ensure_not_claim_account`], puis, sur
/// coïncidence **seulement**, [`claim_account_refusal`] (Story 15-6b ; choix
/// C-15-6b-1). Rend `Err` avec le refus — ou avec l'erreur SQL de la lecture du
/// numéro.
pub async fn refuse_if_claim_account(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    account_id: i64,
    claim_account_id: i64,
    subject: ClaimSubject,
) -> Result<(), DbError> {
    match ensure_not_claim_account(account_id, claim_account_id) {
        Ok(()) => Ok(()),
        Err(clash) => Err(claim_account_refusal(conn, company_id, clash, subject).await),
    }
}

/// Les `details` du refus, construits **une fois** pour ses trois
/// consommateurs — le mapping HTTP, le `FailedProposal` du rapprochement et le
/// `PaymentBatchFailedItem` de la création d'un lot — pour que leurs clés ne
/// divergent pas.
///
/// `bankAccountId` n'est posé que s'il est fourni (rôle `counterparty` d'un
/// geste qui porte un compte bancaire). Les clés **de lot**
/// (`paymentBatchId`, `supplierInvoiceId`) sont hors de ce helper : le mapping
/// HTTP, seul consommateur qui en ait, les ajoute.
///
/// ⚠️ **Ce qui est construit une fois, ce sont les CLÉS, pas l'extraction** :
/// les consommateurs du rapprochement
/// (`routes/reconciliation.rs::claim_account_failed_proposal`) et de la
/// création d'un lot (`payment_batches.rs::validate_invoice_for_batch`)
/// déstructurent chacun la variante `SettlementCounterpartyIsClaimAccount`
/// par leur propre `match` avant d'appeler ce helper. Une méthode sur
/// `DbError` qui rende directement les `details` supprimerait ces deux `match`
/// — dette écrite au Change Log de la 15-6b (revue de code P1, finding B-6).
pub fn claim_account_refusal_details(
    account_id: i64,
    account_number: Option<&str>,
    claim: ClaimSide,
    role: SettlementAccountRole,
    bank_account_id: Option<i64>,
) -> serde_json::Value {
    let mut details = serde_json::json!({
        "accountId": account_id,
        "accountNumber": account_number,
        "claim": claim.as_str(),
        "role": role.as_str(),
    });
    if let Some(bank_account_id) = bank_account_id {
        details["bankAccountId"] = serde_json::json!(bank_account_id);
    }
    details
}

// ---------------------------------------------------------------------------
// Story 25-5-a (#386) — lecture exhaustive pour l'export de souveraineté
// ---------------------------------------------------------------------------

/// Tous les règlements de factures d'une société (Story 25-5-a, #386).
///
/// ⛔ **Non bornée** : un export de souveraineté qui tronque ment sur ce qu'il
/// contient. ⚠️ Cette table est née à l'**Epic 24** — c'est-à-dire APRÈS
/// l'écriture de l'issue #386, qui ne la mentionne donc pas. *L'export se
/// périmait à chaque epic ; c'est ce que la garde d'exhaustivité ferme.*
pub async fn list_all_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<InvoiceSettlement>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, InvoiceSettlement>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM invoice_settlements WHERE company_id = ? ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn le_reste_au_centime_arrondit_le_demi_centime_loin_de_zero() {
        assert_eq!(amount_due_to_centime(dec!(10.0050)), dec!(10.01));
        assert_eq!(amount_due_to_centime(dec!(10.004)), dec!(10.00));
        assert_eq!(amount_due_to_centime(dec!(-10.0050)), dec!(-10.01));
        assert_eq!(amount_due_to_centime(dec!(68.1000)), dec!(68.10));
    }

    #[test]
    fn classification_a_double_borne() {
        use PaymentAgainstDue::*;
        // Solde avec écart, arrondi au-dessus puis au-dessous du brut.
        assert_eq!(
            classify_payment(dec!(10.01), dec!(10.0050), Decimal::ZERO),
            SettlesWithRounding {
                raw_due: dec!(10.0050)
            }
        );
        assert_eq!(
            classify_payment(dec!(10.00), dec!(10.004), Decimal::ZERO),
            SettlesWithRounding {
                raw_due: dec!(10.004)
            }
        );
        // ⛔ Entre le brut et l'arrondi : trop-perçu, jamais un partiel.
        assert_eq!(
            classify_payment(dec!(10.008), dec!(10.0050), Decimal::ZERO),
            Overpayment
        );
        assert_eq!(
            classify_payment(dec!(10.02), dec!(10.0050), Decimal::ZERO),
            Overpayment
        );
        // Ordinaire : partiel, solde exact, reste déjà au centime.
        assert_eq!(
            classify_payment(dec!(5.00), dec!(10.0050), Decimal::ZERO),
            Ordinary
        );
        assert_eq!(
            classify_payment(dec!(10.00), dec!(10.0000), Decimal::ZERO),
            Ordinary
        );
        assert_eq!(
            classify_payment(dec!(10.01), dec!(10.00), Decimal::ZERO),
            Overpayment
        );
        // Reste nul, négatif ou sous le demi-centime (#490) : tout est trop-perçu.
        assert_eq!(
            classify_payment(dec!(0.01), dec!(0), Decimal::ZERO),
            Overpayment
        );
        assert_eq!(
            classify_payment(dec!(0.01), dec!(-0.004), Decimal::ZERO),
            Overpayment
        );
        assert_eq!(
            classify_payment(dec!(0.01), dec!(0.004), Decimal::ZERO),
            Overpayment
        );
    }

    /// Story 29-6 (#665), AC4 — les deux lecteurs du trop-perçu disent la même
    /// chose : la borne basse de la proposition
    /// ([`least_due_without_overpayment`]) et le juge de l'acceptation
    /// ([`classify_payment`]). Grille de restes au dix-millième, de part et
    /// d'autre de plusieurs montants ; un changement de l'un sans l'autre rougit.
    #[test]
    fn least_due_without_overpayment_is_the_exact_overpayment_bound() {
        let paids = [
            dec!(0.01),
            dec!(0.05),
            dec!(1.00),
            dec!(10.01),
            dec!(99.99),
            dec!(100.00),
            dec!(123.45),
            dec!(999999.99),
        ];
        let step = dec!(0.0001);
        let mut checked = 0usize;
        for paid in paids {
            let mut raw_due = paid - dec!(0.0700);
            let last = paid + dec!(0.0700);
            while raw_due <= last {
                let admitted = raw_due >= least_due_without_overpayment(paid);
                let not_overpayment = classify_payment(paid, raw_due, Decimal::ZERO)
                    != PaymentAgainstDue::Overpayment;
                assert_eq!(
                    admitted, not_overpayment,
                    "paid = {paid}, R = {raw_due} : la borne de la proposition et classify_payment divergent"
                );
                raw_due += step;
                checked += 1;
            }
        }
        // 8 montants × 1401 restes : la grille entière a été parcourue.
        assert_eq!(checked, 8 * 1401);
        // Écrites en dur, indépendantes de la production.
        assert_eq!(least_due_without_overpayment(dec!(100.00)), dec!(99.995));
        assert_ne!(
            classify_payment(dec!(100.00), dec!(99.9950), Decimal::ZERO),
            PaymentAgainstDue::Overpayment
        );
        assert_eq!(
            classify_payment(dec!(100.00), dec!(99.9949), Decimal::ZERO),
            PaymentAgainstDue::Overpayment
        );
    }

    #[test]
    fn lignes_ecart_au_credit_ou_au_debit() {
        let l = settlement_journal_lines(1, 2, dec!(10.01), dec!(10.0050), Some(3), None).unwrap();
        assert_eq!(l.len(), 3);
        assert_eq!((l[0].account_id, l[0].debit), (1, dec!(10.01)));
        assert_eq!((l[1].account_id, l[1].credit), (2, dec!(10.0050)));
        assert_eq!(
            (l[2].account_id, l[2].debit, l[2].credit),
            (3, dec!(0), dec!(0.0050))
        );

        let l = settlement_journal_lines(1, 2, dec!(10.00), dec!(10.004), Some(3), None).unwrap();
        assert_eq!(
            (l[2].account_id, l[2].debit, l[2].credit),
            (3, dec!(0.004), dec!(0))
        );
        let debit: Decimal = l.iter().map(|x| x.debit).sum();
        let credit: Decimal = l.iter().map(|x| x.credit).sum();
        assert_eq!(debit, credit, "écriture équilibrée");

        let l = settlement_journal_lines(1, 2, dec!(5), dec!(5), None, None).unwrap();
        assert_eq!(
            l.len(),
            2,
            "sans écart, deux lignes et aucun compte d'arrondi requis"
        );

        assert!(matches!(
            settlement_journal_lines(1, 2, dec!(10.01), dec!(10.0050), None, None),
            Err(DbError::Invariant(_))
        ));
    }

    // -----------------------------------------------------------------
    // Story 67-1a (#401) — frais de rappel encaissés
    // -----------------------------------------------------------------

    /// Règle 3 : `R < P ≤ A + F` → règlement avec frais, au brut, l'excédent sur
    /// l'arrondi au produit ; au-delà de `A + F`, trop-perçu.
    #[test]
    fn classification_avec_frais() {
        use PaymentAgainstDue::*;
        // R = 100, F = 20 : P = 120 solde et encaisse tous les frais.
        assert_eq!(
            classify_payment(dec!(120.00), dec!(100.00), dec!(20.00)),
            SettlesWithFees {
                settled: dec!(100.00),
                fee: dec!(20.00)
            }
        );
        // Frais partiels acceptés (D4) : P = 110, frais encaissés 10.
        assert_eq!(
            classify_payment(dec!(110.00), dec!(100.00), dec!(20.00)),
            SettlesWithFees {
                settled: dec!(100.00),
                fee: dec!(10.00)
            }
        );
        // P ≤ R : paiement ordinaire, même avec des frais dus (D9).
        assert_eq!(
            classify_payment(dec!(100.00), dec!(100.00), dec!(20.00)),
            Ordinary
        );
        assert_eq!(
            classify_payment(dec!(20.00), dec!(100.00), dec!(20.00)),
            Ordinary
        );
        // Au-delà de R + F : trop-perçu.
        assert_eq!(
            classify_payment(dec!(120.01), dec!(100.00), dec!(20.00)),
            Overpayment
        );
        // Sans frais, un excédent reste un trop-perçu.
        assert_eq!(
            classify_payment(dec!(110.00), dec!(100.00), Decimal::ZERO),
            Overpayment
        );
        // F > R (AC 10 iii) : R = 5, F = 20, P = 20 → 5 à la créance, 15 au produit.
        assert_eq!(
            classify_payment(dec!(20.00), dec!(5.00), dec!(20.00)),
            SettlesWithFees {
                settled: dec!(5.00),
                fee: dec!(15.00)
            }
        );
        // F < R, P = F : paiement partiel de la facture, non un règlement de frais.
        assert_eq!(
            classify_payment(dec!(20.00), dec!(100.00), dec!(20.00)),
            Ordinary
        );
    }

    /// Règle 4 (M2) — arrondi et frais ensemble : `R = 10.0050`, `F = 20`,
    /// `P = 30.01` → règlement au brut, frais `20.00`, écart d'arrondi `0.0050`.
    #[test]
    fn arrondi_et_frais_ensemble_quatre_lignes() {
        let c = classify_payment(dec!(30.01), dec!(10.0050), dec!(20.00));
        assert_eq!(
            c,
            PaymentAgainstDue::SettlesWithFees {
                settled: dec!(10.0050),
                fee: dec!(20.00)
            }
        );
        let l = settlement_journal_lines(
            1,
            2,
            dec!(30.01),
            dec!(10.0050),
            Some(3),
            Some(FeeLine {
                account_id: 4,
                amount: dec!(20.00),
            }),
        )
        .unwrap();
        assert_eq!(l.len(), 4, "banque, créance, produit, arrondi");
        assert_eq!((l[0].account_id, l[0].debit), (1, dec!(30.01)));
        assert_eq!((l[1].account_id, l[1].credit), (2, dec!(10.0050)));
        assert_eq!((l[2].account_id, l[2].credit), (4, dec!(20.00)));
        assert_eq!(
            (l[3].account_id, l[3].debit, l[3].credit),
            (3, dec!(0), dec!(0.0050))
        );
        for line in &l {
            assert!(
                !(line.debit.is_zero() && line.credit.is_zero()),
                "aucune ligne à zéro"
            );
        }
        let debit: Decimal = l.iter().map(|x| x.debit).sum();
        let credit: Decimal = l.iter().map(|x| x.credit).sum();
        assert_eq!(debit, credit, "écriture équilibrée");
        // Sans écart d'arrondi : trois lignes seulement.
        let l = settlement_journal_lines(
            1,
            2,
            dec!(120.00),
            dec!(100.00),
            None,
            Some(FeeLine {
                account_id: 4,
                amount: dec!(20.00),
            }),
        )
        .unwrap();
        assert_eq!(l.len(), 3);
        // Un écart sans compte d'arrondi reste une erreur de l'appelant.
        assert!(matches!(
            settlement_journal_lines(
                1,
                2,
                dec!(30.01),
                dec!(10.0050),
                None,
                Some(FeeLine {
                    account_id: 4,
                    amount: dec!(20.00)
                })
            ),
            Err(DbError::Invariant(_))
        ));
    }

    /// Grille au dix-millième : pour tout `(P, R, F)`, la classification avec frais
    /// est cohérente — `SettlesWithFees` écrit une écriture équilibrée dont la
    /// créance est ramenée à zéro, les frais ne dépassent jamais `F`, et sans
    /// `SettlesWithFees` la classification est celle d'avant (sans frais).
    #[test]
    fn classification_avec_frais_grille() {
        let paids = [dec!(0.01), dec!(10.01), dec!(30.01), dec!(120.00)];
        let fees = [dec!(0), dec!(0.50), dec!(20.00)];
        let step = dec!(0.0001);
        let mut checked = 0usize;
        for paid in paids {
            for fee in fees {
                let mut raw_due = paid - dec!(25.0000);
                let last = paid + dec!(0.0700);
                while raw_due <= last {
                    let c = classify_payment(paid, raw_due, fee);
                    match c {
                        PaymentAgainstDue::SettlesWithFees { settled, fee: part } => {
                            assert!(
                                part > Decimal::ZERO && part <= fee,
                                "P={paid} R={raw_due} F={fee}"
                            );
                            assert_eq!(settled, raw_due, "réglé au brut");
                            let a = amount_due_to_centime(raw_due);
                            assert_eq!(part, paid - a, "frais = P − arrondi(R)");
                            let l = settlement_journal_lines(
                                1,
                                2,
                                paid,
                                settled,
                                Some(3),
                                Some(FeeLine {
                                    account_id: 4,
                                    amount: part,
                                }),
                            )
                            .unwrap();
                            let d: Decimal = l.iter().map(|x| x.debit).sum();
                            let cr: Decimal = l.iter().map(|x| x.credit).sum();
                            assert_eq!(d, cr);
                        }
                        other => assert_eq!(
                            other,
                            classify_payment(paid, raw_due, Decimal::ZERO),
                            "hors règlement avec frais, la classification est celle sans frais"
                        ),
                    }
                    raw_due += step;
                    checked += 1;
                }
            }
        }
        assert!(checked > 100_000, "grille parcourue : {checked}");
    }

    /// Story 25-4-d2c — la lecture relit exactement ce que l'écriture produit.
    #[test]
    fn la_ventilation_d_un_solde_se_relit_telle_qu_ecrite() {
        use kesh_core::accounting::vat::VatRateShare;
        let shares = vec![
            VatRateShare {
                rate_percent: dec!(8.10),
                base_ht: dec!(123.45),
                vat_amount: dec!(10.00),
                vat_code_id: None,
            },
            VatRateShare {
                rate_percent: dec!(2.60),
                base_ht: dec!(50.0000),
                vat_amount: dec!(1.30),
                vat_code_id: Some(42),
            },
        ];
        let json = write_off_vat_json(&shares);
        // Story 85-5 (AC-8) : clé additive, absente d'une part non codée.
        assert!(json[0].get("vatCodeId").is_none(), "{json}");
        assert_eq!(json[1]["vatCodeId"], serde_json::json!(42));
        assert_eq!(parse_write_off_vat(&json), Ok(shares));
        assert_eq!(parse_write_off_vat(&serde_json::json!([])), Ok(vec![]));
    }

    /// Story 85-5 (AC-8) — l'ancienne forme (sans `vatCodeId`) se lit, part non
    /// codée ; la neuve rend le code.
    #[test]
    fn la_ventilation_ancienne_et_neuve_se_lisent() {
        let ancienne =
            serde_json::json!([{"ratePercent": "8.10", "baseHt": "10.00", "vatAmount": "0.81"}]);
        let neuve = serde_json::json!([{"ratePercent": "8.10", "baseHt": "10.00",
            "vatAmount": "0.81", "vatCodeId": 7}]);
        assert_eq!(parse_write_off_vat(&ancienne).unwrap()[0].vat_code_id, None);
        assert_eq!(parse_write_off_vat(&neuve).unwrap()[0].vat_code_id, Some(7));
    }

    /// Story 25-4-d2c — chaque forme fausse est une erreur, jamais un zéro.
    #[test]
    fn une_ventilation_de_forme_fausse_est_une_erreur() {
        let ok = serde_json::json!({"ratePercent": "8.1", "baseHt": "1", "vatAmount": "0.08"});
        assert!(parse_write_off_vat(&serde_json::json!([ok])).is_ok());
        for bad in [
            serde_json::json!({"items": []}),
            serde_json::json!(null),
            serde_json::json!([{"baseHt": "1", "vatAmount": "0.08"}]),
            serde_json::json!([{"ratePercent": 8.1, "baseHt": "1", "vatAmount": "0.08"}]),
            serde_json::json!([{"ratePercent": "8.1", "baseHt": "1", "vatAmount": "abc"}]),
            serde_json::json!(["8.1"]),
            serde_json::json!([{"ratePercent": "8.1", "baseHt": "1", "vatAmount": "0.08",
                "vatCodeId": "7"}]),
        ] {
            assert!(parse_write_off_vat(&bad).is_err(), "accepté : {bad}");
        }
    }

    /// Story 15-6b (#474) — la comparaison est une égalité d'identifiants, et
    /// rien d'autre.
    #[test]
    fn la_comparaison_au_compte_solde_est_une_egalite_d_identifiants() {
        assert_eq!(ensure_not_claim_account(7, 8), Ok(()));
        assert_eq!(
            ensure_not_claim_account(8, 8),
            Err(ClaimAccountClash { account_id: 8 })
        );
    }

    /// Story 15-6b — le sujet rend le côté et le rôle ; un compte désigné est
    /// comparé au côté de son rôle (Story 87-2b).
    #[test]
    fn le_sujet_rend_le_cote_et_le_role() {
        let cases = [
            (
                ClaimSubject::Counterparty(ClaimSide::Receivable),
                ClaimSide::Receivable,
                SettlementAccountRole::Counterparty,
            ),
            (
                ClaimSubject::Counterparty(ClaimSide::Payable),
                ClaimSide::Payable,
                SettlementAccountRole::Counterparty,
            ),
            (
                ClaimSubject::Designated(GapAccountRole::Rounding),
                ClaimSide::Receivable,
                SettlementAccountRole::Rounding,
            ),
            (
                ClaimSubject::Designated(GapAccountRole::WriteOffNature),
                ClaimSide::Receivable,
                SettlementAccountRole::WriteOffNature,
            ),
            // Story 87-2a (AC-10) — la TVA due du transfert, côté client.
            (
                ClaimSubject::Designated(GapAccountRole::VatPayable),
                ClaimSide::Receivable,
                SettlementAccountRole::VatPayable,
            ),
            // Story 87-2b (AC-7, C-2b-8, C-2b-11) — les comptes de TVA du
            // transfert d'un paiement fournisseur, comparés à la dette.
            (
                ClaimSubject::Designated(GapAccountRole::VatRecoverable),
                ClaimSide::Payable,
                SettlementAccountRole::VatRecoverable,
            ),
            (
                ClaimSubject::Designated(GapAccountRole::AcquisitionVatPayable),
                ClaimSide::Payable,
                SettlementAccountRole::VatPayable,
            ),
        ];
        for (subject, claim, role) in cases {
            assert_eq!(subject.claim(), claim, "{subject:?}");
            assert_eq!(subject.role(), role, "{subject:?}");
        }
    }

    /// Story 15-6b — forme des `details`, avec et sans compte bancaire.
    #[test]
    fn les_details_du_refus_ont_une_seule_forme() {
        assert_eq!(
            claim_account_refusal_details(
                3,
                Some("1100"),
                ClaimSide::Receivable,
                SettlementAccountRole::Counterparty,
                Some(9),
            ),
            serde_json::json!({
                "accountId": 3,
                "accountNumber": "1100",
                "claim": "receivable",
                "role": "counterparty",
                "bankAccountId": 9,
            })
        );
        let sans_banque = claim_account_refusal_details(
            3,
            None,
            ClaimSide::Receivable,
            SettlementAccountRole::Rounding,
            None,
        );
        assert_eq!(
            sans_banque,
            serde_json::json!({
                "accountId": 3,
                "accountNumber": null,
                "claim": "receivable",
                "role": "rounding",
            })
        );
        assert!(sans_banque.get("bankAccountId").is_none());
    }
}
