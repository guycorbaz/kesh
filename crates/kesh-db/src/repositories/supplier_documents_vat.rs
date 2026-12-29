//! Story 85-7a (Epic 85, TVA-5) — les **factures fournisseur codées** côté
//! dépôt, sœur de [`super::sale_documents_vat`] (85-4a), dont elle réemploie les
//! briques : `taux_du_code`, la proposition, les avertissements en JSON, le
//! prédicat `service_documents_codes`.
//!
//! - [`proposer_pour_une_ligne_d_achat`] — **la** proposition d'une ligne de
//!   facture fournisseur (défaut du compte de charge, genre `Achat`), que
//!   l'enregistrement d'un brouillon et `GET /vat-codes/proposal?context=
//!   purchase_document` appellent tous deux (AC-3, DRY) ;
//! - [`preparer_lignes`] — les lignes d'un brouillon telles qu'elles seront
//!   écrites : code saisi lu dans la société, proposition posée si compatible
//!   avec le taux envoyé, taux réglé (AC-4), TVA facturée jugée (AC-5),
//!   avertissements ;
//! - [`controler_validation`] — les contrôles de la validation sur les
//!   **positions** des lignes de la pièce (AC-4, AC-6) ;
//! - [`lire_lignes_a_assembler`] — les lignes telles que l'assembleur de
//!   `kesh-core` les lit (code, part déductible, taux d'acquisition).
//!
//! Lectures non verrouillantes, dans la transaction de l'appelant.

use std::collections::HashMap;

use chrono::NaiveDate;
use kesh_core::accounting::purchase::{
    CodeDeLigneAchat, FormeLigneAchat, LigneAAssembler, LigneAchat, tva_attendue_de_ligne,
};
use kesh_core::accounting::vat_lines::{
    self as core_vat_lines, CodeLu, FormeAdmiseAchat, GenreDeDocument, ServiceDocumentsCodes,
    SourceProposition, forme_admise_achat, tolerance_tva,
};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::{MySql, Transaction};

use super::sale_documents_vat::{
    avertissement_proposition_non_posee, avertissement_taux_absent, avertissement_taux_du_code,
};
use super::vat_lines::{self, PropositionLue, TauxDuCode};
use super::{accounts, vat_rates, vat_settings};
use crate::entities::{NewSupplierInvoiceLine, SupplierInvoiceLine};
use crate::errors::{DbError, LigneSansCode, RefusDocumentTva, VatRateBasis};

// ---------------------------------------------------------------------------
// La proposition (AC-3)
// ---------------------------------------------------------------------------

/// **La** proposition d'une ligne de facture fournisseur (AC-3) : le défaut du
/// compte de charge (rangs « compte » et « équivalence », pas de rang
/// « article »), statut et méthode à `date`, filtre de genre `Achat` (la forme
/// ordinaire seulement). Compte inconnu : aucune proposition.
pub async fn proposer_pour_une_ligne_d_achat(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    compte_de_charge: i64,
) -> Result<PropositionLue, DbError> {
    let defaut = accounts::find_by_id_in_company(&mut **tx, compte_de_charge, company_id)
        .await?
        .and_then(|a| a.default_vat_code_id);
    vat_lines::proposer_code_du_defaut(
        tx,
        company_id,
        None,
        None,
        defaut,
        date,
        Some(GenreDeDocument::Achat),
    )
    .await
}

// ---------------------------------------------------------------------------
// Formes et avertissements
// ---------------------------------------------------------------------------

/// La forme d'une ligne (AC-2) : TVA seule si et seulement si elle porte une
/// base déclarée (C-7a-3) ; acquisition si son code est de forme
/// [`FormeAdmiseAchat::Acquisition`] ; ordinaire sinon.
pub fn forme_de_ligne(base_declaree: Option<Decimal>, code: Option<&CodeLu>) -> FormeLigneAchat {
    if base_declaree.is_some() {
        return FormeLigneAchat::TvaSeule;
    }
    match code.and_then(forme_admise_achat) {
        Some(FormeAdmiseAchat::Acquisition) => FormeLigneAchat::Acquisition,
        Some(FormeAdmiseAchat::Ordinaire) | None => FormeLigneAchat::Ordinaire,
    }
}

