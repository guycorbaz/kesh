//! Repository `vat_rates` — read-only (Story 7.2) + CRUD admin (Story 11-1).
//!
//! Story 11-1 ajoute le CRUD admin (`create`/`update`/`deactivate`), la
//! sélection temporelle par catégorie (`find_for_category_at_date`), la
//! détection de chevauchement par catégorie et le verrou optimiste (`version`).
//!
//! **Multi-tenant** : toutes les fns exigent `company_id` en paramètre. Aucun
//! lookup global type `find_by_id(rate)` — pattern Story 6-2 / 7-1.
//!
//! **Concurrence** : les mutations (`create`/`update`/`deactivate`) doivent être
//! appelées par un handler qui a acquis le sentinel lock company
//! (`bank_accounts::acquire_company_sentinel_lock`) en début de transaction —
//! l'invariant de non-chevauchement par catégorie est une contrainte cross-row.
//!
//! **Le prédicat daté** (Story tva1-2a, #395, choix C-2-1) : la validité d'un
//! taux à une date — `active AND valid_from <= date AND (valid_to IS NULL OR
//! date < valid_to)`, borne de fin exclusive — et sa seconde forme, « non échu
//! au jour » (`active AND (valid_to IS NULL OR jour < valid_to)`, un taux futur
//! compris), sont écrits **une seule fois**, ici ([`PorteeTaux`]), et employés
//! par [`find_for_category_at_date`], par la liste datée
//! [`list_valid_for_company`] (`GET /vat-rates`), par le contrôle
//! [`rates_not_valid`] (factures, validation, avoirs, articles) et par les
//! périodes d'un intervalle [`periodes_des_categories`] (lié à `(au, du)`, la
//! page du recodage, Story 82-3b), résolues date par date en mémoire par
//! [`taux_resolu`], qui en reprend les termes. Aucune autre
//! lecture SQL de `vat_rates` n'existe hors de ce fichier (garde
//! `crates/kesh-api/tests/vat_rates_acces_garde.rs`).
//!
//! **Deux accès datés à un taux de catégorie, un seul prédicat** (Story 83-1b,
//! C-1-17, C-1-21) : le **document** lit le taux actif à la date
//! ([`find_for_category_at_date`], [`PorteeTaux::ALaDate`]) ; le **décompte**
//! lit le taux tel qu'il était à la date, taux désactivé compris
//! ([`find_for_category_at_date_historique`], [`PorteeTaux::Historique`]) — un
//! taux désactivé après coup a pu servir à des écritures, que le formulaire de
//! leur période doit toujours compter. Le fragment des dates n'est écrit qu'une
//! fois : le prédicat `ALaDate` est `active = TRUE AND ` suivi de celui
//! d'`Historique`. Les deux fonctions partagent un seul corps.
//!
//! **Lectures non datées restantes**, chacune avec son motif — aucune ne choisit
//! ni ne contrôle le taux d'un document :
//! - [`list_all_by_company`] : vue historique `?history=true` et export global ;
//! - [`find_by_id_for_company`], [`has_overlap_in_category`] : CRUD admin ;
//! - [`key_exists_in_tx`] : existence d'une clé `(company_id, rate, valid_from)`
//!   avant l'installation du jeu suisse (tva1-1a) ;
//! - [`canonical_category_in_tx`] : graphie canonique d'une catégorie parmi les
//!   taux de la société, actifs ou non, à l'enregistrement d'un code TVA
//!   (tva1-1a) ;
//! - [`historique_du_decompte`] : tous les taux d'une juridiction, actifs ou
//!   non, pour reconnaître la diminution d'une vente ancienne au formulaire de
//!   décompte (Story 83-1b, décision Q-1-8) — elle ne choisit le taux d'aucune
//!   ligne ;
//! - le décompte de contrôle de [`seed_default_swiss_rates_in_tx`].
//!
//! **La juridiction** (Story 81-1c, AC-3) : un taux porte `jurisdiction` (`CH`
//! pour le décompte suisse). **Toute** lecture qui choisit, contrôle ou compare
//! un taux prend une [`Juridiction`] et filtre `jurisdiction = ?` — l'accès aux
//! taux se fait par `(juridiction, catégorie, date)` : [`find_for_category_at_date`]
//! (le document, #395), [`periodes_des_categories`] (le même accès pour un
//! intervalle, Story 82-3b) et [`find_for_category_at_date_historique`] (le
//! décompte, Story 83-1b), [`historique_du_decompte`], [`list_valid_for_company`],
//! [`rates_not_valid`], [`ensure_rates_valid`], [`key_exists_in_tx`] (clé
//! `(company_id, jurisdiction, rate, valid_from)`), [`canonical_category_in_tx`],
//! [`has_overlap_in_category`] (le non-chevauchement se juge par juridiction et
//! par catégorie), et le décompte de contrôle du seed (taux `CH` actifs). Seules
//! [`list_all_by_company`] (historique, export) et [`find_by_id_for_company`]
//! restent sans filtre et rendent la colonne. Les modifications
//! ([`update_for_company`], [`deactivate_for_company`]) ne touchent qu'un taux
//! **suisse** : un taux d'une autre juridiction rend `NotFound`, le dépôt se
//! gardant lui-même (choix C-1c-23). Tous les appelants actuels passent
//! [`Juridiction::CH`] (les documents de Kesh sont suisses, C-1c-14), sauf les
//! avertissements d'une écriture codée, qui passent la juridiction du code.
//!
//! **Les taux figés** (Story 84-2, AC-9, C-2-9, C-2-10) : un changement qui
//! modifierait le taux résolu à la date d'une ligne comptée par un décompte de
//! TVA déposé est refusé `VAT_RATE_FROZEN`, **dans** les trois fonctions
//! d'écriture ([`create_for_company`], [`update_for_company`],
//! [`deactivate_for_company`]) — l'installation du jeu suisse en hérite. Une
//! ligne comptée relève d'un taux si sa catégorie (instantané, par valeur)
//! égale celle du taux **et** que le taux porte la juridiction du formulaire
//! ([`super::vat_form::JURIDICTION_DU_FORMULAIRE`]). Le libellé seul reste
//! libre ; raccourcir la validité **après** la dernière ligne comptée aussi
//! (changement de taux légal, Q-2-2). La lecture des lignes comptées vit dans
//! `vat_returns` ([`super::vat_returns::counted_line_in_rate_range_in_tx`]) et
//! ne lit pas `vat_rates`.

use std::collections::BTreeSet;

use chrono::NaiveDate;
use kesh_core::accounting::juridiction::Juridiction;
use rust_decimal::Decimal;
use sqlx::mysql::MySqlPool;
use sqlx::{MySql, Transaction};

use crate::entities::{InvoiceLine, NewVatRate, UpdateVatRate, VatRate};
use crate::errors::{DbError, VatRateBasis, map_db_error};

