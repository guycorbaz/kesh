//! Le code TVA de la ligne de contrepartie d'une acceptation de rapprochement
//! (Story 82-5a, #1605) : frais et règles des prestataires (PayPal, Stripe,
//! Wise), paiement par carte Wise groupé, règle du rapprochement bancaire.
//!
//! Trois temps, trois fonctions :
//!
//! 1. [`resoudre_codage_in_tx`] — **lit** ce que le codage demande, dans la
//!    transaction de l'appelant (acceptation ou revue), sans montant : le choix
//!    du corps ([`ChoixTva`]), sinon la proposition du défaut du compte de
//!    contrepartie (la séquence de `GET /vat-codes/proposal`,
//!    `vat_lines::proposer_code_du_defaut`), le statut TVA de la date, le taux
//!    du code à la date et le compte de TVA **désigné** aux réglages de
//!    facturation (`company_invoice_settings::find_by_company`, sans création ni
//!    verrou, puis [`compte_tva_designe`]). **Une contrepartie sans défaut, et
//!    sans code choisi, ne lit rien** : l'écriture, la réponse et l'audit
//!    restent ceux d'avant la story.
//! 2. [`juger_codage`] — **la seule** fonction qui juge, pure : la devise de la
//!    contrepartie, le plan (`planifier_codage`) sur le montant CHF de la ligne,
//!    la correspondance des refus du plan, puis le compte de TVA si le plan a
//!    une ligne de TVA. L'acceptation et la revue l'appellent toutes deux : elles
//!    ne peuvent pas juger différemment le même codage au même montant.
//! 3. [`appliquer_codage`] — compose les lignes de l'écriture (base, TVA, part
//!    non déductible) ; la revue, elle, traduit le jugement en
//!    [`VatProposalView`] ([`vue_de_revue`]).
//!
//! **Impôt préalable calculé** (C-82-5-22) : une ligne d'impôt préalable tirée
//! du montant payé ne s'écrit que sur un `vatCodeId` **explicite** ; sous une
//! proposition implicite, l'achat s'écrit sans code
//! (`input_tax_needs_confirmation`) et la revue le montre avec
//! `explicitChoiceRequired`.
//!
//! Lectures **ordinaires** (non verrouillantes), après les verrous de compte de
//! l'acceptation ; le compte de TVA n'est verrouillé qu'à l'écriture, par le
//! `LOCK IN SHARE MODE` de `create_in_tx_inner`.

use std::collections::HashMap;

use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::VatCodeKind;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_lines::{
    CodeLu, EntreePlan, LineVat, PlanCodage, RefusPlan, RoleCompteTva, SourceProposition,
    VatLineRole, planifier_codage,
};
use kesh_core::accounting::vat_settings::StatutTva;
use kesh_core::types::format_two_decimals;
use kesh_db::entities::{NewJournalEntryLine, VatCode};
use kesh_db::errors::DbError;
use kesh_db::repositories::bank_accounts::BASE_CURRENCY;
use kesh_db::repositories::{company_invoice_settings, vat_codes, vat_lines, vat_rates};
use kesh_reconciliation::provider_review::{VatProposalView, VatTaxLineView};
use rust_decimal::Decimal;
use sqlx::{MySql, Transaction};

use crate::errors::AppError;
use crate::vat_tax_account::{CompteTvaDesigne, compte_tva_designe};

/// Le choix du corps d'acceptation (`vatCodeId`, AC-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChoixTva {
    /// Champ absent : la proposition du serveur.
    Proposition,
    /// `null` : sans code (l'écriture d'avant).
    SansCode,
    /// Un nombre : ce code, qui l'emporte.
    Code(i64),
}

impl ChoixTva {
    /// Le choix lu du champ à trois états.
    pub fn du_corps(v: Option<Option<i64>>) -> Self {
        match v {
            None => Self::Proposition,
            Some(None) => Self::SansCode,
            Some(Some(id)) => Self::Code(id),
        }
    }
}

/// Le contrôle de forme de `vatCodeId` (AC-5) : un nombre non positif est un
/// corps invalide (`400 VALIDATION_ERROR` global, message nommant le champ) ;
/// absent et `null` passent. `kind` : le genre de la proposition, pour le
/// message.
pub fn vat_code_id_positif(v: Option<Option<i64>>, kind: &str) -> Result<(), String> {
    match v {
        Some(Some(id)) if id <= 0 => Err(format!(
            "vatCodeId doit être strictement positif (type='{kind}')"
        )),
        _ => Ok(()),
    }
}