/// `VAT_AMOUNT_DEVIATION` **de ligne** (AC-5) : la TVA saisie s'écarte de plus
/// d'un centime de l'attendue. `details` : montants en chaînes à deux décimales,
/// comme l'avertissement de groupe de l'Epic 81.
pub fn avertissement_ecart_de_ligne(line: usize, attendu: Decimal, trouve: Decimal) -> Value {
    use kesh_core::types::format_two_decimals;
    json!({
        "code": "VAT_AMOUNT_DEVIATION",
        "line": line,
        "details": {
            "expected": format_two_decimals(attendu),
            "found": format_two_decimals(trouve),
        },
    })
}

/// `VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX` (Story 85-7a, registre C-0-17) : une
/// ligne codée « sans impôt préalable » chez un fournisseur établi hors du
/// territoire suisse — l'impôt sur les acquisitions est peut-être dû (art. 45
/// LTVA). Un avertissement, jamais un refus.
pub fn avertissement_fournisseur_etranger(line: usize) -> Value {
    json!({ "code": "VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX", "line": line })
}

/// Story 85-7a (revue de code P3, HIGH-1, registre C-0-17) — une ligne codée
/// « sans impôt préalable » ne porte **jamais** de TVA : ligne de TVA seule
/// (`tva_seule`, refus sur `vatCodeId`) ou TVA saisie > 0 (refus sur
/// `vatAmount`) → `400 SUPPLIER_LINE_VAT_NOT_ALLOWED`. Lu au brouillon
/// ([`preparer_lignes`]) et à la validation ([`controler_validation`]) : l'écriture
/// codée n'écrit ainsi jamais d'impôt préalable sous un tel code.
pub fn refuser_une_tva_sans_impot_prealable(
    lu: &CodeLu,
    line: usize,
    tva_seule: bool,
    tva_saisie: Option<Decimal>,
) -> Result<(), DbError> {
    if !core_vat_lines::est_sans_impot_prealable(lu) {
        return Ok(());
    }
    let field = if tva_seule {
        "vatCodeId"
    } else if tva_saisie.is_some_and(|v| v > Decimal::ZERO) {
        "vatAmount"
    } else {
        return Ok(());
    };
    Err(DbError::VatDocumentRefused(
        RefusDocumentTva::SupplierLineNoInputTaxCarriesVat { line, field },
    ))
}

/// Un code proposé est-il admis sur une ligne qui porte `tva_saisie` ? Un code
/// sans impôt préalable ne l'est pas quand une TVA supérieure à zéro est
/// saisie (il serait aussitôt refusé, [`refuser_une_tva_sans_impot_prealable`]).
/// **Un seul prédicat**, lu par la proposition du brouillon
/// ([`preparer_lignes`]) et par celle de `VAT_CODE_REQUIRED`
/// ([`controler_validation`]) — revue de code P4, MEDIUM-1.
pub fn proposable_avec_la_tva(lu: &CodeLu, tva_saisie: Option<Decimal>) -> bool {
    !(core_vat_lines::est_sans_impot_prealable(lu) && tva_saisie.is_some_and(|v| v > Decimal::ZERO))
}

/// Les `VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX` d'une facture à la validation, sur
/// les codes lus par [`controler_validation`] (dans l'ordre des lignes) et le
/// pays de l'adresse du fournisseur.
pub fn avertissements_fournisseur_etranger(
    lignes: &[SupplierInvoiceLine],
    codes: &[Option<CodeLu>],
    pays_du_fournisseur: Option<&str>,
) -> Vec<Value> {
    lignes
        .iter()
        .zip(codes)
        .filter_map(|(l, c)| {
            c.as_ref()
                .filter(|lu| core_vat_lines::avertir_fournisseur_etranger(lu, pays_du_fournisseur))
                .map(|_| avertissement_fournisseur_etranger(l.position as usize + 1))
        })
        .collect()
}

