//! Repository `vat_lines` — les lectures des contrôles de fond d'une écriture
//! codée et de la proposition d'un code TVA (Story tva1-4b, #396).
//!
//! Les règles sont celles, pures, de `kesh_core::accounting::vat_lines`
//! (`controler_lignes`, `proposer_code`) ; ce module lit ce qu'elles jugent,
//! **dans la transaction de l'appelant** : le réglage TVA de la date
//! (`vat_settings::status_at_on`), les codes des lignes
//! (`vat_codes::find_by_id_for_company`, **non verrouillante**, C-0-4) et le taux
//! de chaque catégorie à la date (`vat_rates::find_for_category_at_date`, une
//! lecture par juridiction et catégorie — Story 81-1c).
//!
//! **Réemployable** (choix C-0-6) : [`controler_lignes`] sert la saisie et la
//! modification d'une écriture (`journal_entries`), et toute route qui codera des
//! lignes (Epic 82) ; [`proposer_code`] sert `GET /vat-codes/proposal`.
//!
//! **Course d'un changement de réglage — limite écrite** (C-4b-p2-1) : le
//! réglage se lit sans verrou, dans l'instantané `REPEATABLE READ` de la
//! transaction ; un réglage validé après cet instantané n'est pas vu.

use std::collections::{BTreeSet, HashMap, HashSet};

use chrono::NaiveDate;
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_form::CodeDuFormulaire;
use kesh_core::accounting::vat_lines::{
    self as core_vat_lines, AvertissementTva, CodeAvertissementTva, CodeLu, EntreeProposition,
    GenreDeDocument, LigneACoder, Proposition, TauxALaDate,
};
use kesh_core::accounting::vat_settings::StatutTva;
use kesh_core::chart_of_accounts::{AccountRole, AccountType};
use kesh_core::types::format_two_decimals;
use rust_decimal::Decimal;
use sqlx::{MySql, Transaction};

use super::{accounts, vat_codes, vat_rates, vat_settings};
use crate::entities::{NewJournalEntryLine, VatCode};
use crate::errors::{DbError, RefusDocumentTva};

/// Rôle (texte, `None` = aucun) et type (texte) des comptes d'une écriture, lus
/// par le contrôle des comptes sous son verrou partagé (`journal_entries`).
pub type RolesEtTypes = HashMap<i64, (Option<String>, String)>;

/// Ce que les contrôles lisent d'un code (`kind()`, `methods()`,
/// `juridiction()`) ; un genre ou une juridiction mal formés (que la base
/// refuse) sont un invariant rompu. **Seule construction** de `CodeLu` hors des
/// tests (Story 83-4a, C-4a-5).
///
/// Le chiffre posé se convertit par [`VatCode::form_box_u16`], sans seconde
/// conversion : une colonne `form_box` posée que la conversion ne rend pas (la
/// base la borne de 100 à 999, `chk_vat_codes_form_box`) est un
/// [`DbError::Invariant`], jamais un code sans chiffre — sans quoi la ligne
/// retomberait au chiffre déduit du taux, sans le dire.
pub fn code_lu(c: &VatCode) -> Result<CodeLu, DbError> {
    let kind = c.kind().ok_or_else(|| {
        DbError::Invariant(format!("vat_codes {} : genre inconnu {:?}", c.id, c.kind))
    })?;
    let jurisdiction = c.juridiction().ok_or_else(|| {
        DbError::Invariant(format!(
            "vat_codes {} : juridiction mal formée {:?}",
            c.id, c.jurisdiction
        ))
    })?;
    let form_box = match c.form_box {
        None => None,
        Some(brut) => Some(c.form_box_u16().ok_or_else(|| {
            DbError::Invariant(format!(
                "vat_codes {} : chiffre fixe hors bornes {brut}",
                c.id
            ))
        })?),
    };
    Ok(CodeLu {
        kind,
        jurisdiction,
        rate_category: c.rate_category.clone(),
        methods: c.methods(),
        active: c.active,
        deductible_pct: c.deductible_pct,
        form_box,
        reverse_charge: c.reverse_charge,
    })
}