/// Pour quoi on résout : l'écriture (acceptation) ou la revue, qui montre ce
/// que l'écriture ferait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageCodage {
    Ecriture,
    Revue,
}

/// D'où vient le code retenu, ou pourquoi il n'y en a pas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provenance {
    /// Le défaut du compte de contrepartie.
    Account,
    /// L'équivalent du défaut pour la méthode de l'année.
    Equivalence,
    /// Le code choisi au corps.
    Override,
    /// Aucun code proposé (ou `null`).
    None,
    /// Contrepartie en devise : non codée (C-82-5-9).
    ForeignCounterparty,
    /// Genre `acquisition` / `correction` proposé : non automatisé (C-82-5-8).
    KindNotAutomated,
    /// Impôt préalable calculé proposé implicitement : non écrit (C-82-5-22).
    InputTaxNeedsConfirmation,
}

impl Provenance {
    /// La valeur de l'audit (`source`) et de la revue.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::Equivalence => "equivalence",
            Self::Override => "override",
            Self::None => "none",
            Self::ForeignCounterparty => "foreign_counterparty",
            Self::KindNotAutomated => "kind_not_automated",
            Self::InputTaxNeedsConfirmation => "input_tax_needs_confirmation",
        }
    }
}

/// Le compte de contrepartie tel que l'appelant l'a lu : son identifiant et son
/// code TVA par défaut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompteContrepartie {
    pub id: i64,
    pub default_vat_code_id: Option<i64>,
}

/// Un refus par proposition (*Pattern batch*) : code canonique et `details`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusCodage {
    pub code: &'static str,
    pub details: serde_json::Value,
}

/// L'échec d'une résolution : un refus par proposition, ou une erreur (de
/// base, ou structurelle) que l'appelant convertit selon son patron.
#[derive(Debug)]
pub enum EchecCodage {
    Refus(RefusCodage),
    Erreur(AppError),
}

impl From<DbError> for EchecCodage {
    fn from(e: DbError) -> Self {
        Self::Erreur(AppError::Database(e))
    }
}

/// Le plan jugé : ce qui s'écrit, la provenance finale et le compte de TVA
/// retenu (plan à ligne de TVA seulement).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanJuge {
    pub plan: PlanCodage,
    pub provenance: Provenance,
    pub compte_tva_id: Option<i64>,
}

/// Ce qu'a lu [`resoudre_codage_in_tx`] — sans montant : tout se mémoïse par
/// (compte, date, choix). Le plan écrit s'y inscrit à l'application
/// (`ecrit`), d'où l'audit tire ses champs.
#[derive(Debug, Clone)]
pub struct Codage {
    pub choix: ChoixTva,
    pub date: NaiveDate,
    /// Le code retenu, lu, et ce que les règles en lisent.
    pub code: Option<(VatCode, CodeLu)>,
    pub taux: Option<Decimal>,
    pub statut: Option<StatutTva>,
    /// Le compte de TVA désigné du rôle que le code exige (non jugé) ; `None`
    /// quand le code n'en exige pas (ou qu'aucun code n'est retenu).
    pub compte_tva: Option<CompteTvaDesigne>,
    pub provenance: Provenance,
    /// Le code que le serveur proposait (audit `override_none`, revue).
    pub propose: Option<i64>,
    /// Revue : le code proposé est un impôt préalable calculé, qui ne s'écrirait
    /// que sur un choix explicite (`explicitChoiceRequired`).
    pub confirmation_requise: bool,
    /// Le plan écrit, posé par [`appliquer_codage`].
    pub ecrit: Option<PlanJuge>,
    /// `null` contre un défaut qui propose un code : cette proposition,
    /// résolue comme l'écriture l'aurait résolue (jamais écrite).
    pub proposition_ecartee: Option<Box<Codage>>,
    /// Posé par [`appliquer_codage`] : la proposition écartée par le `null`
    /// aurait-elle codé la ligne (plan autre que `SansCode`) ? Seul ce cas
    /// s'audite en `override_none` (AC-8).
    pub proposition_aurait_code: bool,
    /// Les avertissements de TVA de l'écriture (81-4b, en JSON), posés par
    /// l'appelant après l'écriture (AC-8, C-82-5-6).
    pub avertissements: Vec<serde_json::Value>,
}

