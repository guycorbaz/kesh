//! Story 85-4a (Epic 85, TVA-5) — les **factures client codées** côté dépôt.
//!
//! - [`compte_de_produit_effectif`] — le compte de produit d'une ligne : le
//!   sien, sinon celui des réglages ; **exactement** le repli de la validation
//!   (C-4a-16), seul helper de résolution ;
//! - [`proposer_pour_une_ligne_de_vente`] — **la** proposition d'une ligne de
//!   facture (compte effectif, code de l'article, genre `Vente`), que
//!   l'enregistrement d'un brouillon et `GET /vat-codes/proposal?context=
//!   sale_document` appellent tous deux (AC-4, DRY) ;
//! - [`preparer_brouillon`] — les lignes d'un brouillon telles qu'elles seront
//!   écrites : type de prix, code saisi contrôlé, proposition posée si
//!   compatible avec le taux envoyé, taux recalculé depuis le code,
//!   avertissements (AC-3 à AC-6, AC-12) ;
//! - [`controler_validation`] — les contrôles de code de la validation sur les
//!   **positions** des lignes de facture et `VAT_CODE_REQUIRED` (AC-7) ;
//! - les avertissements en JSON (`warnings` des réponses, `vatWarnings` à
//!   l'audit, AC-6).
//!
//! Lectures non verrouillantes, dans la transaction de l'appelant.

use std::collections::HashMap;

use chrono::{Datelike, NaiveDate};
use kesh_core::accounting::PriceType;
use kesh_core::accounting::mentions_tva::{
    AvertissementAutoliquidation, CodeDeMention, LigneAutoliquidation, autoliquidation_effective,
    avertissements_autoliquidation, proposer_autoliquidation,
};
use kesh_core::accounting::vat_lines::{
    self as core_vat_lines, AvertissementTva, CodeLu, GenreDeDocument, RaisonHorsMethode,
    RaisonNonServi, RefusDeCodeDeVente, ServiceDocumentsCodes, SourceProposition,
};
use kesh_core::accounting::vat_settings::{MotifNonAssujetti, StatutTva, statut_a_confirmer};
use kesh_core::types::format_two_decimals;
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use serde_json::{Value, json};
use sqlx::mysql::MySqlPool;
use sqlx::{MySql, Transaction};

use super::vat_lines::{self, PropositionLue, TauxDuCode};
use super::{accounts, invoices, products, vat_settings};
use crate::entities::invoice::{InvoiceLine, NewInvoiceLine};
use crate::errors::{DbError, LigneSansCode, RefusDocumentTva, map_db_error};

// ---------------------------------------------------------------------------
// Compte effectif et proposition (AC-4)
// ---------------------------------------------------------------------------

/// Le compte de produit **effectif** d'une ligne : le sien, sinon le compte de
/// produit des réglages de facturation (lu sans verrou ni création). C'est le
/// repli de la validation (`invoices::validate_invoice`, étapes 2 et 2 quater) ;
/// un article n'y entre pas (C-4a-16).
pub async fn compte_de_produit_effectif(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    compte_de_ligne: Option<i64>,
) -> Result<Option<i64>, DbError> {
    match compte_de_ligne {
        Some(c) => Ok(Some(c)),
        None => invoices::read_default_revenue_account_id(tx, company_id).await,
    }
}

/// **La** proposition d'une ligne de facture client (AC-4) : le défaut du
/// compte de produit effectif ([`compte_de_produit_effectif`]), le code de
/// l'article (`code_de_l_article`, `products.vat_code_id` lu par l'appelant),
/// statut et méthode à `date`, filtre de genre `Vente`. Compte effectif inconnu
/// ou absent : seul le rang « article » joue.
pub async fn proposer_pour_une_ligne_de_vente(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    compte_de_ligne: Option<i64>,
    code_de_l_article: Option<i64>,
) -> Result<PropositionLue, DbError> {
    let compte = compte_de_produit_effectif(tx, company_id, compte_de_ligne).await?;
    let defaut = match compte {
        Some(id) => accounts::find_by_id_in_company(&mut **tx, id, company_id)
            .await?
            .and_then(|a| a.default_vat_code_id),
        None => None,
    };
    vat_lines::proposer_code_du_defaut(
        tx,
        company_id,
        None,
        code_de_l_article,
        defaut,
        date,
        Some(GenreDeDocument::Vente),
    )
    .await
}

// ---------------------------------------------------------------------------
// Avertissements (AC-6)
// ---------------------------------------------------------------------------