/// Story 83-1b (AC-6, C-1a-12, C-1a-16) — ce que le formulaire de décompte lit
/// d'un code : [`code_lu`] (chiffre posé compris, Story 83-4a), et en plus
/// l'identifiant, le code court et le libellé. **Seule construction** de
/// `CodeDuFormulaire` hors des tests ; fonction pure.
pub fn code_du_formulaire(c: &VatCode) -> Result<CodeDuFormulaire, DbError> {
    Ok(CodeDuFormulaire {
        id: c.id,
        code: c.code.clone(),
        label: c.label.clone(),
        lu: code_lu(c)?,
        // Story 86-5a1 (AC-8, AC-25) : l'activité TDFN du code (86-1a).
        activity_id: c.activity_id,
    })
}

/// Le rôle (texte, `None` = aucun) et le type (texte) d'un compte, dans les
/// types de `kesh-core` que lisent les contrôles ([`LigneACoder`]) : la seule
/// conversion, partagée par [`controler_lignes`], l'assistant de TVA
/// (Story 82-1a) et la lecture du geste « attributs de ligne » (Story 82-2a).
/// Une valeur que `kesh-core` ne connaît pas rend
/// [`DbError::Invariant`].
pub fn role_et_type(
    role: Option<&str>,
    account_type: &str,
) -> Result<(Option<AccountRole>, AccountType), DbError> {
    let role = role
        .map(str::parse::<AccountRole>)
        .transpose()
        .map_err(DbError::Invariant)?;
    let account_type = account_type
        .parse::<AccountType>()
        .map_err(DbError::Invariant)?;
    Ok((role, account_type))
}

/// Les contrôles de fond d'une écriture codée (AC-4) et ses avertissements
/// base × taux (AC-5), dans la transaction de l'écriture, à sa date.
///
/// - `lignes` : les lignes de la requête, dans leur ordre (rangs 1-based) ;
/// - `comptes` : rôle et type de leurs comptes ([`RolesEtTypes`]) ;
/// - `codes_avant` : les codes des lignes avant la modification (vide à la
///   création ; exception du rang 2, C-4-15).
///
/// Un refus rend [`DbError::VatLineRefused`]. Le rôle et le type d'un compte ne
/// s'analysent qu'ici, quand le contrôle court : une valeur que `kesh-core` ne
/// connaît pas rend [`DbError::Invariant`].
///
/// Story 82-2a (AC-6, C-82-2-15) — mince appelant de [`controler_tva_in_tx`] :
/// convertit les lignes à enregistrer en [`LigneACoder`] (rang = position dans
/// la requête), puis délègue. Comportement inchangé pour ses deux appelants
/// (`create_in_tx_inner`, `update_in_tx`).
pub async fn controler_lignes(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    lignes: &[NewJournalEntryLine],
    comptes: &RolesEtTypes,
    codes_avant: &HashSet<i64>,
) -> Result<Vec<AvertissementTva>, DbError> {
    let mut a_coder = Vec::with_capacity(lignes.len());
    for (i, l) in lignes.iter().enumerate() {
        let (role, account_type) = comptes.get(&l.account_id).ok_or_else(|| {
            DbError::Invariant(format!("compte {} absent du contrôle", l.account_id))
        })?;
        let (role, account_type) = role_et_type(role.as_deref(), account_type)?;
        a_coder.push(LigneACoder {
            rang: i + 1,
            debit: l.debit,
            credit: l.credit,
            vat: l.vat.clone(),
            role,
            account_type,
        });
    }
    controler_tva_in_tx(tx, company_id, date, &a_coder, codes_avant).await
}