impl Codage {
    fn sans_lecture(choix: ChoixTva, date: NaiveDate) -> Self {
        Self {
            choix,
            date,
            code: None,
            taux: None,
            statut: None,
            compte_tva: None,
            provenance: Provenance::None,
            propose: None,
            confirmation_requise: false,
            ecrit: None,
            proposition_ecartee: None,
            proposition_aurait_code: false,
            avertissements: Vec::new(),
        }
    }
}

/// La contrepartie est-elle en devise ? **Le** prédicat (AC-2), extrait du
/// calcul de `write_provider_entry` : la contrepartie est dans la devise du
/// compte du plan du compte de prestataire, et cette devise n'est pas le CHF
/// (sa ligne porte alors le montant en devise). Une ligne en devise n'est pas
/// codée (C-82-5-9). Toujours faux pour un paiement par carte Wise groupé et
/// pour la règle bancaire, qui écrivent leur charge en CHF.
pub fn contrepartie_en_devise(ledger_currency: &str, counterparty_currency: Option<&str>) -> bool {
    ledger_currency != BASE_CURRENCY && counterparty_currency == Some(ledger_currency)
}

/// Le rôle du compte de TVA dans le type du dépôt (`kesh_db`, que lit
/// [`compte_tva_designe`]) — le même que [`RoleCompteTva::role_du_compte`]
/// dans celui de `kesh-core`.
fn role_du_depot(role: RoleCompteTva) -> kesh_db::entities::AccountRole {
    match role {
        RoleCompteTva::Due => kesh_db::entities::AccountRole::VatPayable,
        RoleCompteTva::Prealable => kesh_db::entities::AccountRole::VatRecoverable,
    }
}

/// Le genre d'un code exige-t-il un compte de TVA sous ce statut ? (vente ou
/// achat à catégorie de taux, méthode effective, société assujettie).
fn exige_un_compte_tva(lu: &CodeLu, statut: &StatutTva) -> Option<RoleCompteTva> {
    let effective = matches!(
        statut,
        StatutTva::Assujetti { reglage, .. } if reglage.method == VatMethod::Effective
    );
    if !effective || lu.rate_category.is_none() {
        return None;
    }
    match lu.kind {
        VatCodeKind::Sale => Some(RoleCompteTva::Due),
        VatCodeKind::Purchase => Some(RoleCompteTva::Prealable),
        _ => None,
    }
}

/// Résout le codage de la ligne de contrepartie (AC-2) — voir l'en-tête du
/// module. Le compte de contrepartie et son défaut sont ceux que l'appelant a
/// déjà lus. **Sans défaut et sans code choisi, rien n'est lu.**
pub async fn resoudre_codage_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    compte: CompteContrepartie,
    date: NaiveDate,
    choix: ChoixTva,
    usage: UsageCodage,
) -> Result<Codage, EchecCodage> {
    let mut codage = Codage::sans_lecture(choix, date);
    let (code, provenance) = match choix {
        ChoixTva::Proposition | ChoixTva::SansCode => {
            if compte.default_vat_code_id.is_none() {
                return Ok(codage);
            }
            let lue = vat_lines::proposer_code_du_defaut(
                tx,
                company_id,
                None,
                None,
                compte.default_vat_code_id,
                date,
                None,
            )
            .await?;
            codage.statut = Some(lue.statut);
            codage.propose = lue.proposition.code_id;
            let Some(code) = lue.code else {
                return Ok(codage);
            };
            let provenance = match lue.proposition.source {
                Some(SourceProposition::Equivalence) => Provenance::Equivalence,
                _ => Provenance::Account,
            };
            if choix == ChoixTva::SansCode {
                // La proposition que le `null` écarte, résolue comme l'écriture
                // l'aurait résolue : `appliquer_codage` la juge sur le montant
                // pour savoir si elle aurait été appliquée (audit
                // `override_none`, AC-8). Rien de ce qu'elle lit ne s'écrit.
                let mut ombre = Codage::sans_lecture(ChoixTva::Proposition, date);
                ombre.statut = codage.statut.clone();
                ombre.propose = codage.propose;
                completer_codage(
                    tx,
                    company_id,
                    &mut ombre,
                    code,
                    provenance,
                    UsageCodage::Ecriture,
                )
                .await?;
                codage.proposition_ecartee = Some(Box::new(ombre));
                return Ok(codage);
            }
            (code, provenance)
        }
        ChoixTva::Code(id) => {
            let Some(code) = vat_codes::find_by_id_for_company(tx, company_id, id).await? else {
                return Err(EchecCodage::Refus(RefusCodage {
                    code: "VAT_CODE_NOT_FOUND",
                    details: serde_json::json!({ "vatCodeId": id }),
                }));
            };
            codage.statut = Some(
                kesh_db::repositories::vat_settings::status_at_on(tx, company_id, date).await?,
            );
            (code, Provenance::Override)
        }
    };
    completer_codage(tx, company_id, &mut codage, code, provenance, usage).await?;
    Ok(codage)
}