/// `VAT_DOCUMENT_NOT_CODED` d'une facture fournisseur (AC-10) : la forme de
/// 85-4a, plus `details.uncountedLines` s'il y a des lignes d'acquisition ou
/// de TVA seule, que l'écriture actuelle ne compte pas.
pub fn avertissement_document_non_code(
    raison: core_vat_lines::RaisonNonServi,
    lignes_non_comptees: &[(usize, FormeLigneAchat)],
) -> Value {
    let mut v = super::sale_documents_vat::avertissement_document_non_code(raison);
    if !lignes_non_comptees.is_empty()
        && let Some(details) = v.get_mut("details").and_then(Value::as_object_mut)
    {
        details.insert(
            "uncountedLines".into(),
            Value::Array(
                lignes_non_comptees
                    .iter()
                    .map(|(position, forme)| {
                        json!({
                            "position": position,
                            "form": match forme {
                                FormeLigneAchat::Acquisition => "acquisition",
                                FormeLigneAchat::TvaSeule => "vat_only",
                                FormeLigneAchat::Ordinaire => "ordinary",
                            },
                        })
                    })
                    .collect(),
            ),
        );
    }
    v
}

// ---------------------------------------------------------------------------
// Le brouillon (AC-1, AC-3 à AC-5)
// ---------------------------------------------------------------------------

/// Ce que rend la préparation d'un brouillon : par ligne, la provenance du code
/// (`vatCodeSource`, non persistée), le code d'acquisition de la famille
/// (`acquisitionCodeId`, rendu seulement) et la forme ; les avertissements.
#[derive(Debug, Clone, Default)]
pub struct SaisieTvaAchat {
    pub sources: Vec<Option<SourceProposition>>,
    pub acquisitions: Vec<Option<i64>>,
    pub formes: Vec<FormeLigneAchat>,
    pub avertissements: Vec<Value>,
    /// Les parts des lignes écrites (AC-16), posées par la création (sa réponse
    /// n'est pas une vue) ; vides ailleurs.
    pub parts: Vec<kesh_core::accounting::purchase::PartsLigneAchat>,
    /// Le numéro TVA du fournisseur (AC-13), posé par la création.
    pub supplier_vat_number: Option<String>,
}