/// Un taux en nombre décimal JSON (`details` des avertissements : jamais en
/// texte, C-4a-23).
fn taux_json(t: Decimal) -> Value {
    let n = t.normalize();
    if n.scale() == 0
        && let Some(i) = n.to_i64()
    {
        return Value::from(i);
    }
    n.to_f64()
        .and_then(serde_json::Number::from_f64)
        .map_or(Value::Null, Value::Number)
}

/// `VAT_RATE_FROM_CODE` : le taux envoyé remplacé par celui du code (AC-5).
pub fn avertissement_taux_du_code(
    line: usize,
    sent: Decimal,
    applied: Decimal,
    code: i64,
) -> Value {
    json!({
        "code": "VAT_RATE_FROM_CODE",
        "line": line,
        "details": { "sent": taux_json(sent), "applied": taux_json(applied), "vatCodeId": code },
    })
}

/// `VAT_RATE_MISSING_AT_DATE` à l'enregistrement d'un brouillon (AC-5, C-4a-6) :
/// forme de l'Epic 81 sans `group`.
pub fn avertissement_taux_absent(line: usize, categorie: &str) -> Value {
    json!({ "code": "VAT_RATE_MISSING_AT_DATE", "line": line, "category": categorie })
}

/// `VAT_CODE_PROPOSAL_NOT_APPLIED` (AC-4, C-4a-17).
pub fn avertissement_proposition_non_posee(
    line: usize,
    propose: i64,
    source: Option<SourceProposition>,
    sent: Decimal,
    code_rate: Option<Decimal>,
) -> Value {
    json!({
        "code": "VAT_CODE_PROPOSAL_NOT_APPLIED",
        "line": line,
        "details": {
            "proposedVatCodeId": propose,
            "source": source.map(|s| s.as_str()),
            "sent": taux_json(sent),
            "codeRate": code_rate.map_or(Value::Null, taux_json),
        },
    })
}

/// `VAT_CODE_COUNTRY_MISMATCH` (AC-12).
pub fn avertissement_pays(line: usize, cas: core_vat_lines::CasPays) -> Value {
    json!({ "code": "VAT_CODE_COUNTRY_MISMATCH", "line": line, "details": { "case": cas.as_str() } })
}

/// Story 86-4a (C-4-1, AC-3) — la méthode d'écriture d'un document codé, passée
/// aux générateurs codés de l'Epic 85 (facture, miroir de l'avoir) : un
/// paramètre, jamais un générateur de plus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EcritureTva {
    /// Méthode effective : bases hors taxe et lignes de TVA (Epic 85).
    Effective,
    /// TDFN ou taux forfaitaire : bases TVA comprise, aucune ligne de TVA, aucun
    /// compte de TVA désigné.
    Tdfn,
}

/// Story 86-4a (AC-11, C-4a-5) — les seuls avertissements de l'écriture qu'un
/// avoir ou un solde relaie (85-5 ne relaie pas les avertissements base × taux,
/// C-5-8) : ceux du **taux net** (86-3), `line` converti par
/// [`avertissements_de_l_ecriture`] sur les lignes du document donné.
pub fn avertissements_de_taux_net(
    avertissements: &[AvertissementTva],
    code_du_groupe: &HashMap<i16, i64>,
    lignes: &[InvoiceLine],
) -> Vec<Value> {
    let de_taux_net: Vec<AvertissementTva> = avertissements
        .iter()
        .filter(|a| a.code.est_de_taux_net())
        .cloned()
        .collect();
    avertissements_de_l_ecriture(&de_taux_net, code_du_groupe, lignes)
}

/// Le groupe → code des lignes codées d'une écriture (conversion de `line`).
pub fn code_du_groupe(lignes: &[crate::entities::NewJournalEntryLine]) -> HashMap<i16, i64> {
    lignes
        .iter()
        .filter_map(|l| l.vat.as_ref().map(|v| (v.group, v.code_id)))
        .collect()
}