/// La fin de la résolution d'un code retenu : ce que les règles en lisent, le
/// taux à la date et le compte de TVA désigné ; le code et sa provenance
/// s'inscrivent dans `codage` (sauf l'impôt préalable calculé proposé
/// implicitement, à l'écriture : provenance `input_tax_needs_confirmation`,
/// aucun code).
async fn completer_codage(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    codage: &mut Codage,
    code: VatCode,
    provenance: Provenance,
    usage: UsageCodage,
) -> Result<(), EchecCodage> {
    let date = codage.date;
    let lu = vat_lines::code_lu(&code)?;
    let statut = codage
        .statut
        .clone()
        .ok_or_else(|| EchecCodage::Erreur(AppError::Internal("codage : statut non lu".into())))?;
    let compte_exige = exige_un_compte_tva(&lu, &statut);
    // Impôt préalable calculé, proposé implicitement (C-82-5-22) : jamais écrit
    // sans choix explicite — jugé sur le code, non sur le montant.
    if codage.choix == ChoixTva::Proposition
        && compte_exige == Some(RoleCompteTva::Prealable)
        && lu.deductible_pct > Decimal::ZERO
    {
        match usage {
            UsageCodage::Ecriture => {
                codage.provenance = Provenance::InputTaxNeedsConfirmation;
                return Ok(());
            }
            UsageCodage::Revue => codage.confirmation_requise = true,
        }
    }
    if compte_exige.is_some()
        && let Some(categorie) = &lu.rate_category
    {
        // Le taux se lit dans la juridiction du code (Story 81-1c, AC-7).
        codage.taux = vat_rates::find_for_category_at_date(
            &mut **tx,
            company_id,
            lu.jurisdiction,
            categorie,
            date,
        )
        .await?
        .map(|r| r.rate);
    }
    if let Some(role) = compte_exige {
        let reglages = company_invoice_settings::find_by_company(&mut **tx, company_id).await?;
        codage.compte_tva = Some(match reglages {
            None => CompteTvaDesigne::NonDesigne,
            Some(r) => compte_tva_designe(tx, company_id, &r, role_du_depot(role))
                .await
                .map_err(EchecCodage::Erreur)?,
        });
    }
    codage.code = Some((code, lu));
    codage.provenance = provenance;
    Ok(())
}

/// Le refus d'un défaut structurel du codage (`INTERNAL_ERROR`, par
/// proposition), que l'appelant trace : tous les codes de refus du codage
/// naissent dans ce module.
pub fn refus_interne() -> RefusCodage {
    RefusCodage {
        code: "INTERNAL_ERROR",
        details: serde_json::json!({}),
    }
}

/// Le refus `CONFIGURATION_REQUIRED` d'un compte de TVA.
fn configuration_requise(role: RoleCompteTva, reason: &str) -> RefusCodage {
    RefusCodage {
        code: "CONFIGURATION_REQUIRED",
        details: serde_json::json!({
            "role": role.role_du_compte().as_str(),
            "reason": reason,
        }),
    }
}