/// **La** fonction de dépôt des contrôles de fond d'une écriture codée (Story
/// 82-2a, AC-6, C-82-2-15 : extraite de [`controler_lignes`], sans changement
/// de comportement de ses appelants) : lit, dans la transaction de l'appelant,
/// le réglage TVA de la date (`status_at_on`), les codes des lignes (non
/// verrouillante, C-0-4) et le taux de chaque catégorie (une lecture par
/// catégorie), puis appelle `kesh_core::accounting::vat_lines::controler_lignes`.
///
/// - `lignes` : sous la forme que les deux sources fournissent — lignes à
///   enregistrer (`POST`, `PUT` : rang = position dans la requête) ou lignes en
///   base (geste « attributs de ligne » : rang = `line_order`, conversion
///   `line_attributes::lignes_a_coder`) ; le rôle et le type des comptes y sont
///   déjà analysés : la fonction ne lit pas les comptes ;
/// - `codes_avant` : les codes des lignes avant la modification (exception du
///   rang 2, C-4-15) ;
/// - **aucune exclusion de la contre-passation ici** : le site d'appel de la
///   création garde la sienne (`controle_tva_requis`, C-4-10) ; le geste
///   contrôle une contre-passation qu'on recode.
///
/// Un refus rend [`DbError::VatLineRefused`] ; sinon les avertissements.
pub async fn controler_tva_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    lignes: &[LigneACoder],
    codes_avant: &HashSet<i64>,
) -> Result<Vec<AvertissementTva>, DbError> {
    let statut = vat_settings::status_at_on(tx, company_id, date).await?;

    let ids: BTreeSet<i64> = lignes
        .iter()
        .filter_map(|l| l.vat.as_ref().map(|v| v.code_id))
        .collect();
    let mut codes: HashMap<i64, CodeLu> = HashMap::new();
    // Story 86-3 (AC-5) : l'activité des codes lus (`VatCode.activity_id`), que `CodeLu`
    // ne porte pas (C-3-1).
    let mut activite_du_code: HashMap<i64, i64> = HashMap::new();
    for id in ids {
        if let Some(c) = vat_codes::find_by_id_for_company(tx, company_id, id).await? {
            if let Some(a) = c.activity_id {
                activite_du_code.insert(id, a);
            }
            codes.insert(id, code_lu(&c)?);
        }
    }

    // Le taux de chaque (juridiction, catégorie) des codes, une lecture par
    // couple (Story 81-1c, AC-7.8 : le taux d'un code se lit dans sa juridiction).
    let categories: BTreeSet<(Juridiction, String)> = codes
        .values()
        .filter_map(|c| c.rate_category.clone().map(|cat| (c.jurisdiction, cat)))
        .collect();
    let mut taux: TauxALaDate = HashMap::new();
    for (jur, cat) in categories {
        let t = vat_rates::find_for_category_at_date(&mut **tx, company_id, jur, &cat, date)
            .await?
            .map(|r| r.rate);
        taux.insert((jur, cat), t);
    }

    let mut avertissements =
        core_vat_lines::controler_lignes(lignes, &statut, &codes, codes_avant, &taux)
            .map_err(DbError::VatLineRefused)?;
    // Story 86-3b (AC-3) — l'activité d'une ligne d'exportation : la règle pure,
    // puis l'appartenance à la société (une activité inactive est admise). Aucune
    // lecture sans activité posée.
    core_vat_lines::controler_activites_d_exportation(lignes, &statut, &codes)
        .map_err(DbError::VatLineRefused)?;
    let posees: Vec<(usize, i64)> = lignes
        .iter()
        .filter_map(|l| {
            l.vat
                .as_ref()
                .and_then(|v| v.activity_id)
                .map(|a| (l.rang, a))
        })
        .collect();
    if !posees.is_empty() {
        let ids: Vec<i64> = posees
            .iter()
            .map(|(_, a)| *a)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let connues = super::vat_activities::ids_de_la_societe(&mut **tx, company_id, &ids).await?;
        if let Some((rang, a)) = posees.iter().find(|(_, a)| !connues.contains(a)) {
            return Err(DbError::VatLineRefused(core_vat_lines::RefusTva {
                code: core_vat_lines::CodeRefusTva::ActivityNotFound,
                ligne: *rang,
                groupe: None,
                motif_non_assujetti: None,
                motif_activite: None,
                activite: Some(*a),
                piece_en_attente: false,
            }));
        }
    }
    // Story 86-3 (AC-5) — en TDFN ou au taux forfaitaire, avec au moins un code
    // d'activité : les taux nets de l'année, puis les avertissements de taux net, après
    // ceux de base × taux. Aucune lecture hors de ce cas (un refus n'y arrive pas).
    if let StatutTva::Assujetti { reglage, .. } = &statut
        && reglage.method.impot_au_decompte()
        && !activite_du_code.is_empty()
    {
        let activites: Vec<i64> = activite_du_code.values().copied().collect();
        let taux_nets =
            lire_taux_nets_in_tx(&mut **tx, company_id, reglage.year, &activites).await?;
        avertissements.extend(core_vat_lines::avertissements_taux_net_des_lignes(
            lignes,
            &statut,
            &activite_du_code,
            &taux_nets,
        ));
    }
    // Story 86-9 (R-10) — en TDFN ou au taux forfaitaire, une ligne que le
    // formulaire ne comptera pas : avertie ici, après les autres, jamais refusée.
    avertissements.extend(core_vat_lines::avertissements_lignes_non_servies(
        lignes,
        &statut,
        &codes,
        &activite_du_code.keys().copied().collect(),
    ));
    Ok(avertissements)
}