/// `VAT_DOCUMENT_NOT_CODED` (AC-9), sans `line`.
pub fn avertissement_document_non_code(raison: RaisonNonServi) -> Value {
    json!({ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason": raison.code() } })
}

/// Story 87-8 — le statut TVA d'une facture à confirmer : sa raison, l'année de sa
/// date et sa TVA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AvisStatutTva {
    pub reason: MotifNonAssujetti,
    pub year: i32,
    pub vat_amount: Decimal,
}

impl AvisStatutTva {
    /// `None` quand rien n'est à confirmer ([`statut_a_confirmer`]).
    pub fn de(statut: &StatutTva, date: NaiveDate, tva: Decimal) -> Option<Self> {
        statut_a_confirmer(statut, tva).map(|reason| Self {
            reason,
            year: date.year(),
            vat_amount: tva,
        })
    }

    /// `details` de l'avertissement et du refus, montant à deux décimales.
    pub fn details(&self) -> Value {
        json!({ "reason": self.reason.as_str(), "year": self.year,
            "vatAmount": format_two_decimals(self.vat_amount) })
    }

    /// L'avertissement de document `VAT_STATUS_TO_CONFIRM`, sans `line`.
    pub fn avertissement(&self) -> Value {
        json!({ "code": "VAT_STATUS_TO_CONFIRM", "details": self.details() })
    }
}

/// Les avertissements base × taux de l'écriture réelle (AC-6, AC-8), `line`
/// **converti** en position de ligne de facture : la plus petite position
/// (1-based) des lignes chiffrées du code du groupe ; `group` gardé.
pub fn avertissements_de_l_ecriture(
    avertissements: &[AvertissementTva],
    code_du_groupe: &HashMap<i16, i64>,
    lignes: &[InvoiceLine],
) -> Vec<Value> {
    avertissements
        .iter()
        .map(|a| {
            let mut v = vat_lines::avertissement_json(a);
            let position = code_du_groupe.get(&a.groupe).and_then(|code| {
                lignes
                    .iter()
                    .filter(|l| est_chiffree(l) && l.vat_code_id == Some(*code))
                    .map(|l| l.position as usize + 1)
                    .min()
            });
            if let (Some(p), Some(o)) = (position, v.as_object_mut()) {
                o.insert("line".into(), p.into());
            }
            v
        })
        .collect()
}

/// Pose `vatWarnings` à la racine des détails d'audit s'il y a des
/// avertissements (patron de l'écriture comptable, principe 5).
pub fn avec_avertissements(details: &mut Value, avertissements: &[Value]) {
    if avertissements.is_empty() {
        return;
    }
    if let Some(o) = details.as_object_mut() {
        o.insert("vatWarnings".into(), Value::Array(avertissements.to_vec()));
    }
}

/// Une ligne « chiffrée » (AC-3) : `priced` **et** `line_total > 0` — la seule
/// qui écrit une base.
pub fn est_chiffree(l: &InvoiceLine) -> bool {
    l.line_type.is_priced() && l.line_total > Decimal::ZERO
}

// ---------------------------------------------------------------------------
// Le brouillon (AC-3 à AC-5, AC-12)
// ---------------------------------------------------------------------------

/// Une ligne reçue, après le contrôle de forme de la route : `ligne.vat_code_id`
/// est le code **saisi** ; `price_type` le type envoyé (`None` = absent) ;
/// `product_id` l'article transitoire (jamais persisté, C-4a-15).
#[derive(Debug, Clone)]
pub struct LigneDeBrouillon {
    pub ligne: NewInvoiceLine,
    pub price_type: Option<PriceType>,
    pub product_id: Option<i64>,
}

/// Le client tel que l'avertissement pays le lit (contact du moment au
/// brouillon, valeurs figées à la validation).
#[derive(Debug, Clone, Default)]
pub struct ClientDuDocument {
    pub pays: Option<String>,
    pub numero_tva: Option<String>,
}

/// Les lignes telles qu'elles seront écrites, la provenance de leur code
/// (`vatCodeSource`, non persistée), les avertissements de l'enregistrement et
/// la proposition de la case d'autoliquidation (Story 85-6b1).
#[derive(Debug, Clone, Default)]
pub struct BrouillonPrepare {
    pub lignes: Vec<NewInvoiceLine>,
    pub sources: Vec<Option<SourceProposition>>,
    pub avertissements: Vec<Value>,
    /// La case proposée (`reverseChargeProposed`), sur les codes des lignes telles
    /// qu'elles seront écrites et le client du moment.
    pub reverse_charge_proposee: bool,
}

// ---------------------------------------------------------------------------
// La case « autoliquidation par le preneur » (Story 85-6b1)
// ---------------------------------------------------------------------------

/// Une ligne d'un document telle que la case d'autoliquidation la lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneDuDocument {
    /// Position 1-based.
    pub position: usize,
    /// Ligne chiffrée (`line_type.is_priced()`).
    pub chiffree: bool,
    /// Taux de TVA de la ligne.
    pub taux: Decimal,
    /// Code TVA de la ligne.
    pub code: Option<i64>,
}