/// **La** fonction qui juge un codage sur le montant CHF de la ligne (AC-3),
/// dans cet ordre : la devise (`en_devise`, prédicat
/// [`contrepartie_en_devise`] calculé par l'appelant), le plan
/// ([`planifier_codage`]), la correspondance de ses refus, puis le compte de
/// TVA, jugé seulement si le plan a une ligne de TVA.
pub fn juger_codage(
    codage: &Codage,
    montant_chf: Decimal,
    en_devise: bool,
) -> Result<PlanJuge, RefusCodage> {
    let sans_code = |provenance| PlanJuge {
        plan: PlanCodage::SansCode,
        provenance,
        compte_tva_id: None,
    };
    if en_devise {
        if let ChoixTva::Code(id) = codage.choix {
            return Err(RefusCodage {
                code: "VALIDATION_ERROR",
                details: serde_json::json!({
                    "reason": "vat_code_on_foreign_counterparty",
                    "vatCodeId": id,
                }),
            });
        }
        let quelque_chose = codage.code.is_some()
            || codage.propose.is_some()
            || codage.provenance != Provenance::None;
        return Ok(sans_code(if quelque_chose {
            Provenance::ForeignCounterparty
        } else {
            Provenance::None
        }));
    }
    let (Some((code, lu)), Some(statut)) = (&codage.code, &codage.statut) else {
        return Ok(sans_code(codage.provenance));
    };
    let plan = match planifier_codage(EntreePlan {
        montant: montant_chf,
        code: Some((code.id, lu)),
        statut,
        taux: codage.taux,
    }) {
        Ok(p) => p,
        Err(RefusPlan::GenreNonAutomatise) => {
            if matches!(codage.choix, ChoixTva::Code(_)) {
                return Err(RefusCodage {
                    code: "VAT_CODE_KIND_NOT_AUTOMATED",
                    details: serde_json::json!({
                        "vatCodeId": code.id,
                        "kind": lu.kind.as_str(),
                    }),
                });
            }
            return Ok(sans_code(Provenance::KindNotAutomated));
        }
        Err(RefusPlan::TauxAbsent { categorie }) => {
            return Err(RefusCodage {
                code: "VAT_RATE_MISSING_AT_DATE",
                details: serde_json::json!({
                    "vatCodeId": code.id,
                    "category": categorie,
                    "date": codage.date.to_string(),
                }),
            });
        }
    };
    let compte_tva_id = match &plan {
        PlanCodage::BaseEtTva { compte_tva, .. } => match &codage.compte_tva {
            Some(CompteTvaDesigne::Designe(a)) if a.active && a.postable => Some(a.id),
            Some(CompteTvaDesigne::Designe(_)) => {
                return Err(configuration_requise(*compte_tva, "account_unusable"));
            }
            Some(CompteTvaDesigne::MauvaisRole) => {
                return Err(configuration_requise(*compte_tva, "wrong_role"));
            }
            Some(CompteTvaDesigne::NonDesigne) | None => {
                return Err(configuration_requise(*compte_tva, "not_configured"));
            }
        },
        _ => None,
    };
    Ok(PlanJuge {
        plan,
        provenance: codage.provenance,
        compte_tva_id,
    })
}

