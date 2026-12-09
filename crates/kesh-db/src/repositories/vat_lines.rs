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
use kesh_core::accounting::vat_form::CodeDuFormulaire;
use kesh_core::accounting::vat_lines::{
    self as core_vat_lines, AvertissementTva, CodeAvertissementTva, CodeLu, EntreeProposition,
    LigneACoder, Proposition, TauxALaDate,
};
use kesh_core::accounting::vat_settings::StatutTva;
use kesh_core::chart_of_accounts::{AccountRole, AccountType};
use kesh_core::types::format_two_decimals;
use sqlx::{MySql, Transaction};

use super::{accounts, vat_codes, vat_rates, vat_settings};
use crate::entities::{NewJournalEntryLine, VatCode};
use crate::errors::DbError;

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
    for id in ids {
        if let Some(c) = vat_codes::find_by_id_for_company(tx, company_id, id).await? {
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

    core_vat_lines::controler_lignes(lignes, &statut, &codes, codes_avant, &taux)
        .map_err(DbError::VatLineRefused)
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
    let lue = proposer_code_du_defaut(tx, company_id, compte.default_vat_code_id, date).await?;
    Ok(Some((lue.proposition, lue.statut)))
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
pub async fn proposer_code_du_defaut(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    default_vat_code_id: Option<i64>,
    date: NaiveDate,
) -> Result<PropositionLue, DbError> {
    let statut = vat_settings::status_at_on(tx, company_id, date).await?;
    let mut lus: HashMap<i64, VatCode> = HashMap::new();
    let defaut = match default_vat_code_id {
        Some(id) => match vat_codes::find_by_id_for_company(tx, company_id, id).await? {
            Some(c) => {
                let lu = code_lu(&c)?;
                lus.insert(id, c);
                Some((id, lu))
            }
            None => None,
        },
        None => None,
    };
    let mut equivalences = Vec::new();
    // Story 83-4a (AC-15) : les acquisitions actives, candidates de la famille.
    let mut acquisitions = Vec::new();
    if let (Some((id, _)), StatutTva::Assujetti { .. }) = (&defaut, &statut) {
        for e in vat_codes::equivalences_of_in_tx(tx, *id).await? {
            let Some(methode) = e.method() else {
                continue;
            };
            if let Some(cible) =
                vat_codes::find_by_id_for_company(tx, company_id, e.equivalent_code_id).await?
            {
                equivalences.push((methode, e.equivalent_code_id, code_lu(&cible)?));
                lus.insert(e.equivalent_code_id, cible);
            }
        }
        for a in vat_codes::active_acquisitions_in_tx(tx, company_id).await? {
            acquisitions.push((a.id, a.code.clone(), code_lu(&a)?));
        }
    }
    let proposition = core_vat_lines::proposer_code(EntreeProposition {
        saisi: None,
        article: None,
        defaut: defaut.as_ref().map(|(id, c)| (*id, c)),
        equivalences: &equivalences,
        acquisitions: &acquisitions,
        statut: &statut,
    });
    let code = proposition.code_id.and_then(|id| lus.remove(&id));
    Ok(PropositionLue {
        proposition,
        statut,
        code,
    })
}

/// Un avertissement en JSON (`POST` / `PUT /journal-entries`, `warnings`, et
/// audit, `vatWarnings`) : `{ code, line, group, expected, found }` ou
/// `{ code, line, group, category }`. Montants par `format_two_decimals`.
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
    }
    serde_json::Value::Object(o)
}

/// Les avertissements en tableau JSON.
pub fn avertissements_json(v: &[AvertissementTva]) -> serde_json::Value {
    serde_json::Value::Array(v.iter().map(avertissement_json).collect())
}