impl LigneDuDocument {
    /// Les lignes d'un brouillon, dans l'ordre (positions 1 à n).
    pub fn du_brouillon(lignes: &[NewInvoiceLine]) -> Vec<Self> {
        lignes
            .iter()
            .enumerate()
            .map(|(i, l)| Self {
                position: i + 1,
                chiffree: l.line_type.is_priced(),
                taux: l.vat_rate,
                code: l.vat_code_id,
            })
            .collect()
    }

    /// Les lignes d'une facture persistée.
    pub fn de_la_facture(lignes: &[InvoiceLine]) -> Vec<Self> {
        lignes
            .iter()
            .map(|l| Self {
                position: l.position as usize + 1,
                chiffree: l.line_type.is_priced(),
                taux: l.vat_rate,
                code: l.vat_code_id,
            })
            .collect()
    }
}

/// La case d'autoliquidation d'un document : la proposition, la case effective
/// (choix, sinon proposition) et ses avertissements en JSON.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CaseAutoliquidation {
    pub proposee: bool,
    pub effective: bool,
    pub avertissements: Vec<Value>,
}

/// Un avertissement de la case en JSON (`{ code, details }`, sans `line`).
pub fn avertissement_autoliquidation_json(a: &AvertissementAutoliquidation) -> Value {
    let details = match a {
        AvertissementAutoliquidation::ClientNonAssujettiUe(cas) => json!({ "case": cas.as_str() }),
        AvertissementAutoliquidation::CodeNonCoche(lignes)
        | AvertissementAutoliquidation::AvecTvaSuisse(lignes) => json!({ "lines": lignes }),
    };
    json!({ "code": a.code(), "details": details })
}

/// Story 85-6b1 (AC-6, AC-7, AC-8) — **la** case d'autoliquidation d'une facture,
/// calculée par le brouillon (`POST`, `PUT`, `GET`) et par la validation : lit les
/// codes des lignes **de la société** en une requête (un identifiant d'une autre
/// société n'est pas lu), puis applique `proposer_autoliquidation`,
/// `autoliquidation_effective` et `avertissements_autoliquidation` de `kesh-core`
/// sur le client (`client`) et le choix (`choix`). Générique sur l'exécuteur.
pub async fn case_autoliquidation<'e, E>(
    executor: E,
    company_id: i64,
    client: &ClientDuDocument,
    lignes: &[LigneDuDocument],
    choix: Option<bool>,
) -> Result<CaseAutoliquidation, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let ids: Vec<i64> = lignes
        .iter()
        .filter_map(|l| l.code)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    // Revue de code P1 (L-4) : un code incohérent en base (genre inconnu, juridiction
    // mal formée, chiffre hors bornes, que `code_lu` refuse) n'est pas lu — comme pour
    // la mention du PDF (`code_de_mention`) : il ne propose rien, n'avertit de rien, et
    // ne fait pas échouer le `GET` d'un brouillon ; journalisé.
    let lus: HashMap<i64, CodeLu> =
        super::vat_codes::find_by_ids_for_company(executor, company_id, &ids)
            .await?
            .iter()
            .filter_map(|c| match vat_lines::code_lu(c) {
                Ok(lu) => Some((c.id, lu)),
                Err(e) => {
                    tracing::warn!(
                        "vat_codes {} : code incohérent, ignoré par la case : {e}",
                        c.id
                    );
                    None
                }
            })
            .collect();
    let codes: Vec<CodeDeMention> = lignes
        .iter()
        .filter_map(|l| l.code.and_then(|id| lus.get(&id)))
        .map(CodeDeMention::from)
        .collect();
    let pays = client.pays.as_deref();
    let numero = client.numero_tva.as_deref();
    let proposee = proposer_autoliquidation(&codes, pays, numero);
    let effective = autoliquidation_effective(choix, proposee);
    let lignes_lues: Vec<LigneAutoliquidation> = lignes
        .iter()
        .map(|l| LigneAutoliquidation {
            position: l.position,
            chiffree: l.chiffree,
            taux: l.taux,
            attribut: l.code.and_then(|id| lus.get(&id)).map(|c| c.reverse_charge),
        })
        .collect();
    let avertissements = avertissements_autoliquidation(effective, pays, numero, &lignes_lues)
        .iter()
        .map(avertissement_autoliquidation_json)
        .collect();
    Ok(CaseAutoliquidation {
        proposee,
        effective,
        avertissements,
    })
}