/// Remplace la ligne de contrepartie d'indice `indice` par le plan que rend
/// [`juger_codage`] sur son montant (AC-3) ; le plan écrit s'inscrit dans
/// `codage.ecrit`. Côté et projet suivent la ligne d'origine ; la ligne de
/// base garde son montant en devise (jamais présent : une ligne en devise
/// n'est pas codée), les lignes de TVA et non déductible n'en ont pas. La somme
/// des lignes égale le montant d'origine ; aucune ligne à 0,00.
pub fn appliquer_codage(
    lignes: &mut Vec<NewJournalEntryLine>,
    indice: usize,
    codage: &mut Codage,
    groupe: i16,
) -> Result<(), RefusCodage> {
    let origine = lignes[indice].clone();
    let debit = origine.debit > Decimal::ZERO;
    let montant = if debit { origine.debit } else { origine.credit };
    let en_devise = origine.foreign.is_some();
    let juge = juger_codage(codage, montant, en_devise)?;
    // Un refus de la proposition écartée (taux absent, compte de TVA non
    // désigné…) veut dire qu'elle n'aurait rien écrit : pas d'`override_none`.
    codage.proposition_aurait_code = codage.proposition_ecartee.as_deref().is_some_and(|p| {
        juger_codage(p, montant, en_devise).is_ok_and(|j| j.plan != PlanCodage::SansCode)
    });
    let ligne = |account_id: i64, m: Decimal, vat: Option<LineVat>, foreign| NewJournalEntryLine {
        account_id,
        debit: if debit { m } else { Decimal::ZERO },
        credit: if debit { Decimal::ZERO } else { m },
        project_id: origine.project_id,
        foreign,
        vat,
    };
    let attribut = |code_id: i64, role: VatLineRole| {
        Some(LineVat {
            code_id,
            role,
            group: groupe,
            base_amount: None,
        })
    };
    let compte = origine.account_id;
    let remplacement: Vec<NewJournalEntryLine> = match &juge.plan {
        PlanCodage::SansCode => vec![origine.clone()],
        PlanCodage::BaseSeule { code_id, .. } => vec![NewJournalEntryLine {
            vat: attribut(*code_id, VatLineRole::Base),
            ..origine.clone()
        }],
        PlanCodage::BaseEtTva {
            code_id,
            base,
            tva,
            non_deductible,
            ..
        } => {
            let Some(compte_tva) = juge.compte_tva_id else {
                return Err(refus_interne());
            };
            let mut v = vec![
                ligne(
                    compte,
                    *base,
                    attribut(*code_id, VatLineRole::Base),
                    origine.foreign.clone(),
                ),
                ligne(compte_tva, *tva, attribut(*code_id, VatLineRole::Tax), None),
            ];
            if *non_deductible > Decimal::ZERO {
                v.push(ligne(compte, *non_deductible, None, None));
            }
            v
        }
        PlanCodage::BaseEtNonDeductible {
            code_id,
            base,
            non_deductible,
        } => vec![
            ligne(
                compte,
                *base,
                attribut(*code_id, VatLineRole::Base),
                origine.foreign.clone(),
            ),
            ligne(compte, *non_deductible, None, None),
        ],
    };
    lignes.splice(indice..=indice, remplacement);
    codage.ecrit = Some(juge);
    Ok(())
}

/// Les détails d'audit `vat` (AC-8, C-82-5-14), à la racine des traces
/// existantes, ou `None` (octets inchangés) : une ligne codée →
/// `{ vat_code_id, source, tax_line, tax_line_computed? }` ; un `null` contre
/// une proposition que l'écriture aurait appliquée →
/// `{ source: "override_none", proposed_vat_code_id }`.
pub fn audit_tva(codage: &Codage) -> Option<serde_json::Value> {
    let ecrit = codage.ecrit.as_ref()?;
    let code_id = match &ecrit.plan {
        PlanCodage::SansCode => {
            return match (codage.choix, codage.propose) {
                (ChoixTva::SansCode, Some(propose)) if codage.proposition_aurait_code => {
                    Some(serde_json::json!({
                        "source": "override_none",
                        "proposed_vat_code_id": propose,
                    }))
                }
                _ => None,
            };
        }
        PlanCodage::BaseSeule { code_id, .. }
        | PlanCodage::BaseEtTva { code_id, .. }
        | PlanCodage::BaseEtNonDeductible { code_id, .. } => *code_id,
    };
    let mut o = serde_json::json!({
        "vat_code_id": code_id,
        "source": ecrit.provenance.as_str(),
        "tax_line": matches!(ecrit.plan, PlanCodage::BaseEtTva { .. }),
    });
    if let PlanCodage::BaseEtTva {
        compte_tva: RoleCompteTva::Prealable,
        ..
    } = ecrit.plan
    {
        o["tax_line_computed"] = serde_json::json!(true);
    }
    Some(o)
}