/// La portée d'un jugement de taux (Story tva1-2a, #395).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PorteeTaux {
    /// Valide **à cette date** : actif, `valid_from <= date < valid_to`. Un
    /// document (facture, avoir).
    ALaDate(NaiveDate),
    /// **Non échu à ce jour** : actif, `valid_to` absente ou postérieure au jour ;
    /// un taux futur est admis. Un article (choix C-2-3) et la liste par défaut
    /// de `GET /vat-rates` (tva1-1a).
    NonEchuAu(NaiveDate),
    /// **Tel qu'il était à cette date**, actif ou non : `valid_from <= date <
    /// valid_to`, sans `active = TRUE`. **Réservée au décompte de TVA** (Story
    /// 83-1b, C-1-17) : un taux désactivé après coup (soft-delete, jamais de
    /// suppression) garde ses écritures passées dans le formulaire de leur
    /// période. La validation d'un document n'emploie jamais cette portée
    /// ([`rates_not_valid`], [`list_valid_for_company`] et
    /// [`find_for_category_at_date`] ne la reçoivent pas).
    Historique(NaiveDate),
}

/// Le fragment des dates du prédicat daté (une date, liée deux fois) — **écrit
/// une seule fois** : [`PREDICAT_A_LA_DATE`] et [`PREDICAT_HISTORIQUE`] le
/// composent (Story 83-1b, C-1-21).
macro_rules! fragment_des_dates {
    () => {
        "valid_from <= ? AND (valid_to IS NULL OR ? < valid_to)"
    };
}

/// Le prédicat daté, première forme (une date, liée deux fois).
const PREDICAT_A_LA_DATE: &str = concat!("active = TRUE AND ", fragment_des_dates!());

/// Le prédicat daté du décompte : le même fragment, sans `active = TRUE`.
const PREDICAT_HISTORIQUE: &str = fragment_des_dates!();

/// Le prédicat daté, seconde forme (un jour, lié une fois).
const PREDICAT_NON_ECHU_AU: &str = "active = TRUE AND (valid_to IS NULL OR ? < valid_to)";

impl PorteeTaux {
    /// Le jour qui juge (nommé `jour` : la garde `date_du_jour_garde.rs` relève
    /// toute méthode `date` sans argument, la forme du jour tiré d'un instant).
    pub fn jour(self) -> NaiveDate {
        match self {
            Self::ALaDate(d) | Self::NonEchuAu(d) | Self::Historique(d) => d,
        }
    }

    /// Le fragment SQL du prédicat, et les dates à lier dans l'ordre de ses `?`.
    fn predicat(self) -> (&'static str, Vec<NaiveDate>) {
        match self {
            Self::ALaDate(d) => (PREDICAT_A_LA_DATE, vec![d, d]),
            Self::NonEchuAu(d) => (PREDICAT_NON_ECHU_AU, vec![d]),
            Self::Historique(d) => (PREDICAT_HISTORIQUE, vec![d, d]),
        }
    }
}

/// Liste de colonnes des `SELECT … FROM vat_rates` mappés sur [`VatRate`]
/// (`FromRow` par nom → toutes les colonnes du struct doivent être présentes,
/// `category` et `version` compris — Story 11-1).
const VAT_RATE_COLS: &str = "id, company_id, category, label, rate, valid_from, valid_to, active, \
     version, created_at, updated_at, jurisdiction";

/// Story 9-2b — Liste **tous** les taux TVA d'une company sans filtre `active`,
/// pour l'export global ZIP et la **vue historique admin** (Story 11-1). Tri
/// stable `id ASC` (le handler ré-ordonne pour l'affichage admin).
pub async fn list_all_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<VatRate>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, VatRate>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_RATE_COLS} FROM vat_rates WHERE company_id = ? ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Story tva1-2a (#395, AC-1) — les taux d'une société **valides selon la
/// portée**, triés par taux décroissant : `ALaDate(d)` pour `GET
/// /vat-rates?date=d`, `NonEchuAu(aujourd'hui)` pour la liste par défaut
/// (tva1-1a, AC-12 : sans les taux échus, les taux futurs compris). Générique sur
/// l'exécuteur (pool ou transaction).
pub async fn list_valid_for_company<'e, E>(
    executor: E,
    company_id: i64,
    jurisdiction: Juridiction,
    portee: PorteeTaux,
) -> Result<Vec<VatRate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let (predicat, dates) = portee.predicat();
    let sql = format!(
        "SELECT {VAT_RATE_COLS} FROM vat_rates \
         WHERE company_id = ? AND jurisdiction = ? AND {predicat} ORDER BY rate DESC"
    );
    let mut query = sqlx::query_as::<_, VatRate>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(jurisdiction.as_str());
    for d in dates {
        query = query.bind(d);
    }
    query.fetch_all(executor).await.map_err(map_db_error)
}

/// Story tva1-2a (#395, AC-1) — **le** contrôle des taux d'un document ou d'un
/// article : rend les taux de `rates` qui **ne sont pas** valides pour la
/// société selon la portée (vide = tout est accepté), dédupliqués et en ordre
/// croissant.
///
/// Déduplique par `BTreeSet<Decimal>` (scale-invariant : `8.1`, `8.10`, `8.100`
/// sont un seul taux, comme `DECIMAL(5,2)`), puis émet **une** requête
/// `SELECT DISTINCT rate … WHERE company_id = ? AND <prédicat> AND rate IN (…)`.
/// Une liste vide est acceptée sans requête. Un taux échu, désactivé, futur
/// (`ALaDate`) ou inconnu de la société est refusé. Générique sur l'exécuteur :
/// dans une transaction, passer `&mut *tx` (sous REPEATABLE READ, une lecture
/// hors transaction ne voit pas le même état). Lecture **sans verrou**.
pub async fn rates_not_valid<'e, E>(
    executor: E,
    company_id: i64,
    jurisdiction: Juridiction,
    portee: PorteeTaux,
    rates: &[Decimal],
) -> Result<Vec<Decimal>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let uniques: BTreeSet<Decimal> = rates.iter().copied().collect();
    if uniques.is_empty() {
        return Ok(Vec::new());
    }
    let (predicat, dates) = portee.predicat();
    let marques = std::iter::repeat_n("?", uniques.len())
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "SELECT DISTINCT rate FROM vat_rates \
         WHERE company_id = ? AND jurisdiction = ? AND {predicat} AND rate IN ({marques})"
    );
    let mut query = sqlx::query_scalar::<_, Decimal>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(jurisdiction.as_str());
    for d in dates {
        query = query.bind(d);
    }
    for r in &uniques {
        query = query.bind(*r);
    }
    let valides: BTreeSet<Decimal> = query
        .fetch_all(executor)
        .await
        .map_err(map_db_error)?
        .into_iter()
        .collect();
    Ok(uniques
        .into_iter()
        .filter(|r| !valides.contains(r))
        .collect())
}