/// Story 85-6b1 (AC-6) — la proposition de la case d'un **brouillon** enregistré
/// (`GET`) : le contact du moment, lu scopé par société (`address_country`,
/// `vat_number` ; un contact introuvable ne propose rien), et les codes des lignes,
/// par [`case_autoliquidation`].
pub async fn proposition_d_un_brouillon(
    pool: &MySqlPool,
    company_id: i64,
    contact_id: i64,
    lignes: &[InvoiceLine],
    choix: Option<bool>,
) -> Result<bool, DbError> {
    let client = super::contacts::find_by_id_in_company(pool, contact_id, company_id)
        .await?
        .map(|c| ClientDuDocument {
            pays: c.address_country,
            numero_tva: c.vat_number,
        })
        .unwrap_or_default();
    Ok(case_autoliquidation(
        pool,
        company_id,
        &client,
        &LigneDuDocument::de_la_facture(lignes),
        choix,
    )
    .await?
    .proposee)
}

/// Prépare les lignes d'un brouillon (AC-3 à AC-5, AC-12), dans une
/// transaction de lecture jamais validée. Par ligne, dans l'ordre des positions
/// (le premier refus nomme la première ligne refusée) :
///
/// 1. `productId` inconnu ou d'une autre société → `INVOICE_LINE_PRODUCT_NOT_FOUND`
///    (un article archivé reste accepté) ;
/// 2. type de prix : l'envoyé, sinon celui de l'article, sinon `net` ; `gross` →
///    `PRICE_TYPE_NOT_SERVED` ;
/// 3. ligne chiffrée : code saisi contrôlé (société, genre ; ni l'activité, ni la
///    méthode, ni l'assujettissement : la validation les juge) ; sans code, la
///    proposition, **posée seulement si compatible avec le taux envoyé**, sinon
///    `VAT_CODE_PROPOSAL_NOT_APPLIED` ;
/// 4. ligne codée : taux du code à la date (`VAT_RATE_FROM_CODE` s'il diffère ;
///    `VAT_RATE_MISSING_AT_DATE` sans taux, l'envoyé reste) ; avertissement pays.
///
/// Puis (Story 85-6b1, AC-6) la case d'autoliquidation sur les lignes telles
/// qu'elles seront écrites : `reverse_charge_proposee` et les avertissements de
/// la case effective (`choix`, sinon la proposition), ajoutés à la suite.
pub async fn preparer_brouillon(
    pool: &MySqlPool,
    company_id: i64,
    date: NaiveDate,
    client: &ClientDuDocument,
    lignes: Vec<LigneDeBrouillon>,
    choix: Option<bool>,
) -> Result<BrouillonPrepare, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = async {
        let mut prepare = preparer_dans(&mut tx, company_id, date, client, lignes).await?;
        let case = case_autoliquidation(
            &mut *tx,
            company_id,
            client,
            &LigneDuDocument::du_brouillon(&prepare.lignes),
            choix,
        )
        .await?;
        prepare.reverse_charge_proposee = case.proposee;
        prepare.avertissements.extend(case.avertissements);
        Ok(prepare)
    }
    .await;
    let _ = tx.rollback().await;
    r
}