/// Story 86-3 (AC-5, AC-6, C-3-21) — **la** lecture des taux nets de la saisie :
/// les taux de l'année civile `annee` des `activites` données, en une requête non
/// verrouillante (`vat_net_rates::list_for_company_year`, Story 86-1a), filtrés en
/// mémoire. Appelée par [`controler_tva_in_tx`] et par l'assistant de TVA (avant
/// son `rollback`). Une méthode illisible est un [`DbError::Invariant`].
pub async fn lire_taux_nets_in_tx<'e, E>(
    executor: E,
    company_id: i64,
    annee: i32,
    activites: &[i64],
) -> Result<HashMap<i64, core_vat_lines::TauxNetLu>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    let annee = i16::try_from(annee)
        .map_err(|_| DbError::Invariant(format!("année {annee} hors bornes")))?;
    let mut sortie = HashMap::new();
    for t in super::vat_net_rates::list_for_company_year(executor, company_id, annee).await? {
        if !activites.contains(&t.activity_id) {
            continue;
        }
        let method = t.method().ok_or_else(|| {
            DbError::Invariant(format!(
                "taux net {} : méthode illisible « {} »",
                t.id, t.method
            ))
        })?;
        sortie.insert(
            t.activity_id,
            core_vat_lines::TauxNetLu {
                method,
                own_rate: t.own_rate,
            },
        );
    }
    Ok(sortie)
}

/// Le code proposé pour un compte à une date (AC-3), dans la transaction de
/// lecture de l'appelant, avec le statut TVA de la date ; `None` si le compte
/// est inconnu ou d'une autre société. Un compte archivé ou non imputable
/// reçoit la proposition comme un autre (c'est l'écriture qui le refusera).
pub async fn proposer_code(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    account_id: i64,
    date: NaiveDate,
) -> Result<Option<(Proposition, StatutTva)>, DbError> {
    let Some(compte) = accounts::find_by_id_in_company(&mut **tx, account_id, company_id).await?
    else {
        return Ok(None);
    };
    let lue = proposer_code_du_defaut(
        tx,
        company_id,
        None,
        None,
        compte.default_vat_code_id,
        date,
        None,
    )
    .await?;
    Ok(Some((lue.proposition, lue.statut)))
}

/// Un code lu dans la société, et ce que les règles en lisent ; `None` si le
/// code est inconnu ou d'une autre société.
async fn lire_code(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<Option<(VatCode, CodeLu)>, DbError> {
    match vat_codes::find_by_id_for_company(tx, company_id, id).await? {
        Some(c) => {
            let lu = code_lu(&c)?;
            Ok(Some((c, lu)))
        }
        None => Ok(None),
    }
}

/// Story 85-4a (AC-4) — **le** helper de lecture des équivalences d'un code
/// (méthode, cible, ce qu'on lit de la cible), pour le défaut du compte **et**
/// pour le code de l'article : une seule lecture pour les deux rangs. Les codes
/// cibles lus s'ajoutent à `lus`.
async fn lire_equivalences(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    code_id: i64,
    lus: &mut HashMap<i64, VatCode>,
) -> Result<Vec<(VatMethod, i64, CodeLu)>, DbError> {
    let mut equivalences = Vec::new();
    for e in vat_codes::equivalences_of_in_tx(tx, code_id).await? {
        let Some(methode) = e.method() else {
            continue;
        };
        if let Some((cible, lu)) = lire_code(tx, company_id, e.equivalent_code_id).await? {
            equivalences.push((methode, e.equivalent_code_id, lu));
            lus.insert(e.equivalent_code_id, cible);
        }
    }
    Ok(equivalences)
}

/// Un code (article ou défaut du compte) et, société assujettie, ses
/// équivalences ([`lire_equivalences`]) ; rien pour `None` ou un code inconnu.
#[allow(clippy::type_complexity)]
async fn lire_avec_equivalences(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: Option<i64>,
    assujettie: bool,
    lus: &mut HashMap<i64, VatCode>,
) -> Result<(Option<(i64, CodeLu)>, Vec<(VatMethod, i64, CodeLu)>), DbError> {
    let Some(id) = id else {
        return Ok((None, Vec::new()));
    };
    let Some((c, lu)) = lire_code(tx, company_id, id).await? else {
        return Ok((None, Vec::new()));
    };
    lus.insert(id, c);
    let eqs = if assujettie {
        lire_equivalences(tx, company_id, id, lus).await?
    } else {
        Vec::new()
    };
    Ok((Some((id, lu)), eqs))
}

/// Story 85-4a (AC-5, C-4a-18) — le taux d'un code à une date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TauxDuCode {
    /// La catégorie du code a un taux actif à la date.
    Taux(Decimal),
    /// Code sans catégorie (exportation, hors champ…) : taux 0.
    SansCategorie,
    /// La catégorie n'a aucun taux actif à la date : le taux envoyé reste.
    SansTaux,
}