/// [`rates_not_valid`], ou le refus [`DbError::VatRatesNotValidAtDate`] qui
/// nomme la date de la portée, les taux refusés et la base du jugement.
pub async fn ensure_rates_valid<'e, E>(
    executor: E,
    company_id: i64,
    jurisdiction: Juridiction,
    portee: PorteeTaux,
    basis: VatRateBasis,
    rates: &[Decimal],
) -> Result<(), DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let refuses = rates_not_valid(executor, company_id, jurisdiction, portee, rates).await?;
    if refuses.is_empty() {
        Ok(())
    } else {
        Err(DbError::VatRatesNotValidAtDate {
            date: portee.jour(),
            rates: refuses,
            basis,
        })
    }
}

/// Story tva1-2a (#395, AC-5, AC-7) — les taux des **seules lignes chiffrées**
/// d'une facture lue en base : un commentaire ou un titre porte un taux neutre,
/// qui n'est pas un taux appliqué. Seul point de collecte côté dépôt (validation
/// et avoir) ; la route a le sien, sur `NewInvoiceLine`.
pub fn rates_of_priced_lines(lines: &[InvoiceLine]) -> Vec<Decimal> {
    lines
        .iter()
        .filter(|l| l.line_type.is_priced())
        .map(|l| l.vat_rate)
        .collect()
}

/// Story 11-1 — **le** taux d'une catégorie en vigueur à une date donnée.
///
/// Prédicat daté de [`PorteeTaux::ALaDate`]. **Déterministe** (au plus une
/// ligne) grâce à l'invariant de non-chevauchement par catégorie (cf.
/// [`has_overlap_in_category`]). Destinée à l'assistant de saisie de facture
/// (résolution catégorie→taux à une date). Le rapport TVA (Story 11-2) groupe par
/// `vat_rate` snapshoté sur la ligne et n'en a pas besoin.
///
/// **Générique sur l'exécuteur** (Story tva1-4b, AC-5) : un pool, ou la
/// transaction d'une écriture (`&mut **tx`) — les avertissements base × taux
/// d'une écriture codée lisent le taux dans sa transaction.
pub async fn find_for_category_at_date<'e, E>(
    executor: E,
    company_id: i64,
    jurisdiction: Juridiction,
    category: &str,
    date: NaiveDate,
) -> Result<Option<VatRate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    taux_de_categorie(
        executor,
        company_id,
        jurisdiction,
        category,
        PorteeTaux::ALaDate(date),
    )
    .await
}

/// Story 83-1b (AC-5, C-1-17) — **le** taux d'une catégorie **tel qu'il était**
/// à une date, taux désactivé compris : l'accès du **décompte de TVA**, jamais
/// celui d'un document.
///
/// Prédicat de [`PorteeTaux::Historique`], même corps que
/// [`find_for_category_at_date`]. Le non-chevauchement ne se contrôle qu'entre
/// taux actifs ([`has_overlap_in_category`]) : un taux désactivé peut en
/// chevaucher un actif ; l'actif l'emporte, puis le plus récent (`ORDER BY
/// active DESC, id DESC`), d'où une lecture déterministe.
pub async fn find_for_category_at_date_historique<'e, E>(
    executor: E,
    company_id: i64,
    jurisdiction: Juridiction,
    category: &str,
    date: NaiveDate,
) -> Result<Option<VatRate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    taux_de_categorie(
        executor,
        company_id,
        jurisdiction,
        category,
        PorteeTaux::Historique(date),
    )
    .await
}

/// Le corps commun des deux accès datés à un taux de catégorie : la requête,
/// ses liaisons et `jurisdiction = ?` ne s'écrivent qu'ici ; seuls la portée et
/// l'ordre diffèrent (l'ordre ne sert qu'à l'historique, l'accès du document
/// étant déterministe par le non-chevauchement des taux actifs).
async fn taux_de_categorie<'e, E>(
    executor: E,
    company_id: i64,
    jurisdiction: Juridiction,
    category: &str,
    portee: PorteeTaux,
) -> Result<Option<VatRate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let ordre = match portee {
        PorteeTaux::Historique(_) => " ORDER BY active DESC, id DESC",
        PorteeTaux::ALaDate(_) | PorteeTaux::NonEchuAu(_) => "",
    };
    let (predicat, dates) = portee.predicat();
    let sql = format!(
        "SELECT {VAT_RATE_COLS} FROM vat_rates \
         WHERE company_id = ? AND jurisdiction = ? AND category = ? AND {predicat}{ordre} LIMIT 1"
    );
    let mut query = sqlx::query_as::<_, VatRate>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(jurisdiction.as_str())
        .bind(category);
    for d in dates {
        query = query.bind(d);
    }
    query.fetch_optional(executor).await.map_err(map_db_error)
}

/// Story 83-1b (décision Q-1-8) — tous les taux d'une juridiction, **actifs ou
/// non**, triés par catégorie puis début de validité : l'historique dont le
/// formulaire de décompte se sert pour reconnaître la diminution d'une vente
/// d'une période ancienne (`EntreeFormulaire::historique_des_taux`). Elle ne
/// choisit le taux d'aucune ligne (les taux des lignes passent par
/// [`find_for_category_at_date_historique`]).
pub async fn historique_du_decompte<'e, E>(
    executor: E,
    company_id: i64,
    jurisdiction: Juridiction,
) -> Result<Vec<VatRate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, VatRate>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_RATE_COLS} FROM vat_rates WHERE company_id = ? AND jurisdiction = ? \
         ORDER BY category, valid_from, id"
    )))
    .bind(company_id)
    .bind(jurisdiction.as_str())
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Story 82-3b (revue de code P1, M-1) — les **périodes** de taux des
/// `categories` d'une juridiction qui couvrent au moins un jour de `[du, au]`,
/// en **une** requête, triées par catégorie puis `valid_from`.
///
/// Le prédicat est celui de [`PorteeTaux::ALaDate`], lié à `(au, du)` au lieu
/// de `(d, d)` : `active AND valid_from <= au AND (valid_to IS NULL OR du <
/// valid_to)` — toute période valide à une date de l'intervalle est rendue.
/// Chaque date se résout ensuite **en mémoire** par [`taux_resolu`], qui rend
/// ce que [`find_for_category_at_date`] rendrait à cette date (test
/// `periodes_et_taux_resolu_egalent_la_lecture_datee`). Sert une lecture qui
/// juge beaucoup de dates distinctes (la page du recodage) sans une requête
/// par date. Liste vide ou `au < du` : aucune requête. Lecture **sans
/// verrou**, générique sur l'exécuteur.
pub async fn periodes_des_categories<'e, E>(
    executor: E,
    company_id: i64,
    jurisdiction: Juridiction,
    categories: &[String],
    du: NaiveDate,
    au: NaiveDate,
) -> Result<Vec<VatRate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    if categories.is_empty() || au < du {
        return Ok(Vec::new());
    }
    let marques = vec!["?"; categories.len()].join(", ");
    let sql = format!(
        "SELECT {VAT_RATE_COLS} FROM vat_rates \
         WHERE company_id = ? AND jurisdiction = ? AND category IN ({marques}) \
           AND {PREDICAT_A_LA_DATE} ORDER BY category, valid_from, id"
    );
    let mut query = sqlx::query_as::<_, VatRate>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(jurisdiction.as_str());
    for c in categories {
        query = query.bind(c);
    }
    query
        .bind(au)
        .bind(du)
        .fetch_all(executor)
        .await
        .map_err(map_db_error)
}