async fn preparer_dans(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    client: &ClientDuDocument,
    lignes: Vec<LigneDeBrouillon>,
) -> Result<BrouillonPrepare, DbError> {
    let mut sortie = BrouillonPrepare::default();
    // Une lecture par (compte de la ligne, code de l'article) : une facture de
    // 200 lignes sur un compte ne relit pas 200 fois la même proposition.
    let mut propositions: HashMap<(Option<i64>, Option<i64>), PropositionLue> = HashMap::new();
    for (i, recue) in lignes.into_iter().enumerate() {
        let line = i + 1;
        let mut nl = recue.ligne;
        let produit = match recue.product_id {
            Some(pid) => Some(
                products::find_by_id_with(&mut **tx, company_id, pid)
                    .await?
                    .ok_or(DbError::VatDocumentRefused(
                        RefusDocumentTva::ProductNotFound {
                            line,
                            product_id: pid,
                        },
                    ))?,
            ),
            None => None,
        };
        let type_prix = recue
            .price_type
            .or(produit.as_ref().map(|p| p.price_type))
            .unwrap_or_default();
        if type_prix == PriceType::Gross {
            return Err(DbError::VatDocumentRefused(
                RefusDocumentTva::PriceTypeNotServed { line: Some(line) },
            ));
        }
        nl.price_type = type_prix;
        if !nl.line_type.is_priced() {
            sortie.lignes.push(nl);
            sortie.sources.push(None);
            continue;
        }
        let mut source = None;
        let code: Option<(i64, CodeLu)> = match nl.vat_code_id {
            Some(id) => {
                let lu = vat_lines::controler_code_de_vente(tx, company_id, id, Some(line), false)
                    .await?;
                source = Some(SourceProposition::Saisi);
                Some((id, lu))
            }
            None => {
                let cle = (
                    nl.revenue_account_id,
                    produit.as_ref().and_then(|p| p.vat_code_id),
                );
                let lue = match propositions.get(&cle) {
                    Some(l) => l.clone(),
                    None => {
                        let l =
                            proposer_pour_une_ligne_de_vente(tx, company_id, date, cle.0, cle.1)
                                .await?;
                        propositions.insert(cle, l.clone());
                        l
                    }
                };
                match (lue.proposition.code_id, lue.code.as_ref()) {
                    (Some(pid), Some(c)) => {
                        let lu = vat_lines::code_lu(c)?;
                        let t = vat_lines::taux_du_code(&mut **tx, company_id, &lu, date).await?;
                        let compatible = match t {
                            TauxDuCode::Taux(r) => r == nl.vat_rate,
                            TauxDuCode::SansCategorie => nl.vat_rate.is_zero(),
                            TauxDuCode::SansTaux => true,
                        };
                        if compatible {
                            source = lue.proposition.source;
                            Some((pid, lu))
                        } else {
                            sortie
                                .avertissements
                                .push(avertissement_proposition_non_posee(
                                    line,
                                    pid,
                                    lue.proposition.source,
                                    nl.vat_rate,
                                    t.taux(),
                                ));
                            None
                        }
                    }
                    _ => None,
                }
            }
        };
        if let Some((id, lu)) = code {
            nl.vat_code_id = Some(id);
            match vat_lines::taux_du_code(&mut **tx, company_id, &lu, date).await? {
                TauxDuCode::SansTaux => {
                    if let Some(cat) = lu.rate_category.as_deref() {
                        sortie
                            .avertissements
                            .push(avertissement_taux_absent(line, cat));
                    }
                }
                t => {
                    let applique = t.taux().unwrap_or(nl.vat_rate);
                    if applique != nl.vat_rate {
                        sortie.avertissements.push(avertissement_taux_du_code(
                            line,
                            nl.vat_rate,
                            applique,
                            id,
                        ));
                        nl.vat_rate = applique;
                    }
                }
            }
            if let Some(cas) = core_vat_lines::avertissement_pays(
                &lu,
                client.pays.as_deref(),
                client.numero_tva.is_some(),
            ) {
                sortie.avertissements.push(avertissement_pays(line, cas));
            }
        }
        sortie.lignes.push(nl);
        sortie.sources.push(source);
    }
    Ok(sortie)
}

// ---------------------------------------------------------------------------
// La validation (AC-7)
// ---------------------------------------------------------------------------

/// Les groupes d'une facture codée : un par code, numérotés de 1 à n dans
/// l'ordre croissant des identifiants (AC-8) — ceux du pré-contrôle et de
/// l'écriture réelle.
pub fn groupes_par_code(lignes: &[InvoiceLine]) -> HashMap<i64, i16> {
    // Story 85-7a (L3) : la numérotation commune de `kesh-core`.
    core_vat_lines::groupes_des_codes(
        lignes
            .iter()
            .filter(|l| est_chiffree(l))
            .filter_map(|l| l.vat_code_id),
    )
    .into_iter()
    .collect()
}