/// Prépare les lignes d'un brouillon de facture fournisseur, dans la
/// transaction de l'appelant (création, `PUT`, complétion), **après** la passe
/// de forme. Par ligne, dans l'ordre des positions (le premier refus nomme la
/// première ligne refusée) :
///
/// 1. code saisi lu dans la société, avant toute lecture de sa catégorie
///    (`VAT_CODE_NOT_FOUND`, sans fuite, AC-1) ;
/// 2. ligne de TVA seule : jamais proposée, taux 0 (AC-3, AC-4) ;
/// 3. sans code : la proposition, **posée seulement si compatible avec le taux
///    envoyé** (C-7a-15), sinon `VAT_CODE_PROPOSAL_NOT_APPLIED` ;
/// 4. code d'acquisition : TVA saisie > 0 refusée (`SUPPLIER_LINE_VAT_NOT_ALLOWED`),
///    taux 0 (`VAT_RATE_FROM_CODE` s'il diffère) ;
///    autre code : le taux du code à la date (`VAT_RATE_FROM_CODE` s'il diffère ;
///    `VAT_RATE_MISSING_AT_DATE` sans taux, l'envoyé reste) ; code sans impôt
///    préalable : TVA saisie > 0 ou TVA seule refusées
///    ([`refuser_une_tva_sans_impot_prealable`]), jamais proposé sur une ligne
///    qui porte une TVA (revue de code P3, HIGH-1) ;
/// 5. TVA saisie d'une ligne ordinaire : écart à l'attendue averti (AC-5) ;
/// 6. code d'achat sans impôt préalable chez un fournisseur dont le pays est
///    connu et hors du territoire suisse : `VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX`,
///    un avertissement, jamais un refus (registre C-0-17).
///
/// Enfin les taux sans code (ou d'un code sans taux) sont contrôlés contre la
/// liste datée (`VAT_RATE_NOT_VALID_AT_DATE`, #396 a).
pub async fn preparer_lignes(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    prices_include_vat: bool,
    lignes: &mut [NewSupplierInvoiceLine],
    totaux: &[Decimal],
    pays_du_fournisseur: Option<&str>,
) -> Result<SaisieTvaAchat, DbError> {
    let mut sortie = SaisieTvaAchat::default();
    let mut a_controler: Vec<Decimal> = Vec::new();
    // Une lecture par compte de charge : une pièce de 200 lignes sur un compte
    // ne relit pas 200 fois la même proposition.
    let mut propositions: HashMap<i64, PropositionLue> = HashMap::new();
    for (i, nl) in lignes.iter_mut().enumerate() {
        let line = i + 1;
        let montant = totaux.get(i).copied().unwrap_or_default();
        let mut source = None;
        let mut acquisition = None;
        let mut code: Option<(i64, CodeLu)> = match nl.vat_code_id {
            Some(id) => {
                let lu = vat_lines::code_lu_de_la_societe(tx, company_id, id)
                    .await?
                    .ok_or(DbError::VatDocumentRefused(
                        RefusDocumentTva::CodeNotFound {
                            line: Some(line),
                            vat_code_id: id,
                        },
                    ))?;
                source = Some(SourceProposition::Saisi);
                Some((id, lu))
            }
            None => None,
        };
        if nl.declared_base_amount.is_some() {
            // Ligne de TVA seule : jamais proposée, son taux est 0 (passe de forme).
            // Revue de code P3 (HIGH-1) : jamais sous un code sans impôt préalable.
            if let Some((_, lu)) = &code {
                refuser_une_tva_sans_impot_prealable(lu, line, true, None)?;
            }
            sortie.sources.push(source);
            sortie.acquisitions.push(None);
            sortie.formes.push(FormeLigneAchat::TvaSeule);
            continue;
        }
        // Sans code saisi et sans défaut au compte de charge, rien à proposer :
        // aucune lecture du statut (la proposition n'a ni rang « compte » ni
        // rang « équivalence » à juger).
        let a_un_defaut = match code {
            Some(_) => false,
            None => accounts::find_by_id_in_company(&mut **tx, nl.expense_account_id, company_id)
                .await?
                .and_then(|a| a.default_vat_code_id)
                .is_some(),
        };
        if a_un_defaut {
            let compte = nl.expense_account_id;
            let lue = match propositions.get(&compte) {
                Some(l) => l.clone(),
                None => {
                    let l = proposer_pour_une_ligne_d_achat(tx, company_id, date, compte).await?;
                    propositions.insert(compte, l.clone());
                    l
                }
            };
            acquisition = lue.proposition.acquisition;
            if let (Some(pid), Some(c)) = (lue.proposition.code_id, lue.code.as_ref()) {
                let lu = vat_lines::code_lu(c)?;
                let t = vat_lines::taux_du_code(&mut **tx, company_id, &lu, date).await?;
                // Revue de code P3 (HIGH-1) : un code sans impôt préalable n'est
                // pas posé sur une ligne qui porte une TVA saisie.
                let compatible = match t {
                    TauxDuCode::Taux(r) => r == nl.vat_rate,
                    TauxDuCode::SansCategorie => {
                        nl.vat_rate.is_zero() && proposable_avec_la_tva(&lu, nl.vat_amount)
                    }
                    TauxDuCode::SansTaux => true,
                };
                if compatible {
                    source = lue.proposition.source;
                    code = Some((pid, lu));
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
                }
            }
        }
        let forme = forme_de_ligne(None, code.as_ref().map(|(_, c)| c));
        match &code {
            Some((id, lu)) => {
                nl.vat_code_id = Some(*id);
                refuser_une_tva_sans_impot_prealable(lu, line, false, nl.vat_amount)?;
                if forme == FormeLigneAchat::Acquisition {
                    if nl.vat_amount.is_some_and(|v| v > Decimal::ZERO) {
                        return Err(DbError::VatDocumentRefused(
                            RefusDocumentTva::SupplierLineVatNotAllowed { line },
                        ));
                    }
                    if !nl.vat_rate.is_zero() {
                        sortie.avertissements.push(avertissement_taux_du_code(
                            line,
                            nl.vat_rate,
                            Decimal::ZERO,
                            *id,
                        ));
                        nl.vat_rate = Decimal::ZERO;
                    }
                } else {
                    match vat_lines::taux_du_code(&mut **tx, company_id, lu, date).await? {
                        TauxDuCode::SansTaux => {
                            if let Some(cat) = lu.rate_category.as_deref() {
                                sortie
                                    .avertissements
                                    .push(avertissement_taux_absent(line, cat));
                            }
                            a_controler.push(nl.vat_rate);
                        }
                        t => {
                            let applique = t.taux().unwrap_or(nl.vat_rate);
                            if applique != nl.vat_rate {
                                sortie.avertissements.push(avertissement_taux_du_code(
                                    line,
                                    nl.vat_rate,
                                    applique,
                                    *id,
                                ));
                                nl.vat_rate = applique;
                            }
                        }
                    }
                }
            }
            None => a_controler.push(nl.vat_rate),
        }
        if forme == FormeLigneAchat::Ordinaire
            && let Some(saisie) = nl.vat_amount
        {
            let attendu = tva_attendue_de_ligne(prices_include_vat, montant, nl.vat_rate);
            if (saisie - attendu).abs() > tolerance_tva(1) {
                sortie
                    .avertissements
                    .push(avertissement_ecart_de_ligne(line, attendu, saisie));
            }
        }
        if let Some((_, lu)) = &code
            && core_vat_lines::avertir_fournisseur_etranger(lu, pays_du_fournisseur)
        {
            sortie
                .avertissements
                .push(avertissement_fournisseur_etranger(line));
        }
        sortie.sources.push(source);
        sortie.acquisitions.push(acquisition);
        sortie.formes.push(forme);
    }
    controler_taux_a_la_date(tx, company_id, date, &a_controler).await?;
    Ok(sortie)
}