impl TauxDuCode {
    /// Le taux à poser sur la ligne, `None` pour [`TauxDuCode::SansTaux`].
    pub fn taux(&self) -> Option<Decimal> {
        match self {
            Self::Taux(r) => Some(*r),
            Self::SansCategorie => Some(Decimal::ZERO),
            Self::SansTaux => None,
        }
    }
}

/// Story 85-4a (AC-5, C-4a-18) — **le** taux d'un code à une date, dans la
/// juridiction du code (`find_for_category_at_date` : taux actifs seulement).
/// Seule lecture du taux d'un code : article (jour de Zurich), ligne de facture
/// (date de la facture), compatibilité d'une proposition, et 85-7a.
pub async fn taux_du_code<'e, E>(
    executor: E,
    company_id: i64,
    code: &CodeLu,
    date: NaiveDate,
) -> Result<TauxDuCode, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let Some(categorie) = code.rate_category.as_deref() else {
        return Ok(TauxDuCode::SansCategorie);
    };
    Ok(
        match vat_rates::find_for_category_at_date(
            executor,
            company_id,
            code.jurisdiction,
            categorie,
            date,
        )
        .await?
        {
            Some(r) => TauxDuCode::Taux(r.rate),
            None => TauxDuCode::SansTaux,
        },
    )
}

/// Story 85-4a (AC-1, AC-3) — **le** contrôle d'un code posé sur un article ou
/// une ligne de vente : le code existe dans la société (`VAT_CODE_NOT_FOUND`,
/// même réponse pour une autre société), est actif si `exiger_actif`
/// (`VAT_CODE_INACTIVE` ; un brouillon ne le juge pas, la validation si), et
/// passe le contrôle de genre de `kesh-core` (`VAT_SALE_CODE_EXPECTED`). `line`
/// est la position 1-based de la ligne de facture (`None` pour un article).
pub async fn controler_code_de_vente(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    vat_code_id: i64,
    line: Option<usize>,
    exiger_actif: bool,
) -> Result<CodeLu, DbError> {
    let Some((_, lu)) = lire_code(tx, company_id, vat_code_id).await? else {
        return Err(DbError::VatDocumentRefused(
            RefusDocumentTva::CodeNotFound { line, vat_code_id },
        ));
    };
    if exiger_actif && !lu.active {
        return Err(DbError::VatDocumentRefused(
            RefusDocumentTva::CodeInactive { line, vat_code_id },
        ));
    }
    if !core_vat_lines::code_de_vente_admis(&lu) {
        return Err(DbError::VatDocumentRefused(
            RefusDocumentTva::SaleCodeExpected { line, vat_code_id },
        ));
    }
    Ok(lu)
}