/// Les contrôles de code de la validation (AC-7), **après** la matérialisation
/// du compte effectif (`lignes` portent leur compte) et avant l'exercice :
///
/// 1. statut TVA de la date et verdict du prédicat partagé ;
/// 2. contrôle de genre de toutes les lignes codées, dans l'ordre des positions
///    (`VAT_SALE_CODE_EXPECTED`) ;
/// 3. rangs 1 à 7 de `controler_lignes` sur une `LigneACoder` « base » par ligne
///    chiffrée codée (rang = position 1-based) — **avertissements jetés** (ils ne
///    portent que des bases : la « TVA oubliée » y serait signalée à tort) ;
///    puis (Story 86-4c, AC-2, « 3 bis », jugé par
///    [`core_vat_lines::premier_refus_de_fond`]) en TDFN ou au taux forfaitaire,
///    une ligne chiffrée à code de vente imposable sans activité, en convenu
///    ([`RefusDocumentTva::CodeWithoutActivity`]), ou à code de vente à option,
///    en convenu comme en reçu ([`RefusDocumentTva::OptionNotAllowed`], AC-16),
///    premier refus des deux ;
/// 4. `VAT_CODE_REQUIRED` si le verdict l'exige et qu'une ligne chiffrée n'a pas
///    de code, avec la proposition du moment (jamais appliquée, C-4a-7).
///
/// Rend le verdict, que le générateur et l'avertissement d'AC-9 lisent, **et le
/// statut lu** à la date (Story 87-1a, C-1a-17 : lu une fois par geste, passé à
/// `vat_received::appliquer_mode_recu`, qui distingue le reçu du convenu par
/// `est_recu(statut)`).
pub async fn controler_validation(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    lignes: &[InvoiceLine],
) -> Result<(ServiceDocumentsCodes, StatutTva), DbError> {
    let statut = vat_settings::status_at_on(tx, company_id, date).await?;
    let service = core_vat_lines::service_documents_codes(&statut);
    // (2) Genre, dans l'ordre des positions. Story 86-4c (AC-4) : chaque code
    // lu est retenu (le code lu, son activité, son code court) pour le contrôle
    // (3 bis), sans seconde lecture.
    let mut lus: HashMap<i64, (CodeLu, bool, String)> = HashMap::new();
    for l in lignes {
        let Some(code) = l.vat_code_id else { continue };
        let Some(lu) = vat_lines::code_lu_avec_activite_de_la_societe(tx, company_id, code).await?
        else {
            continue;
        };
        if !core_vat_lines::code_de_vente_admis(&lu.0) {
            return Err(DbError::VatDocumentRefused(
                RefusDocumentTva::SaleCodeExpected {
                    line: Some(l.position as usize + 1),
                    vat_code_id: code,
                },
            ));
        }
        lus.insert(code, lu);
    }
    // (3) Rangs 1 à 7 sur les positions — la pré-passe commune (Story 85-7a,
    // L3) ; M9 : ses avertissements sont jetés.
    let mut a_coder = Vec::new();
    for l in lignes.iter().filter(|l| est_chiffree(l)) {
        let Some(code) = l.vat_code_id else { continue };
        let compte = l.revenue_account_id.ok_or_else(|| {
            DbError::Invariant(format!("ligne {} sans compte après matérialisation", l.id))
        })?;
        a_coder.push(vat_lines::LigneDePrePasse {
            rang: l.position as usize + 1,
            debit: Decimal::ZERO,
            credit: l.line_total,
            compte,
            code,
        });
    }
    vat_lines::pre_passe_par_positions(tx, company_id, date, &a_coder).await?;
    // (3 bis) Story 86-4c (AC-2, C-4c-3) — après les rangs 1 à 7, avant
    // `VAT_CODE_REQUIRED` : en TDFN ou au taux forfaitaire (convenu), une ligne
    // chiffrée à code de vente imposable sans activité, ou à option (AC-16), est
    // refusée, première ligne dans l'ordre des positions. Tout code d'une ligne chiffrée codée a
    // passé le rang 1 : il figure dans `lus`.
    for l in lignes.iter().filter(|l| est_chiffree(l)) {
        let Some(code) = l.vat_code_id else { continue };
        let Some((lu, activite, court)) = lus.get(&code) else {
            continue;
        };
        let line = l.position as usize + 1;
        let refus = match core_vat_lines::premier_refus_de_fond(lu, *activite, &statut) {
            None => continue,
            Some(RefusDeCodeDeVente::HorsMethode(RaisonHorsMethode::ActiviteManquante)) => {
                RefusDocumentTva::CodeWithoutActivity {
                    line,
                    vat_code_id: code,
                    vat_code: court.clone(),
                }
            }
            Some(RefusDeCodeDeVente::HorsMethode(RaisonHorsMethode::OptionNonAdmise)) => {
                RefusDocumentTva::OptionNotAllowed {
                    line,
                    vat_code_id: code,
                    vat_code: court.clone(),
                }
            }
            // Rangs 2 à 4 : la pré-passe (3) les a déjà jugés, par la même
            // écriture de l'ordre, au même statut.
            Some(
                autre @ (RefusDeCodeDeVente::Inactif
                | RefusDeCodeDeVente::NonAssujetti(_)
                | RefusDeCodeDeVente::HorsMethode(RaisonHorsMethode::MethodesDuCode)),
            ) => {
                return Err(DbError::Invariant(format!(
                    "ligne {line} : refus {autre:?} du code {code} manqué par la pré-passe"
                )));
            }
        };
        return Err(DbError::VatDocumentRefused(refus));
    }
    // (4) `VAT_CODE_REQUIRED` — Story 86-4a (AC-8, C-4-4) : exigé aussi en TDFN
    // (une ligne de vente sans code ne compterait à aucune activité).
    let exige = match service {
        ServiceDocumentsCodes::Servi | ServiceDocumentsCodes::ServiParTdfn => true,
        ServiceDocumentsCodes::NonAssujetti | ServiceDocumentsCodes::NonServi(_) => false,
    };
    if exige {
        let mut sans_code = Vec::new();
        for l in lignes
            .iter()
            .filter(|l| est_chiffree(l) && l.vat_code_id.is_none())
        {
            let lue =
                proposer_pour_une_ligne_de_vente(tx, company_id, date, l.revenue_account_id, None)
                    .await?;
            sans_code.push(LigneSansCode {
                position: l.position as usize + 1,
                proposed_vat_code_id: lue.proposition.code_id,
                proposed_source: lue.proposition.source.map(|s| s.as_str()),
            });
        }
        if !sans_code.is_empty() {
            return Err(DbError::VatDocumentRefused(
                RefusDocumentTva::CodeRequired { lines: sans_code },
            ));
        }
    }
    Ok((service, statut))
}