/// Le contrôle contre la liste datée des taux (AC-4, #396 a), à la date de la
/// pièce, taux suisses seuls — comme la facture client (`invoices.rs`).
async fn controler_taux_a_la_date(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    taux: &[Decimal],
) -> Result<(), DbError> {
    if taux.is_empty() {
        return Ok(());
    }
    vat_rates::ensure_rates_valid(
        &mut **tx,
        company_id,
        kesh_core::accounting::juridiction::Juridiction::CH,
        vat_rates::PorteeTaux::ALaDate(date),
        VatRateBasis::DocumentDate,
        taux,
    )
    .await
}

// ---------------------------------------------------------------------------
// La validation (AC-4, AC-6)
// ---------------------------------------------------------------------------

/// Ce que la validation a lu : le verdict du prédicat, et le code lu de chaque
/// ligne (dans l'ordre des positions).
#[derive(Debug, Clone)]
pub struct ValidationTvaAchat {
    pub service: ServiceDocumentsCodes,
    pub codes: Vec<Option<CodeLu>>,
    /// Story 87-1a (C-1a-17) — le statut lu à la date de la pièce, passé tel quel
    /// à `vat_received` (jamais relu) : le reçu s'y distingue du convenu par
    /// `est_recu(statut)`.
    pub statut: kesh_core::accounting::vat_settings::StatutTva,
}