/// Le taux d'une catégorie à une date parmi des `periodes` lues par
/// [`periodes_des_categories`] (d'une seule juridiction) : la période active
/// telle que `valid_from <= date` et (`valid_to` absente ou `date <
/// valid_to`) — le prédicat de [`PorteeTaux::ALaDate`], borne de fin exclusive.
/// La catégorie se compare **à la casse près seulement** : la collation de la
/// colonne (`utf8mb4_unicode_ci`) ignore aussi les accents, `ß`/`ss` et les
/// espaces de fin, que cette comparaison ne reconnaît pas. Limite sans effet
/// tant que les catégories d'une société s'écrivent d'une seule graphie (la
/// canonique du premier taux, `canonical_category_in_tx`) ; une graphie
/// différente de la collation donnerait ici « taux absent » là où la lecture
/// datée rend un taux (figé par le test
/// `taux_resolu_ne_compare_la_categorie_qu_a_la_casse`).
/// Au plus une période répond (non-chevauchement par catégorie,
/// [`has_overlap_in_category`]).
pub fn taux_resolu(periodes: &[VatRate], category: &str, date: NaiveDate) -> Option<Decimal> {
    let categorie = category.to_lowercase();
    periodes
        .iter()
        .find(|p| {
            p.active
                && p.category.to_lowercase() == categorie
                && p.valid_from <= date
                && p.valid_to.is_none_or(|fin| date < fin)
        })
        .map(|p| p.rate)
}

/// Story tva1-1a (déplacée ici par la tva1-2a, AC-12) — une clé `(company_id,
/// jurisdiction, rate, valid_from)` existe-t-elle déjà, active ou non ? Lecture
/// non datée : l'installation du jeu suisse ne réinstalle pas un taux dont la clé
/// est prise.
pub async fn key_exists_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    jurisdiction: Juridiction,
    rate: Decimal,
    valid_from: NaiveDate,
) -> Result<bool, DbError> {
    let exists: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM vat_rates WHERE company_id = ? AND jurisdiction = ? AND rate = ? \
         AND valid_from = ? LIMIT 1",
    )
    .bind(company_id)
    .bind(jurisdiction.as_str())
    .bind(rate)
    .bind(valid_from)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(exists.is_some())
}