/// Story 85-4a — un code lu dans la société (`None` si inconnu), exposé aux
/// dépôts des documents.
pub async fn code_lu_de_la_societe(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<Option<CodeLu>, DbError> {
    Ok(code_lu_avec_activite_de_la_societe(tx, company_id, id)
        .await?
        .map(|(lu, _, _)| lu))
}

/// Story 86-4c (AC-4) — la même lecture que [`code_lu_de_la_societe`], qui
/// garde du `VatCode` ce que `CodeLu` ne porte pas : l'activité
/// (`activity_id` posé) et le code court (`details.vatCode` d'un refus). Une
/// seule lecture par code ; `None` pour un code inconnu ou d'une autre société.
pub async fn code_lu_avec_activite_de_la_societe(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<Option<(CodeLu, bool, String)>, DbError> {
    Ok(lire_code(tx, company_id, id)
        .await?
        .map(|(c, lu)| (lu, c.activity_id.is_some(), c.code)))
}

/// Une ligne codée d'un document, pour la pré-passe des positions
/// ([`pre_passe_par_positions`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneDePrePasse {
    /// Position 1-based de la ligne du document (le `details.line` d'un refus).
    pub rang: usize,
    pub debit: Decimal,
    pub credit: Decimal,
    /// Le compte de la ligne (produit ou charge), lu dans la société.
    pub compte: i64,
    pub code: i64,
}

/// Story 85-7a (revue de code P1, L3) — **la** pré-passe des contrôles de code
/// d'un document (facture client, 85-4a AC-7 ; facture fournisseur, 85-7a
/// AC-6) : une `LigneACoder` « base » par ligne codée, **rang = position** de la
/// ligne du document, rôle et type de son compte, groupes par
/// [`core_vat_lines::groupes_des_codes`] ; les rangs de
/// [`core_vat_lines::controler_lignes`] par [`controler_tva_in_tx`]. Les
/// avertissements sont **jetés** (ils ne portent que des bases : la « TVA
/// oubliée » y serait signalée à tort). Un refus nomme la position.
pub async fn pre_passe_par_positions(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    lignes: &[LigneDePrePasse],
) -> Result<(), DbError> {
    if lignes.is_empty() {
        return Ok(());
    }
    let groupes = core_vat_lines::groupes_des_codes(lignes.iter().map(|l| l.code));
    let mut roles: HashMap<i64, (Option<AccountRole>, AccountType)> = HashMap::new();
    let mut a_coder = Vec::with_capacity(lignes.len());
    for l in lignes {
        if let std::collections::hash_map::Entry::Vacant(e) = roles.entry(l.compte) {
            let a = accounts::find_by_id_in_company(&mut **tx, l.compte, company_id)
                .await?
                .ok_or_else(|| DbError::Invariant(format!("compte {} introuvable", l.compte)))?;
            e.insert(role_et_type(
                a.role.map(|r| r.as_str()),
                a.account_type.as_str(),
            )?);
        }
        let (role, account_type) = roles[&l.compte];
        a_coder.push(LigneACoder {
            rang: l.rang,
            debit: l.debit,
            credit: l.credit,
            vat: Some(kesh_core::accounting::vat_lines::LineVat {
                code_id: l.code,
                role: kesh_core::accounting::vat_lines::VatLineRole::Base,
                group: groupes[&l.code],
                base_amount: None,
                activity_id: None,
            }),
            role,
            account_type,
        });
    }
    let _ = controler_tva_in_tx(tx, company_id, date, &a_coder, &HashSet::new()).await?;
    Ok(())
}

/// Story 85-7a (revue de code P1, L3) — **le** jugement du rôle d'un compte de
/// réglage (TVA due d'une facture client, 85-4a Q-4a-3 ; impôt préalable et TVA
/// due d'une facture fournisseur, 85-7a AC-17) : le compte actif de la société,
/// et `true` s'il porte `role_attendu`. `None` pour un compte introuvable,
/// d'une autre société ou archivé — que les refus existants nomment ailleurs.
pub async fn role_du_compte_de_reglage(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    role_attendu: &str,
) -> Result<Option<(crate::entities::Account, bool)>, DbError> {
    Ok(accounts::find_by_id_in_company(&mut **tx, id, company_id)
        .await?
        .filter(|a| a.active)
        .map(|a| {
            let conforme = role_conforme(a.role.map(|r| r.as_str()), role_attendu);
            (a, conforme)
        }))
}

/// Story 87-2a (AC-10) — **le** jugement pur du rôle d'un compte de réglage :
/// `true` si le rôle lu (`AccountRole::as_str`, `None` = aucun) est exactement
/// `role_attendu`. Extrait de [`role_du_compte_de_reglage`] pour que l'accesseur
/// du compte de TVA d'un transfert
/// (`company_invoice_settings::vat_account_for_transfer`), qui lit le rôle dans
/// sa propre requête verrouillante, juge par la même règle (DRY).
pub fn role_conforme(role_lu: Option<&str>, role_attendu: &str) -> bool {
    role_lu == Some(role_attendu)
}

/// Ce que lit [`proposer_code_du_defaut`] : la proposition, le statut TVA de la
/// date, et le code proposé tel qu'il a été lu (`None` sans proposition).
#[derive(Debug, Clone)]
pub struct PropositionLue {
    pub proposition: Proposition,
    pub statut: StatutTva,
    pub code: Option<VatCode>,
}

/// **La** séquence de lecture de la proposition (route `GET
/// /vat-codes/proposal`, AC-3 de 81-4b), pour un défaut de compte **déjà lu**
/// par l'appelant (Story 82-5a, C-82-5-16 : l'acceptation des propositions de
/// rapprochement lit le défaut avec la contrepartie, sans seconde lecture du
/// compte) : le statut de la date, le défaut, ses équivalences et leurs codes
/// cibles (société assujettie seulement), puis la règle pure
/// [`core_vat_lines::proposer_code`]. Lectures ordinaires, dans la transaction
/// de l'appelant.
///
/// Story 85-4a (AC-4) — reçoit aussi le code **saisi** (`saisi`) et le code de
/// l'**article** (`article`, l'identifiant de `products.vat_code_id` que
/// l'appelant a lu dans la société) : le code de l'article est lu (même lecture
/// non verrouillante) avec, société assujettie, ses équivalences, par le même
/// helper que le défaut ([`lire_equivalences`]) ; `genre` filtre les rangs par
/// le contrôle de genre (`Some(Vente)` pour une ligne de facture). Les appelants
/// des écritures passent `None, None, …, None` : comportement inchangé.
pub async fn proposer_code_du_defaut(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    saisi: Option<i64>,
    article: Option<i64>,
    default_vat_code_id: Option<i64>,
    date: NaiveDate,
    genre: Option<GenreDeDocument>,
) -> Result<PropositionLue, DbError> {
    let statut = vat_settings::status_at_on(tx, company_id, date).await?;
    let mut lus: HashMap<i64, VatCode> = HashMap::new();
    let assujettie = matches!(statut, StatutTva::Assujetti { .. });
    if let Some(id) = saisi
        && let Some((c, _)) = lire_code(tx, company_id, id).await?
    {
        lus.insert(id, c);
    }
    let (code_article, equivalences_article) =
        lire_avec_equivalences(tx, company_id, article, assujettie, &mut lus).await?;
    let (defaut, equivalences) =
        lire_avec_equivalences(tx, company_id, default_vat_code_id, assujettie, &mut lus).await?;
    // Story 83-4a (AC-15) : les acquisitions actives, candidates de la famille.
    let mut acquisitions = Vec::new();
    if defaut.is_some() && assujettie {
        for a in vat_codes::active_acquisitions_in_tx(tx, company_id).await? {
            acquisitions.push((a.id, a.code.clone(), code_lu(&a)?));
        }
    }
    // Story 86-3 (AC-3b) : les codes lus qui portent une activité (aucune seconde lecture).
    let codes_a_activite: Vec<i64> = lus
        .iter()
        .filter(|(_, c)| c.activity_id.is_some())
        .map(|(id, _)| *id)
        .collect();
    let proposition = core_vat_lines::proposer_code(EntreeProposition {
        saisi,
        article: code_article.as_ref().map(|(id, c)| (*id, c)),
        equivalences_article: &equivalences_article,
        defaut: defaut.as_ref().map(|(id, c)| (*id, c)),
        equivalences: &equivalences,
        acquisitions: &acquisitions,
        statut: &statut,
        genre_de_document: genre,
        codes_a_activite: &codes_a_activite,
    });
    let code = proposition.code_id.and_then(|id| lus.remove(&id));
    Ok(PropositionLue {
        proposition,
        statut,
        code,
    })
}

/// Un avertissement en JSON (`POST` / `PUT /journal-entries`, `warnings`, et
/// audit, `vatWarnings`) : `{ code, line, group, expected, found }`,
/// `{ code, line, group, category }`, `{ code, line, group }` (Story 85-8a1),
/// ou `{ code, line, group, activityId, year[, rateMethod] }` (Story 86-3, AC-7).
/// Montants par `format_two_decimals`.
pub fn avertissement_json(a: &AvertissementTva) -> serde_json::Value {
    let mut o = serde_json::Map::new();
    o.insert("code".into(), a.code.as_str().into());
    o.insert("line".into(), (a.ligne as u64).into());
    o.insert("group".into(), a.groupe.into());
    match a.code {
        CodeAvertissementTva::AmountDeviation => {
            for (cle, v) in [("expected", a.attendu), ("found", a.trouve)] {
                if let Some(v) = v {
                    o.insert(cle.into(), format_two_decimals(v).into());
                }
            }
        }
        CodeAvertissementTva::RateMissingAtDate => {
            if let Some(c) = &a.categorie {
                o.insert("category".into(), c.clone().into());
            }
        }
        // Story 85-8a1 (AC-4) — `{ code, line, group }`, sans champ de plus.
        CodeAvertissementTva::PurchaseCodeOnRevenue => {}
        // Story 86-9 (R-10) — `{ code, line, group, year, reason, variant }` :
        // l'année du réglage dont la méthode ne compte pas la ligne, et la raison
        // du formulaire (C-9-19 ; la saisie n'en connaît qu'une,
        // `sale_without_activity`).
        CodeAvertissementTva::LineNotServedByMethod => {
            if let Some(y) = a.annee {
                o.insert("year".into(), y.into());
            }
            o.insert(
                "reason".into(),
                serde_json::to_value(
                    kesh_core::accounting::vat_form::RaisonLigneNonServie::SaleWithoutActivity,
                )
                .unwrap_or_default(),
            );
            if let Some(m) = a.methode_de_l_annee {
                o.insert("method".into(), m.as_str().into());
            }
            if let Some(v) = a.variante {
                o.insert(
                    "variant".into(),
                    serde_json::to_value(v).unwrap_or_default(),
                );
            }
        }
        // Story 86-3 (AC-7) — `{ code, line, group, activityId, year }`, et `rateMethod`
        // pour le désaccord de méthode.
        CodeAvertissementTva::NetRateMissing | CodeAvertissementTva::NetRateMethodMismatch => {
            if let Some(a) = a.activite {
                o.insert("activityId".into(), a.into());
            }
            if let Some(y) = a.annee {
                o.insert("year".into(), y.into());
            }
            if a.code == CodeAvertissementTva::NetRateMethodMismatch
                && let Some(m) = a.methode_du_taux
            {
                o.insert("rateMethod".into(), m.as_str().into());
            }
        }
    }
    serde_json::Value::Object(o)
}

/// Les avertissements en tableau JSON.
pub fn avertissements_json(v: &[AvertissementTva]) -> serde_json::Value {
    serde_json::Value::Array(v.iter().map(avertissement_json).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn avertissement(code: CodeAvertissementTva) -> AvertissementTva {
        AvertissementTva {
            code,
            ligne: 2,
            groupe: 1,
            attendu: None,
            trouve: None,
            categorie: None,
            activite: Some(7),
            annee: Some(2026),
            methode_du_taux: Some(VatMethod::FlatRate),
            variante: None,
            methode_de_l_annee: None,
        }
    }

    /// Story 86-3 (AC-7) — la forme exacte des deux avertissements de taux net.
    #[test]
    fn forme_json_des_avertissements_de_taux_net() {
        assert_eq!(
            avertissement_json(&AvertissementTva {
                methode_du_taux: None,
                ..avertissement(CodeAvertissementTva::NetRateMissing)
            }),
            serde_json::json!({
                "code": "VAT_NET_RATE_MISSING", "line": 2, "group": 1,
                "activityId": 7, "year": 2026
            })
        );
        assert_eq!(
            avertissement_json(&avertissement(CodeAvertissementTva::NetRateMethodMismatch)),
            serde_json::json!({
                "code": "VAT_NET_RATE_METHOD_MISMATCH", "line": 2, "group": 1,
                "activityId": 7, "year": 2026, "rateMethod": "flat_rate"
            })
        );
        // Le manque de taux ne porte jamais `rateMethod`.
        assert!(
            avertissement_json(&avertissement(CodeAvertissementTva::NetRateMissing))
                .get("rateMethod")
                .is_none()
        );
    }

    /// Story 86-9 (R-10) — `{ code, line, group, year }`, sans l'activité ni la
    /// méthode du taux, même si le constat les portait.
    #[test]
    fn forme_json_de_la_ligne_non_servie() {
        assert_eq!(
            avertissement_json(&AvertissementTva {
                variante: Some(kesh_core::accounting::vat_form::VarianteVenteNonServie::Reduction),
                methode_de_l_annee: Some(VatMethod::FlatRate),
                ..avertissement(CodeAvertissementTva::LineNotServedByMethod)
            }),
            serde_json::json!({
                "code": "VAT_LINE_NOT_SERVED_BY_METHOD", "line": 2, "group": 1, "year": 2026,
                "method": "flat_rate", "reason": "sale_without_activity", "variant": "reduction"
            })
        );
    }
}