/// Ce que la revue montre du jugement d'un codage proposé (AC-7), ou `None`
/// (aucun code proposé : `vat` omis).
pub fn vue_de_revue(
    codage: &Codage,
    juge: &Result<PlanJuge, RefusCodage>,
) -> Option<VatProposalView> {
    let (code, lu) = codage.code.as_ref()?;
    let methode = match &codage.statut {
        Some(StatutTva::Assujetti { reglage, .. }) => Some(reglage.method.as_str()),
        _ => None,
    };
    let source = match codage.provenance {
        Provenance::Account | Provenance::Equivalence => Some(codage.provenance.as_str()),
        _ => None,
    };
    let mut vue = VatProposalView {
        status: "coded",
        vat_code_id: code.id,
        code: code.code.clone(),
        label: code.label.clone(),
        source,
        method: methode,
        tax_line: None,
        explicit_choice_required: false,
        non_deductible_amount: None,
        base_amount: None,
        category: lu.rate_category.clone(),
        role: None,
    };
    // Impôt préalable calculé proposé (C-82-5-22, C-82-5-36) : le choix
    // explicite se demande quel que soit le jugement — aussi sur
    // `rate_missing` et `vat_account_missing`, dont la cause peut être levée
    // entre la revue et l'acceptation (revue de code P1 de 82-5b, M1).
    vue.explicit_choice_required = codage.confirmation_requise;
    match juge {
        Ok(j) => match j.provenance {
            // Aucun code ne s'y écrit : rien à choisir.
            Provenance::ForeignCounterparty => {
                vue.status = "foreign_counterparty";
                vue.explicit_choice_required = false;
            }
            Provenance::KindNotAutomated => {
                vue.status = "kind_not_automated";
                vue.explicit_choice_required = false;
            }
            Provenance::None | Provenance::InputTaxNeedsConfirmation => return None,
            Provenance::Account | Provenance::Equivalence | Provenance::Override => match &j.plan {
                PlanCodage::SansCode => return None,
                PlanCodage::BaseSeule { montant, .. } => {
                    vue.base_amount = Some(format_two_decimals(*montant));
                }
                PlanCodage::BaseEtTva {
                    base,
                    tva,
                    non_deductible,
                    compte_tva,
                    ..
                } => {
                    vue.base_amount = Some(format_two_decimals(*base));
                    vue.tax_line = j.compte_tva_id.map(|account_id| VatTaxLineView {
                        account_id,
                        amount: format_two_decimals(*tva),
                        computed: true,
                    });
                    if *non_deductible > Decimal::ZERO {
                        vue.non_deductible_amount = Some(format_two_decimals(*non_deductible));
                    }
                    vue.role = Some(compte_tva.role_du_compte().as_str());
                }
                PlanCodage::BaseEtNonDeductible {
                    base,
                    non_deductible,
                    ..
                } => {
                    vue.base_amount = Some(format_two_decimals(*base));
                    vue.non_deductible_amount = Some(format_two_decimals(*non_deductible));
                }
            },
        },
        Err(r) => match r.code {
            "VAT_RATE_MISSING_AT_DATE" => {
                vue.status = "rate_missing";
                vue.category = r.details["category"].as_str().map(str::to_string);
            }
            "CONFIGURATION_REQUIRED" => {
                vue.status = "vat_account_missing";
                vue.role = match r.details["role"].as_str() {
                    Some("VatPayable") => Some("VatPayable"),
                    Some("VatRecoverable") => Some("VatRecoverable"),
                    _ => None,
                };
            }
            autre => {
                tracing::error!(code = autre, "revue : refus inattendu d'un codage proposé");
                return None;
            }
        },
    }
    Some(vue)
}

/// La mémoire d'une revue (AC-7) : les **lectures** se mémoïsent par
/// (compte, date) — défaut, code, équivalences, statut, taux, compte de TVA —,
/// jamais le plan, qui dépend du montant de chaque transaction. `lectures`
/// compte les résolutions faites (contrôle de la mémoire en test).
#[derive(Debug, Default)]
pub struct MemoRevue {
    codages: HashMap<(i64, NaiveDate), Option<Codage>>,
    /// Le nombre de résolutions lues en base.
    pub lectures: usize,
}

impl MemoRevue {
    /// Le codage proposé pour `compte` à `date`, lu une fois. `None` si la
    /// résolution a refusé (inattendu sous une proposition : tracé, `vat`
    /// omis). Une erreur de base remonte.
    pub async fn codage(
        &mut self,
        tx: &mut Transaction<'_, MySql>,
        company_id: i64,
        compte: CompteContrepartie,
        date: NaiveDate,
    ) -> Result<Option<Codage>, AppError> {
        if let Some(c) = self.codages.get(&(compte.id, date)) {
            return Ok(c.clone());
        }
        self.lectures += 1;
        let c = match resoudre_codage_in_tx(
            tx,
            company_id,
            compte,
            date,
            ChoixTva::Proposition,
            UsageCodage::Revue,
        )
        .await
        {
            Ok(c) => Some(c),
            Err(EchecCodage::Erreur(e)) => return Err(e),
            Err(EchecCodage::Refus(r)) => {
                tracing::error!(code = r.code, "revue : refus inattendu d'une proposition");
                None
            }
        };
        self.codages.insert((compte.id, date), c.clone());
        Ok(c)
    }
}