/// Story 85-4a (Q-4a-3, tranchée par le coordinateur) — le compte de TVA due
/// désigné d'une facture codée qui écrit de la TVA porte le rôle `VatPayable` ;
/// sinon `DesignatedAccountsWrongType` qui nomme le compte, son réglage et son
/// rôle (`details.rejected[].expectedRole`, `actualRole`). Un compte absent,
/// d'une autre société ou archivé n'est pas jugé ici : les refus existants
/// (`ConfigurationRequired`, `InactiveOrInvalidAccounts`) le nomment plus loin.
///
/// Ce n'est pas un second exemplaire de
/// [`super::company_invoice_settings::usable_role_account`] (Epic 104) : celle-ci
/// **cherche** le compte qui porte un rôle singleton (imputable, du type attendu)
/// et rend son identifiant ou rien ; ce contrôle-ci **juge** le compte désigné par
/// un réglage, laisse passer un compte absent ou archivé, et refuse en nommant le
/// compte, le réglage et les rôles. Le jugement du rôle lui-même n'existe qu'une
/// fois : [`vat_lines::role_du_compte_de_reglage`] (reprise de `main` v0.27.0).
pub async fn controler_le_role_de_la_tva_due(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    compte: Option<i64>,
) -> Result<(), DbError> {
    use crate::errors::{
        DesignatedSetting, RoleRefuse, WrongTypeDesignatedAccount, WrongTypeDesignatedAccounts,
    };
    let Some(id) = compte else { return Ok(()) };
    // Story 85-7a (L3) : le jugement commun du rôle d'un compte de réglage.
    let Some((a, conforme)) =
        vat_lines::role_du_compte_de_reglage(tx, company_id, id, "VatPayable").await?
    else {
        return Ok(());
    };
    if conforme {
        return Ok(());
    }
    let role = a.role.map(|r| r.as_str().to_string());
    Err(DbError::DesignatedAccountsWrongType(
        WrongTypeDesignatedAccounts::new([WrongTypeDesignatedAccount {
            account_id: a.id,
            account_number: a.number.clone(),
            setting: DesignatedSetting::VatPayable,
            expected_type: crate::entities::AccountType::Liability,
            actual_type: a.account_type,
            role: Some(RoleRefuse {
                expected: "VatPayable",
                actual: role,
            }),
        }]),
    ))
}

/// Les avertissements pays d'une facture validée, sur le pays et le numéro
/// **figés** (AC-12).
pub async fn avertissements_pays_figes(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    client: &ClientDuDocument,
    lignes: &[InvoiceLine],
) -> Result<Vec<Value>, DbError> {
    let mut sortie = Vec::new();
    for l in lignes.iter().filter(|l| l.line_type.is_priced()) {
        let Some(code) = l.vat_code_id else { continue };
        if let Some(lu) = vat_lines::code_lu_de_la_societe(tx, company_id, code).await?
            && let Some(cas) = core_vat_lines::avertissement_pays(
                &lu,
                client.pays.as_deref(),
                client.numero_tva.is_some(),
            )
        {
            sortie.push(avertissement_pays(l.position as usize + 1, cas));
        }
    }
    Ok(sortie)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taux_en_nombre_json() {
        assert_eq!(taux_json(Decimal::new(810, 2)).to_string(), "8.1");
        assert_eq!(taux_json(Decimal::ZERO).to_string(), "0");
        assert_eq!(taux_json(Decimal::new(2600, 3)).to_string(), "2.6");
    }
}