/// Story tva1-1a (déplacée ici par la tva1-2a, AC-12) — la graphie
/// **canonique** d'une catégorie parmi les taux de la société, actifs ou non
/// (`utf8mb4_unicode_ci` : `"EXEMPT"` désigne `exempt`), ou `None` si aucun taux
/// ne la porte. Lecture non datée : elle contrôle la catégorie d'un code TVA
/// contre les catégories des taux de **sa** juridiction (Story 81-1c, AC-4),
/// non le taux d'un document.
pub async fn canonical_category_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    jurisdiction: Juridiction,
    category: &str,
) -> Result<Option<String>, DbError> {
    sqlx::query_scalar(
        "SELECT category FROM vat_rates WHERE company_id = ? AND jurisdiction = ? \
         AND category = ? ORDER BY id LIMIT 1",
    )
    .bind(company_id)
    .bind(jurisdiction.as_str())
    .bind(category)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Story 86-1b (C-1b-2) — les catégories **distinctes** des taux de la société
/// pour une juridiction, taux échus et inactifs compris, dans la graphie de la
/// base (canonique), triées. Lecture non datée : la proposition des codes
/// d'activité s'en sert pour savoir quelles catégories proposer.
pub async fn categories_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    jurisdiction: Juridiction,
) -> Result<Vec<String>, DbError> {
    sqlx::query_scalar(
        "SELECT DISTINCT category FROM vat_rates WHERE company_id = ? AND jurisdiction = ? \
         ORDER BY category",
    )
    .bind(company_id)
    .bind(jurisdiction.as_str())
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Cherche un taux par id, scopé company (helper interne post-mutation).
pub async fn find_by_id_for_company(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<Option<VatRate>, DbError> {
    sqlx::query_as::<_, VatRate>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_RATE_COLS} FROM vat_rates WHERE company_id = ? AND id = ?"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Story 81-1c (AC-3) — [`find_by_id_for_company`], réduit aux taux **suisses** :
/// un taux d'une autre juridiction est rendu `None`, comme un taux absent. Garde
/// des modifications par les routes suisses ([`update_for_company`],
/// [`deactivate_for_company`]).
async fn find_suisse_for_company(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<Option<VatRate>, DbError> {
    Ok(find_by_id_for_company(tx, company_id, id)
        .await?
        .filter(|r| r.juridiction() == Some(Juridiction::CH)))
}

/// Story 11-1 — détecte si un taux **actif** de la même catégorie chevauche la
/// période `[valid_from, valid_to)` proposée (en excluant `exclude_id`, utile
/// sur un UPDATE ; passer `0` à la création — aucun id réel n'est 0).
///
/// Prédicat de chevauchement de deux intervalles avec `valid_to NULL` (=+∞) :
/// `new.valid_from < COALESCE(existing.valid_to, '9999-12-31') AND
///  existing.valid_from < COALESCE(new.valid_to, '9999-12-31')`. Le `COALESCE`
/// est obligatoire — sans lui, `x < NULL` vaut NULL/faux en SQL et raterait le
/// chevauchement (cas dominant : taux seedés `valid_to NULL`). Deux plages
/// adjacentes (`valid_to_A == valid_from_B`) ne chevauchent **pas** (borne
/// `valid_to` exclusive).
///
/// **À appeler sous sentinel lock** (la garantie de non-chevauchement est une
/// contrainte cross-row, pas exprimable par une UNIQUE MariaDB).
///
/// Story 81-1c (AC-3) : le non-chevauchement se juge **par juridiction et par
/// catégorie** — un taux `DE` `normal` ne chevauche pas le `normal` suisse.
pub async fn has_overlap_in_category(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    jurisdiction: Juridiction,
    category: &str,
    valid_from: NaiveDate,
    valid_to: Option<NaiveDate>,
    exclude_id: i64,
) -> Result<bool, DbError> {
    let exists: Option<(i64,)> = sqlx::query_as(
        "SELECT 1 FROM vat_rates \
         WHERE company_id = ? AND jurisdiction = ? AND category = ? AND active = TRUE \
           AND id <> ? \
           AND ? < COALESCE(valid_to, '9999-12-31') \
           AND valid_from < COALESCE(?, '9999-12-31') \
         LIMIT 1",
    )
    .bind(company_id)
    .bind(jurisdiction.as_str())
    .bind(category)
    .bind(exclude_id)
    .bind(valid_from)
    .bind(valid_to)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(exists.is_some())
}

/// Story 84-2 (AC-9) — une validité semi-ouverte `[from, to)` (`None` = +∞)
/// convertie **une fois** en bornes incluses `(from, to − 1 jour)` (`None` pour
/// +∞) ; `None` si elle est vide (`to <= from`).
pub(crate) fn bornes_incluses(
    from: NaiveDate,
    to_exclusive: Option<NaiveDate>,
) -> Option<(NaiveDate, Option<NaiveDate>)> {
    match to_exclusive {
        None => Some((from, None)),
        Some(to) if to <= from => None,
        Some(to) => to.pred_opt().map(|veille| (from, Some(veille))),
    }
}

/// Story 84-2 (AC-9) — les dates dont un changement de **fin** de validité
/// déplace le taux résolu : l'intervalle entre l'ancienne et la nouvelle fin
/// (exclusives, `None` = +∞), borné par le début de validité, en semi-ouvert ;
/// `None` si la fin ne change pas.
pub(crate) fn plage_du_changement_de_fin(
    valid_from: NaiveDate,
    ancienne: Option<NaiveDate>,
    nouvelle: Option<NaiveDate>,
) -> Option<(NaiveDate, Option<NaiveDate>)> {
    if ancienne == nouvelle {
        return None;
    }
    // La plus petite fin ouvre la plage, la plus grande la ferme (+∞ est la
    // plus grande).
    let (petite, grande) = match (ancienne, nouvelle) {
        (Some(a), Some(n)) => (a.min(n), Some(a.max(n))),
        (Some(x), None) | (None, Some(x)) => (x, None),
        (None, None) => return None,
    };
    Some((petite.max(valid_from), grande))
}

/// Story 84-2 (AC-9) — refuse `VAT_RATE_FROZEN` si la plage semi-ouverte
/// `[from, to)` d'un taux de catégorie `category` et de juridiction
/// `juridiction` contient la date d'une ligne comptée par un décompte déposé.
/// Un taux d'une autre juridiction que celle du formulaire ne relève d'aucune
/// ligne comptée et passe sans lecture.
async fn refuser_si_ligne_comptee(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    vat_rate_id: Option<i64>,
    juridiction: Option<Juridiction>,
    category: &str,
    plage: Option<(NaiveDate, Option<NaiveDate>)>,
) -> Result<(), DbError> {
    if juridiction != Some(super::vat_form::JURIDICTION_DU_FORMULAIRE) {
        return Ok(());
    }
    let Some((from, to)) = plage.and_then(|(from, to)| bornes_incluses(from, to)) else {
        return Ok(());
    };
    match super::vat_returns::counted_line_in_rate_range_in_tx(tx, company_id, category, from, to)
        .await?
    {
        None => Ok(()),
        Some(l) => Err(DbError::VatRateFrozen {
            vat_rate_id,
            vat_return_id: l.vat_return_id,
            period_start: l.period_start,
            period_end: l.period_end,
            entry_date: l.entry_date,
        }),
    }
}

/// Story 11-1 — crée un taux TVA (CRUD admin). À appeler **sous sentinel lock**,
/// après vérification de non-chevauchement par le handler. Retourne le taux créé.
///
/// Story 84-2 (AC-9) : refusé `VAT_RATE_FROZEN` si sa validité contient la date
/// d'une ligne comptée de sa catégorie (juridiction du formulaire).
pub async fn create_for_company(
    tx: &mut Transaction<'_, MySql>,
    new: &NewVatRate,
) -> Result<VatRate, DbError> {
    refuser_si_ligne_comptee(
        tx,
        new.company_id,
        None,
        Some(new.jurisdiction),
        &new.category,
        Some((new.valid_from, new.valid_to)),
    )
    .await?;
    let result = sqlx::query(
        "INSERT INTO vat_rates \
            (company_id, jurisdiction, category, label, rate, valid_from, valid_to, active, \
             version) \
         VALUES (?, ?, ?, ?, ?, ?, ?, TRUE, 0)",
    )
    .bind(new.company_id)
    .bind(new.jurisdiction.as_str())
    .bind(&new.category)
    .bind(&new.label)
    .bind(new.rate)
    .bind(new.valid_from)
    .bind(new.valid_to)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;

    let id = result.last_insert_id() as i64;
    find_by_id_for_company(tx, new.company_id, id)
        .await?
        .ok_or_else(|| {
            DbError::Invariant(format!("vat_rate create: id={id} not found post-insert"))
        })
}

/// Story 11-1 — modifie un taux existant (`label`, `valid_to`, `active`) avec
/// **verrou optimiste** (`version`). `rate` et `category` ne sont pas
/// modifiables. À appeler **sous sentinel lock**. Conflit de version →
/// `DbError::OptimisticLockConflict` (mappé HTTP 409). Un taux d'une autre
/// juridiction que `CH` → `NotFound` (Story 81-1c, AC-3 : les routes suisses ne
/// modifient qu'un taux suisse).
///
/// Story 84-2 (AC-9) : refusé `VAT_RATE_FROZEN` si la fin de validité change et
/// que l'intervalle entre l'ancienne et la nouvelle fin contient la date d'une
/// ligne comptée de sa catégorie, ou si `active` change et que la validité en
/// contient une ; le libellé seul reste libre.
pub async fn update_for_company(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    fields: &UpdateVatRate,
    expected_version: i32,
) -> Result<VatRate, DbError> {
    let existing = find_suisse_for_company(tx, company_id, id).await?;
    let existing = match existing {
        Some(v) => v,
        None => return Err(DbError::NotFound),
    };
    if existing.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    let plage = if fields.active != existing.active {
        // La validité entière, sous l'ancienne et la nouvelle fin.
        let fin = match (existing.valid_to, fields.valid_to) {
            (Some(a), Some(n)) => Some(a.max(n)),
            _ => None,
        };
        Some((existing.valid_from, fin))
    } else {
        plage_du_changement_de_fin(existing.valid_from, existing.valid_to, fields.valid_to)
    };
    refuser_si_ligne_comptee(
        tx,
        company_id,
        Some(existing.id),
        existing.juridiction(),
        &existing.category,
        plage,
    )
    .await?;

    let rows = sqlx::query(
        "UPDATE vat_rates SET label = ?, valid_to = ?, active = ?, version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ?",
    )
    .bind(&fields.label)
    .bind(fields.valid_to)
    .bind(fields.active)
    .bind(id)
    .bind(company_id)
    .bind(expected_version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();

    if rows == 0 {
        return Err(DbError::OptimisticLockConflict);
    }

    find_by_id_for_company(tx, company_id, id)
        .await?
        .ok_or(DbError::NotFound)
}

/// Story 11-1 — désactive (soft-delete) un taux : `active = FALSE`, verrou
/// optimiste. **Jamais de hard-delete** (audit-trail : un taux a pu servir à
/// des factures/écritures historiques). À appeler **sous sentinel lock**. Un
/// taux d'une autre juridiction que `CH` → `NotFound` (Story 81-1c, AC-3).
///
/// Story 84-2 (AC-9, Q-2-6) : refusé `VAT_RATE_FROZEN` si la validité contient
/// la date d'une ligne comptée de sa catégorie — la voie est de raccourcir la
/// validité après la dernière ligne comptée.
pub async fn deactivate_for_company(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    expected_version: i32,
) -> Result<VatRate, DbError> {
    let existing = find_suisse_for_company(tx, company_id, id).await?;
    let existing = match existing {
        Some(v) => v,
        None => return Err(DbError::NotFound),
    };
    if existing.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    refuser_si_ligne_comptee(
        tx,
        company_id,
        Some(existing.id),
        existing.juridiction(),
        &existing.category,
        Some((existing.valid_from, existing.valid_to)),
    )
    .await?;

    let rows = sqlx::query(
        "UPDATE vat_rates SET active = FALSE, version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ?",
    )
    .bind(id)
    .bind(company_id)
    .bind(expected_version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();

    if rows == 0 {
        return Err(DbError::OptimisticLockConflict);
    }

    find_by_id_for_company(tx, company_id, id)
        .await?
        .ok_or(DbError::NotFound)
}

/// Les 4 taux suisses 2024+ posés par le seed, **dans l'ordre du seed** :
/// `(category, label, taux en centièmes de pour-cent)`, tous valides dès le
/// 2024-01-01 sans fin.
pub(crate) const DEFAULT_SWISS_RATES: [(&str, &str, i64); 4] = [
    ("normal", "product-vat-normal", 810),
    ("special", "product-vat-special", 380),
    ("reduced", "product-vat-reduced", 260),
    ("exempt", "product-vat-exempt", 0),
];

/// Seed transactionnel des 4 taux suisses 2024+ pour `company_id`
/// **dans la transaction du caller** (Path B onboarding, atomicité globale).
///
/// Rend les taux **réellement insérés**, dans l'ordre du seed (`normal`,
/// `special`, `reduced`, `exempt`) — Story 15-7a1 : quatre `INSERT IGNORE`
/// d'une ligne ; une ligne est insérée ssi `rows_affected == 1`, son id est
/// `last_insert_id`, la ligne rendue est relue par id. Un taux déjà présent
/// (UNIQUE `(company_id, rate, valid_from)`) n'est pas rendu ; un second appel
/// rend un `Vec` vide. **Ne commite jamais.**
///
/// Story 11-1 : pose explicitement `category` (`normal`/`special`/`reduced`/
/// `exempt`) — sinon le défaut `'custom'` casserait la continuité par catégorie.
/// **N'écrit pas elle-même d'audit** : l'appelant `finalize` écrit un
/// `vat_rate.created` par taux rendu (Story 15-7a2).
///
/// Story 84-2 (AC-9, AC-11 ; revue de code P1, L5) — **angle mort assumé** des
/// taux figés : cet écrivain ne passe pas par `refuser_si_ligne_comptee`. Il ne
/// sert qu'à l'onboarding (`routes/onboarding.rs`) et à la démo (`kesh-seed`),
/// avant tout dépôt de décompte, et `INSERT IGNORE` laisse un taux déjà présent
/// tel quel (clé `(company_id, jurisdiction, rate, valid_from)`).
pub async fn seed_default_swiss_rates_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
) -> Result<Vec<VatRate>, DbError> {
    let mut inserted = Vec::with_capacity(DEFAULT_SWISS_RATES.len());
    for (category, label, rate) in DEFAULT_SWISS_RATES {
        // `jurisdiction = 'CH'` écrite en toutes lettres (Story 81-1c, AC-3) : la
        // clé `(company_id, jurisdiction, rate, valid_from)` de l'`INSERT IGNORE`.
        let result = sqlx::query(
            "INSERT IGNORE INTO vat_rates \
                (company_id, jurisdiction, category, label, rate, valid_from, valid_to) \
             VALUES (?, ?, ?, ?, ?, '2024-01-01', NULL)",
        )
        .bind(company_id)
        .bind(Juridiction::CH.as_str())
        .bind(category)
        .bind(label)
        .bind(Decimal::new(rate, 2))
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;

        if result.rows_affected() == 1 {
            let id = i64::try_from(result.last_insert_id()).map_err(|_| {
                DbError::Invariant("last_insert_id overflow (vat_rates seed)".into())
            })?;
            let row = find_by_id_for_company(tx, company_id, id)
                .await?
                .ok_or_else(|| {
                    DbError::Invariant(format!("vat_rate {id} introuvable après INSERT (seed)"))
                })?;
            inserted.push(row);
        }
    }

    // Assertion post-seed (transforme un échec silencieux d'INSERT IGNORE en
    // erreur explicite). Borne `>= 4` : tolère qu'un admin ait déjà ajouté des
    // taux (re-finalize / re-seed). Les seuls taux `CH` actifs (Story 81-1c,
    // AC-3) : un taux étranger masquerait l'échec du seed suisse.
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM vat_rates WHERE company_id = ? AND jurisdiction = ? \
         AND active = TRUE",
    )
    .bind(company_id)
    .bind(Juridiction::CH.as_str())
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if count < 4 {
        return Err(DbError::Invariant(format!(
            "vat_rates seed failed: company_id={company_id} has {count} rows (expected ≥ 4)"
        )));
    }

    Ok(inserted)
}

/// Variante pool : ouvre une transaction interne, commit. *(`kesh_seed::seed_demo`
/// ne l'appelle plus depuis la Story 15-7b1 : il emploie la variante `_in_tx`
/// dans sa dernière transaction.)*
pub async fn seed_default_swiss_rates(pool: &MySqlPool, company_id: i64) -> Result<(), DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    seed_default_swiss_rates_in_tx(&mut tx, company_id).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(())
}

/// Story 84-2 (AC-9) — les deux fonctions pures des taux figés.
#[cfg(test)]
mod taux_figes {
    use super::{bornes_incluses, plage_du_changement_de_fin};
    use chrono::NaiveDate;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    /// La fin exclusive devient la veille ; +∞ reste ouvert ; vide si la fin
    /// n'est pas après le début.
    #[test]
    fn la_fin_exclusive_devient_la_veille() {
        assert_eq!(
            bornes_incluses(d(2026, 1, 1), Some(d(2026, 2, 10))),
            Some((d(2026, 1, 1), Some(d(2026, 2, 9))))
        );
        assert_eq!(
            bornes_incluses(d(2026, 1, 1), None),
            Some((d(2026, 1, 1), None))
        );
        assert_eq!(bornes_incluses(d(2026, 1, 1), Some(d(2026, 1, 1))), None);
        assert_eq!(
            bornes_incluses(d(2026, 1, 1), Some(d(2026, 1, 2))),
            Some((d(2026, 1, 1), Some(d(2026, 1, 1))))
        );
    }

    /// L'intervalle entre les deux fins, dans les deux sens, borné par le
    /// début ; rien si la fin ne change pas (M8).
    #[test]
    fn la_plage_va_de_l_ancienne_a_la_nouvelle_fin() {
        let debut = d(2024, 1, 1);
        assert_eq!(
            plage_du_changement_de_fin(debut, None, Some(d(2026, 2, 10))),
            Some((d(2026, 2, 10), None))
        );
        assert_eq!(
            plage_du_changement_de_fin(debut, Some(d(2026, 2, 10)), Some(d(2026, 5, 1))),
            Some((d(2026, 2, 10), Some(d(2026, 5, 1))))
        );
        assert_eq!(
            plage_du_changement_de_fin(debut, Some(d(2026, 5, 1)), Some(d(2026, 2, 10))),
            Some((d(2026, 2, 10), Some(d(2026, 5, 1))))
        );
        assert_eq!(
            plage_du_changement_de_fin(debut, Some(d(2026, 5, 1)), Some(d(2026, 5, 1))),
            None
        );
        assert_eq!(
            plage_du_changement_de_fin(d(2026, 3, 1), Some(d(2026, 1, 1)), None),
            Some((d(2026, 3, 1), None)),
            "bornée par le début de validité"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_SWISS_RATES, PorteeTaux};
    use chrono::NaiveDate;
    use kesh_core::accounting::vat_codes::TAUX_SUISSES_2018_2023;

    /// Story 83-1b (AC-5, C-1-21) — le prédicat du document est celui du
    /// décompte précédé de `active = TRUE AND ` : le fragment des dates n'est
    /// écrit qu'une fois, et les deux portées lient la même date deux fois.
    #[test]
    fn le_predicat_du_document_est_celui_du_decompte_plus_actif() {
        let d = NaiveDate::from_ymd_opt(2024, 3, 1).unwrap();
        let (document, dates_document) = PorteeTaux::ALaDate(d).predicat();
        let (decompte, dates_decompte) = PorteeTaux::Historique(d).predicat();
        assert_eq!(document, format!("active = TRUE AND {decompte}"));
        assert!(!decompte.contains("active"), "{decompte}");
        assert_eq!(dates_document, dates_decompte);
        assert_eq!(PorteeTaux::Historique(d).jour(), d);
    }

    /// Forme LaTeX d'un taux en centièmes de pour-cent, à la française (virgule
    /// décimale, espace insécable avant `\%` ; C-0-17 de l'epic TVA-4b, appliqué
    /// par la Story tva4b-7) : `810` → `8,1~\%`, `0` → `0~\%`.
    fn forme_latex(centiemes: i64) -> String {
        let entier = centiemes / 100;
        let decimales = format!("{:02}", centiemes % 100);
        let decimales = decimales.trim_end_matches('0');
        if decimales.is_empty() {
            format!("{entier}~\\%")
        } else {
            format!("{entier},{decimales}~\\%")
        }
    }

    /// **G1** (Story 15-14a, #539, C-15-14-13) — le manuel utilisateur cite les
    /// taux que Kesh pose à la création de la société, sur la **seule** ligne qui
    /// les énumère (la fiche article, `\textbf{Taux TVA}`), et aucun des taux d'avant 2024
    /// (2,5 %, 3,7 %, 7,7 %) ne survit dans un manuel, **quelle que soit sa
    /// graphie** : point ou virgule, zéro final, espace ou `\%` (revue de code
    /// P1, B-5 — la première version ne reconnaissait que `X.Y\%`).
    ///
    /// **Exception, Story tva1-1b (#394, AC-3, C-1b-7)** : les taux 2018-2023 que le jeu suisse
    /// installe (`TAUX_SUISSES_2018_2023`) se citent dans un chapitre du manuel utilisateur (`chapitres/utilisateur/`), **et là seulement**,
    /// à l'intérieur du bloc marqué `% taux-2018-2023:debut` … `% taux-2018-2023:fin` (patron
    /// de `bloc_marque`, G23) : G1 retire ce bloc avant de chercher les taux périmés, échoue si
    /// un marqueur manque, s'il n'est pas fermé ou si le bloc est vide, et exige que le bloc cite
    /// les trois taux non nuls sous la forme de [`forme_latex`]. Les autres `.tex` se jugent sans
    /// retrait. **Un taux 2018-2023 ne s'écrit donc dans un manuel qu'à l'intérieur du bloc.**
    ///
    /// Test pur (`#[test]`, sans base) : il lit les `.tex` depuis le dépôt.
    ///
    /// Les manuels sont coupés en chapitres (story 77-0, #1507) : le test parcourt
    /// **récursivement** `docs/manual/fr` (maîtres et `chapitres/**`) et cherche ses repères
    /// dans n'importe quel chapitre du manuel utilisateur, sans assemblage (ce crate n'a pas
    /// le helper de `kesh-api`). Positif de lecture dérivé de la liste fermée
    /// `docs/manual/chapitres.txt` : au moins autant de fichiers lus que de chapitres
    /// listés, et chaque chapitre listé lu et non vide — jamais un nombre en dur.
    #[test]
    fn le_manuel_cite_les_taux_poses_par_kesh() {
        let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let dir = racine.join("docs/manual/fr");
        let liste: Vec<String> = std::fs::read_to_string(racine.join("docs/manual/chapitres.txt"))
            .expect("lecture de docs/manual/chapitres.txt")
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(str::to_string)
            .collect();
        assert!(!liste.is_empty(), "docs/manual/chapitres.txt : liste vide");
        let mut tex: Vec<std::path::PathBuf> = Vec::new();
        let mut pile = vec![dir.clone()];
        while let Some(d) = pile.pop() {
            for entree in std::fs::read_dir(&d).expect("lecture de docs/manual/fr") {
                let chemin = entree.unwrap().path();
                if chemin.is_dir() {
                    pile.push(chemin);
                } else if chemin.extension().and_then(|e| e.to_str()) == Some("tex") {
                    tex.push(chemin);
                }
            }
        }
        let textes: Vec<(std::path::PathBuf, String)> = tex
            .into_iter()
            .map(|c| {
                let t = std::fs::read_to_string(&c).unwrap();
                (c, t)
            })
            .collect();
        for l in &liste {
            let f = dir.join("chapitres").join(format!("{l}.tex"));
            assert!(
                textes.iter().any(|(c, t)| *c == f && !t.trim().is_empty()),
                "chapitre listé non lu ou vide : {}",
                f.display()
            );
        }
        let utilisateur = dir.join("chapitres/utilisateur");
        // Le bloc 2018-2023 (tva1-1b, AC-3) : un seul fichier le porte, un chapitre du manuel
        // utilisateur ; il en est retiré avant la recherche des taux périmés.
        let mut porteurs = 0;
        let mut bloc_2018_2023 = String::new();
        let textes: Vec<(std::path::PathBuf, String)> = textes
            .into_iter()
            .map(|(c, t)| {
                if !t.contains(DEBUT_BLOC_2018_2023) && !t.contains(FIN_BLOC_2018_2023) {
                    return (c, t);
                }
                assert!(
                    c.starts_with(&utilisateur),
                    "bloc « {DEBUT_BLOC_2018_2023} » hors du manuel utilisateur : {}",
                    c.display()
                );
                let (reste, bloc) =
                    sans_le_bloc_2018_2023(&t).unwrap_or_else(|e| panic!("{} : {e}", c.display()));
                porteurs += 1;
                bloc_2018_2023 = bloc.to_string();
                (c, reste)
            })
            .collect();
        assert_eq!(
            porteurs, 1,
            "bloc « {DEBUT_BLOC_2018_2023} » : un seul chapitre doit le porter"
        );
        for taux in TAUX_SUISSES_2018_2023
            .iter()
            .filter(|t| t.rate_centiemes != 0)
        {
            let forme = forme_latex(taux.rate_centiemes);
            assert!(
                bloc_2018_2023.contains(&forme),
                "taux 2018-2023 {} ({forme}) absent du bloc « {DEBUT_BLOC_2018_2023} »",
                taux.category
            );
        }
        // Le manuel énumère les taux posés à un seul endroit (une règle s'écrit une fois).
        let repere = "\\textbf{Taux TVA}";
        let lignes: Vec<&str> = textes
            .iter()
            .filter(|(c, _)| c.starts_with(&utilisateur))
            .flat_map(|(_, t)| t.lines())
            .filter(|l| l.contains(repere))
            .collect();
        assert_eq!(
            lignes.len(),
            1,
            "une seule ligne « {repere} » attendue au manuel utilisateur : {lignes:?}"
        );
        for (categorie, _, taux) in DEFAULT_SWISS_RATES {
            let forme = forme_latex(taux);
            assert!(
                lignes[0].contains(&forme),
                "taux {categorie} ({forme}) absent de : {}",
                lignes[0]
            );
        }
        // 2.5 / 2,5 / 2.50, suivi d'un `%` ou `\%`, espace (insécable `~` comprise)
        // admise ; `\b` de tête : `12.5\%` n'est pas visé.
        let perimes = regex::Regex::new(r"\b(2[.,]50?|3[.,]70?|7[.,]70?)[ ~]?\\?%").unwrap();
        for (chemin, texte) in &textes {
            if let Some(m) = perimes.find(texte) {
                panic!("{} cite un taux périmé : {}", chemin.display(), m.as_str());
            }
        }
        assert!(
            textes.len() >= liste.len(),
            "fichiers lus : {}, chapitres listés : {}",
            textes.len(),
            liste.len()
        );
    }

    /// Marqueurs du seul passage où les taux 2018-2023 se citent (Story tva1-1b, AC-3).
    const DEBUT_BLOC_2018_2023: &str = "% taux-2018-2023:debut";
    const FIN_BLOC_2018_2023: &str = "% taux-2018-2023:fin";

    /// **Fonction pure de G1** — le source LaTeX **sans** le bloc marqué, et le bloc. Erreur si
    /// un marqueur manque ou est répété, si la fin précède le début (bloc non fermé), ou si le
    /// bloc est vide — jamais un retrait muet.
    fn sans_le_bloc_2018_2023(source: &str) -> Result<(String, &str), String> {
        for marqueur in [DEBUT_BLOC_2018_2023, FIN_BLOC_2018_2023] {
            match source.matches(marqueur).count() {
                0 => return Err(format!("marqueur « {marqueur} » absent")),
                1 => {}
                n => return Err(format!("marqueur « {marqueur} » répété {n} fois")),
            }
        }
        let i = source.find(DEBUT_BLOC_2018_2023).expect("compté") + DEBUT_BLOC_2018_2023.len();
        let j = source[i..]
            .find(FIN_BLOC_2018_2023)
            .map(|j| i + j)
            .ok_or_else(|| format!("bloc « {DEBUT_BLOC_2018_2023} » non fermé"))?;
        let bloc = &source[i..j];
        if bloc.trim().is_empty() {
            return Err(format!("bloc « {DEBUT_BLOC_2018_2023} » vide"));
        }
        let debut = i - DEBUT_BLOC_2018_2023.len();
        let fin = j + FIN_BLOC_2018_2023.len();
        Ok((format!("{}{}", &source[..debut], &source[fin..]), bloc))
    }

    /// Témoins de [`sans_le_bloc_2018_2023`] sur textes fabriqués.
    #[test]
    fn g1_le_retrait_du_bloc_2018_2023_echoue_fort() {
        let ok = "avant\n% taux-2018-2023:debut\n7.7\\%\n% taux-2018-2023:fin\napres";
        let (reste, bloc) = sans_le_bloc_2018_2023(ok).unwrap();
        assert_eq!(reste, "avant\n\napres");
        assert_eq!(bloc, "\n7.7\\%\n");
        // Marqueur absent, répété, fin avant début (non fermé), bloc vide.
        assert!(sans_le_bloc_2018_2023("% taux-2018-2023:debut\nx\n").is_err());
        assert!(sans_le_bloc_2018_2023("x\n% taux-2018-2023:fin\n").is_err());
        assert!(
            sans_le_bloc_2018_2023(
                "% taux-2018-2023:debut\na\n% taux-2018-2023:fin\n% taux-2018-2023:debut\n"
            )
            .is_err()
        );
        assert!(
            sans_le_bloc_2018_2023("% taux-2018-2023:fin\na\n% taux-2018-2023:debut\n").is_err()
        );
        assert!(
            sans_le_bloc_2018_2023("% taux-2018-2023:debut\n  \n% taux-2018-2023:fin").is_err()
        );
    }
}