/// Ce qu'une proposition de revue demande pour montrer son code TVA : la
/// contrepartie, et le montant CHF de sa ligne quand il est connu d'avance (le
/// montant du marchand d'un paiement par carte Wise groupé, toujours en CHF).
#[derive(Debug, Clone, Copy)]
pub struct ContrepartieRevue {
    pub compte_id: i64,
    pub chf_connu: Option<Decimal>,
}

/// Remplit `vat` des propositions d'une revue de prestataire (AC-7), dans sa
/// transaction de lecture, **après** que ses propositions sont complètes ; la
/// même fonction pour PayPal, Stripe et Wise. `quoi` rend, pour une
/// proposition, sa contrepartie (`fee`, `rule`, `card_group`) ou `None`.
///
/// Montant CHF : `chf_connu`, sinon `|montant|` pour un solde en CHF, sinon le
/// CHF au cours mensuel du mois de la transaction (le calcul de l'acceptation,
/// `provider_accept::chf_au_cours_du_mois`) — cours absent ou invalide : `vat`
/// omis. Contrepartie en devise : le prédicat [`contrepartie_en_devise`], faux
/// pour un montant connu d'avance (en CHF).
pub async fn remplir_vat_revue<P>(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    review: &mut kesh_reconciliation::provider_review::Review<P>,
    balances: &[kesh_db::repositories::bank_accounts::ProviderBalance],
    quoi: impl Fn(&P) -> Option<ContrepartieRevue>,
) -> Result<MemoRevue, AppError> {
    let mut memo = MemoRevue::default();
    let mut comptes: HashMap<
        i64,
        Option<kesh_db::repositories::provider_review::CounterpartyAccount>,
    > = HashMap::new();
    let mut cours: HashMap<(String, NaiveDate), Option<Decimal>> = HashMap::new();
    for p in review.proposals.iter_mut() {
        let Some(cp) = quoi(&p.proposal) else {
            continue;
        };
        let compte = match comptes.get(&cp.compte_id) {
            Some(c) => c.clone(),
            None => {
                let c = kesh_db::repositories::provider_review::counterparty_account(
                    &mut **tx,
                    company_id,
                    cp.compte_id,
                )
                .await?;
                comptes.insert(cp.compte_id, c.clone());
                c
            }
        };
        let Some(compte) = compte else {
            continue;
        };
        if compte.default_vat_code_id.is_none() {
            continue;
        }
        let t = &p.transaction;
        let devise_solde = balances
            .iter()
            .find(|b| b.account.id == t.bank_account_id)
            .map(|b| b.currency().to_string())
            .unwrap_or_else(|| t.currency.clone());
        let (montant, en_devise) = match cp.chf_connu {
            Some(chf) => (chf.abs(), false),
            None if devise_solde == BASE_CURRENCY => (t.amount.abs(), false),
            None => {
                let mois = kesh_core::exchange_rates::first_of_month(t.date);
                let cle = (devise_solde.clone(), mois);
                let chf = match cours.get(&cle) {
                    Some(v) => *v,
                    None => {
                        let v = match super::provider_accept::chf_au_cours_du_mois(
                            tx,
                            company_id,
                            &devise_solde,
                            Decimal::ONE,
                            t.date,
                        )
                        .await
                        {
                            Ok((_, r)) => Some(r.rate),
                            Err(super::provider_accept::EchecCours::Base(e)) => {
                                return Err(AppError::Database(e));
                            }
                            Err(_) => None,
                        };
                        cours.insert(cle, v);
                        v
                    }
                };
                let Some(rate) = chf else {
                    continue;
                };
                let Ok(chf) = kesh_core::accounting::fx::fx_chf(&t.amount.abs(), &rate) else {
                    continue;
                };
                (
                    chf,
                    contrepartie_en_devise(&devise_solde, compte.currency.as_deref()),
                )
            }
        };
        let compte_lu = CompteContrepartie {
            id: compte.id,
            default_vat_code_id: compte.default_vat_code_id,
        };
        let Some(codage) = memo.codage(tx, company_id, compte_lu, t.date).await? else {
            continue;
        };
        p.vat = vue_de_revue(&codage, &juger_codage(&codage, montant, en_devise));
    }
    Ok(memo)
}

#[cfg(test)]
#[path = "contrepartie_tva_tests.rs"]
mod tests;