/// Les contrôles de TVA de la validation (AC-4, AC-6), **après** les refus de
/// forme, de projet et de comptes, sur les **positions** des lignes de la pièce.
/// **Aucun taux n'est remplacé** (C-7a-12). Dans l'ordre :
///
/// 1. statut TVA de la date et verdict du prédicat partagé ;
/// 2. les taux **enregistrés** des lignes sans code, ou d'un code qui rend
///    `SansTaux`, contre la liste datée (hors acquisition et TVA seule) ;
/// 3. genre et juridiction de toutes les lignes codées, dans l'ordre des
///    positions (`SUPPLIER_LINE_VAT_CODE_KIND` ; une TVA seule n'admet que la
///    forme ordinaire) ;
/// 4. pré-passe : rangs de `controler_lignes` sur une `LigneACoder` « base » par
///    ligne codée (rang = position), avertissements jetés ;
/// 5. `VAT_CODE_REQUIRED` si le verdict est `Servi` et qu'une ligne n'a pas de
///    code, avec la proposition du moment (jamais appliquée, C-7a-8).
pub async fn controler_validation(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    lignes: &[SupplierInvoiceLine],
) -> Result<ValidationTvaAchat, DbError> {
    let statut = vat_settings::status_at_on(tx, company_id, date).await?;
    let service = core_vat_lines::service_documents_codes(&statut);
    let mut codes: Vec<Option<CodeLu>> = Vec::with_capacity(lignes.len());
    for l in lignes {
        codes.push(match l.vat_code_id {
            Some(id) => vat_lines::code_lu_de_la_societe(tx, company_id, id).await?,
            None => None,
        });
    }
    // (2) Les taux enregistrés contre la liste datée.
    let mut a_controler = Vec::new();
    for (l, c) in lignes.iter().zip(&codes) {
        if l.declared_base_amount.is_some() {
            continue;
        }
        match c {
            None if l.vat_code_id.is_none() => a_controler.push(l.vat_rate),
            None => {}
            Some(lu) => {
                if forme_de_ligne(None, Some(lu)) == FormeLigneAchat::Acquisition {
                    continue;
                }
                if vat_lines::taux_du_code(&mut **tx, company_id, lu, date).await?
                    == TauxDuCode::SansTaux
                {
                    a_controler.push(l.vat_rate);
                }
            }
        }
    }
    controler_taux_a_la_date(tx, company_id, date, &a_controler).await?;
    // (3) Genre et juridiction, dans l'ordre des positions.
    for (l, c) in lignes.iter().zip(&codes) {
        let (Some(id), Some(lu)) = (l.vat_code_id, c) else {
            continue;
        };
        let admise = forme_admise_achat(lu);
        let refuse = match admise {
            None => true,
            Some(FormeAdmiseAchat::Acquisition) => l.declared_base_amount.is_some(),
            Some(FormeAdmiseAchat::Ordinaire) => false,
        };
        if refuse {
            return Err(DbError::VatDocumentRefused(
                RefusDocumentTva::SupplierLineVatCodeKind {
                    line: l.position as usize + 1,
                    vat_code_id: id,
                    kind: lu.kind.as_str(),
                    jurisdiction: lu.jurisdiction.to_string(),
                },
            ));
        }
        // Revue de code P3 (HIGH-1) : un brouillon enregistré avant ne fait pas
        // écrire d'impôt préalable sous un code sans impôt préalable.
        refuser_une_tva_sans_impot_prealable(
            lu,
            l.position as usize + 1,
            l.declared_base_amount.is_some(),
            l.vat_amount,
        )?;
    }
    // (4) La pré-passe commune (Story 85-7a, L3), rang = position.
    let a_coder: Vec<vat_lines::LigneDePrePasse> = lignes
        .iter()
        .filter_map(|l| {
            l.vat_code_id.map(|code| vat_lines::LigneDePrePasse {
                rang: l.position as usize + 1,
                debit: l.line_total,
                credit: Decimal::ZERO,
                compte: l.expense_account_id,
                code,
            })
        })
        .collect();
    vat_lines::pre_passe_par_positions(tx, company_id, date, &a_coder).await?;
    // (5) `VAT_CODE_REQUIRED` — `match` exhaustif, sans bras `_` (C-7a-21).
    // Story 86-4a (AC-17, C-4-4) : pas en TDFN, aucun impôt préalable à compter.
    let exige = match service {
        ServiceDocumentsCodes::Servi => true,
        ServiceDocumentsCodes::ServiParTdfn
        | ServiceDocumentsCodes::NonAssujetti
        | ServiceDocumentsCodes::NonServi(_) => false,
    };
    if exige {
        let mut sans_code = Vec::new();
        for l in lignes.iter().filter(|l| l.vat_code_id.is_none()) {
            let proposition = if l.declared_base_amount.is_some() {
                None
            } else {
                let lue =
                    proposer_pour_une_ligne_d_achat(tx, company_id, date, l.expense_account_id)
                        .await?;
                // Revue de code P4 (MEDIUM-1) : même règle qu'au brouillon — un code
                // sans impôt préalable n'est pas proposé à une ligne qui porte une TVA.
                let admis = match lue.code.as_ref() {
                    Some(c) => proposable_avec_la_tva(&vat_lines::code_lu(c)?, l.vat_amount),
                    None => true,
                };
                admis.then_some(lue.proposition)
            };
            sans_code.push(LigneSansCode {
                position: l.position as usize + 1,
                proposed_vat_code_id: proposition.and_then(|p| p.code_id),
                proposed_source: proposition.and_then(|p| p.source).map(|s| s.as_str()),
            });
        }
        if !sans_code.is_empty() {
            return Err(DbError::VatDocumentRefused(
                RefusDocumentTva::CodeRequired { lines: sans_code },
            ));
        }
    }
    Ok(ValidationTvaAchat {
        service,
        codes,
        statut,
    })
}

/// Les lignes telles que l'assembleur les lit (AC-15) : forme, montant, taux,
/// TVA saisie, compte, code (part déductible ; taux du code à la date pour une
/// acquisition, `None` sans taux), base déclarée.
pub async fn lire_lignes_a_assembler(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    lignes: &[SupplierInvoiceLine],
    codes: &[Option<CodeLu>],
) -> Result<Vec<LigneAAssembler>, DbError> {
    let mut sortie = Vec::with_capacity(lignes.len());
    for (l, c) in lignes.iter().zip(codes) {
        let forme = forme_de_ligne(l.declared_base_amount, c.as_ref());
        let code = match (l.vat_code_id, c) {
            (Some(id), Some(lu)) => {
                let taux_acquisition = if forme == FormeLigneAchat::Acquisition {
                    vat_lines::taux_du_code(&mut **tx, company_id, lu, date)
                        .await?
                        .taux()
                } else {
                    None
                };
                Some(CodeDeLigneAchat {
                    id,
                    deductible_pct: lu.deductible_pct,
                    taux_acquisition,
                })
            }
            _ => None,
        };
        sortie.push(LigneAAssembler {
            position: l.position as usize + 1,
            ligne: LigneAchat {
                forme,
                montant: l.line_total,
                taux: l.vat_rate,
                tva_saisie: l.vat_amount,
            },
            compte_charge: l.expense_account_id,
            code,
            base_declaree: l.declared_base_amount,
        });
    }
    Ok(sortie)
}

/// Les codes lus de lignes (lecture ordinaire, dans la société).
pub async fn lire_codes(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    lignes: &[SupplierInvoiceLine],
) -> Result<Vec<Option<CodeLu>>, DbError> {
    let mut codes = Vec::with_capacity(lignes.len());
    for l in lignes {
        codes.push(match l.vat_code_id {
            Some(id) => vat_lines::code_lu_de_la_societe(tx, company_id, id).await?,
            None => None,
        });
    }
    Ok(codes)
}
