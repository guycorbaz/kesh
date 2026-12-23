//! Story 85-5 (Epic 85, TVA-5, refs #391) — **la décision de codage d'une
//! diminution de contre-prestation** : l'avoir d'une facture client et le solde
//! de son reste (escompte, perte sur débiteur) héritent du code et du taux de la
//! vente, ou s'écrivent comme avant (« repli »), jamais refusés pour un code
//! (AC-1).
//!
//! # Forme de la décision (C-5-15, point d'accroche de 86-4a)
//!
//! - l'appelant lit les lignes de l'écriture de vente **une seule fois**
//!   ([`super::invoice_settlements::sale_entry_lines`]) et le statut TVA de la
//!   date de la diminution (`vat_settings::status_at_on`), et les passe dans un
//!   [`ContexteDecision`] : aucune étape ne les relit ;
//! - les étapes 1 à 3 sont des fonctions **pures** du contexte, enchaînées dans
//!   une suite ordonnée ([`ETAPES`]) où l'étape 0 de 86-4a s'insère **en tête**
//!   sans toucher aux suivantes ; une étape qui conclut arrête la suite ;
//! - l'étape 4 ([`decider_codage_diminution`], fin de suite) juge la version
//!   codée par les contrôles de l'Epic 81 ([`super::vat_lines::controler_lignes`])
//!   puis par **le jugement du gel**, fonction séparée
//!   ([`juger_gel_version_codee`]) qu'une issue de l'étape 0 peut appeler seule ;
//! - le résultat est un type somme ([`DecisionDiminution`]) que les deux
//!   appelants (`credit_notes::create_credit_note`,
//!   `invoice_settlements_write::write_off_invoice`) lisent par un `match`
//!   exhaustif, sans bras par défaut.
//!
//! # Aucune copie du prédicat de service (AC-1 étapes 1 à 3)
//!
//! Le verdict se lit par `kesh_core::accounting::vat_lines::service_documents_codes`
//! (85-4a, C-4a-20) ; la clause « assujettie en méthode effective » de l'étape 1
//! par son accesseur `est_assujetti_en_methode_effective` (C-4a-26). Ni méthode
//! ni mode n'est testé ici.

use std::collections::HashSet;

use chrono::NaiveDate;
use kesh_core::accounting::vat_lines::{
    CodeRefusTva, RaisonNonServi, ServiceDocumentsCodes, est_code_d_achat, service_documents_codes,
};
use kesh_core::accounting::vat_settings::StatutTva;
use serde_json::{Value, json};
use sqlx::{MySql, Transaction};

use super::invoice_settlements::SaleEntryLine;
use super::journal_entries::Lecture;
use crate::entities::NewJournalEntryLine;
use crate::errors::DbError;

/// Le code d'avertissement d'un repli ou d'une limite d'une diminution (même
/// code que l'avertissement de document de 85-4a, AC-9).
pub const VAT_DOCUMENT_NOT_CODED: &str = "VAT_DOCUMENT_NOT_CODED";

// ---------------------------------------------------------------------------
// Prédicat et avertissements
// ---------------------------------------------------------------------------

/// **Le** prédicat « écriture de vente codée » (définitions de la fiche) : au
/// moins une ligne de l'écriture porte un attribut `vat` (base **ou** TVA). Une
/// facture entièrement à 0 % (exportations) est codée par ses bases. Fonction
/// pure des lignes déjà lues, sans refus : elle ne lit que la présence d'un
/// attribut (C-1-9 de 85-1 reste vraie).
pub fn ecriture_de_vente_codee(lignes: &[SaleEntryLine]) -> bool {
    lignes.iter().any(|l| l.vat.is_some())
}

/// L'avertissement d'un repli ou d'une limite : `{code, details: {reason, …}}`,
/// sans `line` (forme d'un avertissement de document de 85-4a, AC-6).
fn avertissement(reason: &str, plus: Option<(&str, Value)>) -> Value {
    let mut details = json!({ "reason": reason });
    if let (Some((cle, valeur)), Some(o)) = (plus, details.as_object_mut()) {
        o.insert(cle.into(), valeur);
    }
    json!({ "code": VAT_DOCUMENT_NOT_CODED, "details": details })
}

/// `origin_not_coded` : la vente n'est pas codée (AC-1 étape 1).
pub fn avertissement_origine_non_codee() -> Value {
    avertissement("origin_not_coded", None)
}

/// `net_tax_rate` | `flat_rate` | `received` : l'année de la diminution n'est
/// pas servie (AC-1 étape 3), la raison lue par `raison.code()` seul.
pub fn avertissement_annee_non_servie(raison: RaisonNonServi) -> Value {
    avertissement(raison.code(), None)
}

/// `code_unusable` : un code de la vente n'est plus utilisable à la date de la
/// diminution (AC-1 étape 4), `details.refusal` = le code stable du refus.
pub fn avertissement_code_inutilisable(refus: CodeRefusTva) -> Value {
    avertissement("code_unusable", Some(("refusal", json!(refus.as_str()))))
}

/// Story 85-8a1 (AC-1, C-8a1-7) — `purchase_code_on_sale` : une ligne de la
/// version codée porte un code d'achat ou d'acquisition (vente retouchée) ; la
/// diminution ne le recopie jamais. `details.reason` seul, sans autre champ.
pub fn avertissement_code_d_achat() -> Value {
    avertissement("purchase_code_on_sale", None)
}

/// `untaxed_part` : des parts sans TVA d'un solde codé n'atteignent pas le
/// formulaire (AC-7, limite assumée C-5-4), `details.codeIds` croissants.
pub fn avertissement_part_sans_tva(codes: &[i64]) -> Value {
    avertissement("untaxed_part", Some(("codeIds", json!(codes))))
}

// ---------------------------------------------------------------------------
// Les étapes
// ---------------------------------------------------------------------------

/// Ce que lisent les étapes : les lignes de la vente lues **une fois** par
/// l'appelant, le caractère codé du document (le solde, AC-5 ; toujours vrai
/// pour l'avoir, miroir de l'écriture) et le statut TVA de la date de la
/// diminution, lu une fois par l'appelant.
#[derive(Debug, Clone, Copy)]
pub struct ContexteDecision<'a> {
    /// Les lignes de l'écriture de vente.
    pub lignes_vente: &'a [SaleEntryLine],
    /// Chaque ligne chiffrée du document porte un code (le solde) ; l'avoir
    /// passe `true` (il reprend l'écriture, non le document).
    pub document_code: bool,
    /// Le statut TVA à la date de la diminution.
    pub statut: &'a StatutTva,
}

/// Ce que rend une étape : continuer, ou conclure au repli (avec ou sans
/// avertissement), en demandant ou non le jugement du gel de la version codée
/// (seule l'étape 0 de 86-4a, cas (b), le demande : les étapes 1 à 3 ne jugent
/// aucune ligne codée).
#[derive(Debug, Clone, PartialEq)]
pub enum Suite {
    /// L'étape ne conclut pas : la suivante décide.
    Continuer,
    /// Repli : l'écriture actuelle, sans code.
    Replier {
        /// L'avertissement à rendre, s'il y en a un.
        avertissement: Option<Value>,
        /// Juger le gel de la version codée avant de replier.
        juger_le_gel: bool,
    },
}

/// Une étape de la décision, pure.
pub type Etape = fn(&ContexteDecision<'_>) -> Suite;

/// Étape 1 — écriture de vente non codée (ou, pour le solde, document non
/// codé) → repli ; `origin_not_coded` **si et seulement si** le verdict du
/// prédicat partagé, lu pour les étapes 2 et 3 sur le même statut, dit la
/// société assujettie en méthode effective (accesseur de 85-4a, aucune variante
/// énumérée ici).
pub fn etape_origine(ctx: &ContexteDecision<'_>) -> Suite {
    if ecriture_de_vente_codee(ctx.lignes_vente) && ctx.document_code {
        return Suite::Continuer;
    }
    let effective = service_documents_codes(ctx.statut).est_assujetti_en_methode_effective();
    Suite::Replier {
        avertissement: effective.then(avertissement_origine_non_codee),
        juger_le_gel: false,
    }
}

/// Étapes 2 et 3 — **une** lecture du prédicat partagé : date non assujettie →
/// repli sans avertissement (C-0-4) ; année non servie → repli et
/// `VAT_DOCUMENT_NOT_CODED`, raison par `raison.code()` ; servie → étape 4.
/// `match` exhaustif, sans bras `_` : une variante neuve du verdict (86-4a)
/// rougit ici à la compilation.
pub fn etape_service(ctx: &ContexteDecision<'_>) -> Suite {
    match service_documents_codes(ctx.statut) {
        ServiceDocumentsCodes::NonAssujetti => Suite::Replier {
            avertissement: None,
            juger_le_gel: false,
        },
        ServiceDocumentsCodes::NonServi(raison) => Suite::Replier {
            avertissement: Some(avertissement_annee_non_servie(raison)),
            juger_le_gel: false,
        },
        ServiceDocumentsCodes::Servi => Suite::Continuer,
    }
}

/// La suite des étapes 1 à 3, dans l'ordre. L'étape 0 de 86-4a s'insère en
/// tête (`[etape_0, etape_origine, etape_service]`) sans toucher aux suivantes.
pub const ETAPES: [Etape; 2] = [etape_origine, etape_service];

// ---------------------------------------------------------------------------
// La décision
// ---------------------------------------------------------------------------

/// L'issue de la décision. Lue par ses appelants par un `match` exhaustif sans
/// bras par défaut : la variante de 86-4a fait rougir leur compilation.
#[derive(Debug, Clone)]
pub enum DecisionDiminution {
    /// Écrire la version codée, jugée par les contrôles et le gel (étape 4).
    Coder(Vec<NewJournalEntryLine>),
    /// Repli signalé : l'écriture actuelle, et cet avertissement.
    ReplierSignale(Value),
    /// Repli sans avertissement (date non assujettie ; vente non codée hors de
    /// la méthode effective).
    ReplierSansAvertissement,
}

/// Le jugement de l'étape 4 sur un refus des contrôles de l'Epic 81 : un refus
/// de rang 2 à 8 (rang 6 bis compris) est un code devenu inutilisable depuis la
/// vente → repli ; un refus de rang 1 (code inconnu : la clé étrangère de la
/// vente l'exclut), 9 ou 10 est un défaut de construction de la version codée →
/// `None` (l'appelant rend un [`DbError::Invariant`]). `match` exhaustif.
pub fn refus_repliable(code: CodeRefusTva) -> bool {
    match code {
        CodeRefusTva::CodeInactive
        | CodeRefusTva::NotRegistered
        | CodeRefusTva::NotValidForMethod
        | CodeRefusTva::TaxLineNotAllowed
        | CodeRefusTva::TaxLineNotOnVatAccount
        | CodeRefusTva::TaxLineJurisdictionMismatch
        | CodeRefusTva::BaseLineOnVatAccount
        | CodeRefusTva::SaleCodeOnExpenseDebit => true,
        CodeRefusTva::CodeNotFound
        | CodeRefusTva::GroupMixedCodes
        | CodeRefusTva::TaxLineWithoutBase => false,
    }
}

/// **Le jugement du gel** de la version codée (AC-1, « le gel n'est jamais
/// contourné par le repli ») : la période de TVA déposée de l'Epic 84
/// (`VAT_PERIOD_FILED`), lue verrouillante comme l'étape 1-tva de
/// `journal_entries::create_in_tx`, sur l'état de la version codée — sa date,
/// ses comptes, la présence d'un code. **Séparé des contrôles** : l'étape 4 les
/// appelle puis lui ; l'étape 0 de 86-4a (cas (b)) l'appelle seul.
///
/// Écart à la fiche (C-5-16) : la fonction reçoit la **version codée**
/// (`lignes`), non les lignes de la vente — pour un solde, la version codée
/// n'est pas le miroir de la vente ; pour l'avoir, elle l'est.
pub async fn juger_gel_version_codee(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    lignes: &[NewJournalEntryLine],
) -> Result<(), DbError> {
    let comptes: Vec<i64> = lignes.iter().map(|l| l.account_id).collect();
    let codee = lignes.iter().any(|l| l.vat.is_some());
    super::journal_entries::refuser_si_periode_tva_deposee(
        tx,
        company_id,
        date,
        &comptes,
        codee,
        Lecture::Verrouillante,
    )
    .await
}

/// **La** décision de codage d'une diminution (AC-1), à la date `date` de
/// l'avoir ou du solde, **à la position de l'étape 4** (après les verrous du
/// flux, juste avant `create_in_tx` : ordre « exercice, comptes, puis
/// `vat_returns` en partagé », C-0-13).
///
/// - `etapes` : la suite des étapes 1 à 3 ([`ETAPES`] en production) ; la
///   première qui conclut arrête la suite (une issue anticipée n'évalue aucune
///   étape suivante, ni l'étape 4) ;
/// - `version_codee` : construit la version codée (miroir de la vente pour
///   l'avoir, lignes de TVA à base déclarée pour le solde) — appelée seulement
///   si l'étape 4 est atteinte, ou si une issue demande le jugement du gel ; son
///   erreur (recoupement de la vente, `SALE_VAT_NOT_FOUND`) remonte telle quelle.
///
/// Étape 4 : d'abord les codes de la version codée (Story 85-8a1, AC-1) — si
/// l'un est un code d'achat ou d'acquisition ([`est_code_d_achat`], lu par le
/// genre, sur le code et jamais sur le compte), le gel est jugé puis la
/// diminution se replie, signalée `purchase_code_on_sale` (C-8a1-11 : ce repli
/// ne contourne jamais `VAT_PERIOD_FILED`) ; sinon les contrôles de l'Epic 81
/// sur la version codée (sans écrire), puis le gel ([`juger_gel_version_codee`])
/// ; un refus de rang 2 à 8 → repli `code_unusable` ; un refus de rang 1, 9 ou
/// 10 → [`DbError::Invariant`].
pub async fn decider_codage_diminution<F>(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    ctx: &ContexteDecision<'_>,
    etapes: &[Etape],
    version_codee: F,
) -> Result<DecisionDiminution, DbError>
where
    F: FnOnce() -> Result<Vec<NewJournalEntryLine>, DbError>,
{
    for etape in etapes {
        match etape(ctx) {
            Suite::Continuer => {}
            Suite::Replier {
                avertissement,
                juger_le_gel,
            } => {
                if juger_le_gel {
                    let lignes = version_codee()?;
                    juger_gel_version_codee(tx, company_id, date, &lignes).await?;
                }
                return Ok(match avertissement {
                    Some(a) => DecisionDiminution::ReplierSignale(a),
                    None => DecisionDiminution::ReplierSansAvertissement,
                });
            }
        }
    }
    // Étape 4 : codes d'achat (85-8a1), contrôles, puis gel.
    let lignes = version_codee()?;
    if porte_un_code_d_achat(tx, company_id, &lignes).await? {
        juger_gel_version_codee(tx, company_id, date, &lignes).await?;
        return Ok(DecisionDiminution::ReplierSignale(
            avertissement_code_d_achat(),
        ));
    }
    let refus = controler_sans_ecrire(tx, company_id, date, &lignes).await?;
    juger_gel_version_codee(tx, company_id, date, &lignes).await?;
    match refus {
        None => Ok(DecisionDiminution::Coder(lignes)),
        Some(code) => Ok(DecisionDiminution::ReplierSignale(
            avertissement_code_inutilisable(code),
        )),
    }
}

/// Story 85-8a1 (AC-1) — `true` si une ligne de `lines` porte un code d'achat
/// ou d'acquisition de la société, lu par
/// [`super::vat_lines::code_lu_de_la_societe`] dans la transaction de
/// l'appelant (un code inconnu ne replie pas : le rang 1 le refusera).
async fn porte_un_code_d_achat(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    lignes: &[NewJournalEntryLine],
) -> Result<bool, DbError> {
    let mut ids: Vec<i64> = lignes
        .iter()
        .filter_map(|l| l.vat.as_ref().map(|v| v.code_id))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    for id in ids {
        if let Some(c) = super::vat_lines::code_lu_de_la_societe(tx, company_id, id).await?
            && est_code_d_achat(&c)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Les contrôles de fond de l'Epic 81 sur `lignes`, sans écrire : `None` si
/// rien n'est refusé (avertissements jetés : base × taux, C-5-8 ; et
/// `VAT_PURCHASE_CODE_ON_REVENUE`, que la version codée ne peut porter — un
/// code d'achat l'a repliée avant, Story 85-8a1, AC-9), le code d'un
/// refus repliable, ou [`DbError::Invariant`] pour un défaut de construction.
/// Sans ligne codée, rien n'est lu.
async fn controler_sans_ecrire(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    lignes: &[NewJournalEntryLine],
) -> Result<Option<CodeRefusTva>, DbError> {
    if !lignes.iter().any(|l| l.vat.is_some()) {
        return Ok(None);
    }
    let mut ids: Vec<i64> = lignes.iter().map(|l| l.account_id).collect();
    ids.sort_unstable();
    ids.dedup();
    let comptes: super::vat_lines::RolesEtTypes =
        super::accounts::roles_types_by_ids(tx, company_id, &ids, Lecture::Verrouillante)
            .await?
            .into_iter()
            .map(|(id, role, typ)| (id, (role, typ)))
            .collect();
    match super::vat_lines::controler_lignes(
        tx,
        company_id,
        date,
        lignes,
        &comptes,
        &HashSet::new(),
    )
    .await
    {
        Ok(_avertissements_base_par_taux) => Ok(None),
        Err(DbError::VatLineRefused(r)) if refus_repliable(r.code) => Ok(Some(r.code)),
        Err(DbError::VatLineRefused(r)) => Err(DbError::Invariant(format!(
            "diminution codée : version codée refusée au rang de construction ({})",
            r.code.as_str()
        ))),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use kesh_core::accounting::vat_codes::VatMethod;
    use kesh_core::accounting::vat_lines::{LineVat, VatLineRole};
    use kesh_core::accounting::vat_settings::{
        Inscription, MotifNonAssujetti, ReglageAnnee, VatConsideration, VatPeriodicity,
    };
    use rust_decimal_macros::dec;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    fn assujetti(method: VatMethod, consideration: VatConsideration) -> StatutTva {
        StatutTva::Assujetti {
            inscription: Inscription {
                id: None,
                du: d(2024, 1, 1),
                au: None,
            },
            reglage: ReglageAnnee {
                year: 2026,
                method,
                periodicity: VatPeriodicity::Quarterly,
                consideration,
                received_authorized_on: None,
                afc_reference: None,
                prices_include_vat: false,
                round_payable_to_5ct: false,
            },
        }
    }

    fn ligne(code: Option<i64>) -> SaleEntryLine {
        SaleEntryLine {
            account_id: 1,
            debit: dec!(0),
            credit: dec!(100),
            vat: code.map(|c| LineVat {
                code_id: c,
                role: VatLineRole::Base,
                group: 1,
                base_amount: None,
            }),
        }
    }

    fn suite(lignes: &[SaleEntryLine], document_code: bool, statut: &StatutTva) -> Option<Suite> {
        let ctx = ContexteDecision {
            lignes_vente: lignes,
            document_code,
            statut,
        };
        ETAPES
            .iter()
            .map(|e| e(&ctx))
            .find(|s| *s != Suite::Continuer)
    }

    fn raison(s: &Option<Suite>) -> Option<String> {
        match s {
            Some(Suite::Replier {
                avertissement: Some(a),
                ..
            }) => Some(a["details"]["reason"].as_str().unwrap().to_string()),
            _ => None,
        }
    }

    #[test]
    fn le_predicat_lit_la_presence_d_un_attribut() {
        assert!(!ecriture_de_vente_codee(&[ligne(None), ligne(None)]));
        // Une seule base codée (exportation) suffit : M4.
        assert!(ecriture_de_vente_codee(&[ligne(None), ligne(Some(5))]));
    }

    #[test]
    fn etape_1_vente_non_codee_signalee_seulement_en_effective() {
        let eff = assujetti(VatMethod::Effective, VatConsideration::Agreed);
        let s = suite(&[ligne(None)], true, &eff);
        assert_eq!(raison(&s).as_deref(), Some("origin_not_coded"));
        // Reçu en méthode effective : signalé aussi (l'accesseur de 85-4a).
        let recu = assujetti(VatMethod::Effective, VatConsideration::Received);
        assert_eq!(
            raison(&suite(&[ligne(None)], true, &recu)).as_deref(),
            Some("origin_not_coded")
        );
        // TDFN, forfait, non assujetti : repli sans avertissement.
        for statut in [
            assujetti(VatMethod::NetTaxRate, VatConsideration::Agreed),
            assujetti(VatMethod::FlatRate, VatConsideration::Agreed),
            StatutTva::NonAssujetti {
                motif: MotifNonAssujetti::HorsInscription,
            },
        ] {
            assert_eq!(
                suite(&[ligne(None)], true, &statut),
                Some(Suite::Replier {
                    avertissement: None,
                    juger_le_gel: false
                }),
                "{statut:?}"
            );
        }
        // Document non codé (solde) sur une écriture codée : étape 1 aussi.
        assert_eq!(
            raison(&suite(&[ligne(Some(9))], false, &eff)).as_deref(),
            Some("origin_not_coded")
        );
    }

    #[test]
    fn etapes_2_et_3_lisent_le_verdict() {
        let codee = [ligne(Some(9))];
        assert_eq!(
            suite(
                &codee,
                true,
                &assujetti(VatMethod::Effective, VatConsideration::Agreed)
            ),
            None,
            "année servie : étape 4"
        );
        for (statut, attendu) in [
            (
                assujetti(VatMethod::NetTaxRate, VatConsideration::Agreed),
                "net_tax_rate",
            ),
            (
                assujetti(VatMethod::FlatRate, VatConsideration::Agreed),
                "flat_rate",
            ),
            (
                assujetti(VatMethod::Effective, VatConsideration::Received),
                "received",
            ),
        ] {
            assert_eq!(
                raison(&suite(&codee, true, &statut)).as_deref(),
                Some(attendu)
            );
        }
        let non = StatutTva::NonAssujetti {
            motif: MotifNonAssujetti::HorsInscription,
        };
        assert_eq!(
            suite(&codee, true, &non),
            Some(Suite::Replier {
                avertissement: None,
                juger_le_gel: false
            })
        );
    }

    #[test]
    fn rangs_repliables_et_rangs_de_construction() {
        assert!(refus_repliable(CodeRefusTva::CodeInactive));
        assert!(refus_repliable(CodeRefusTva::SaleCodeOnExpenseDebit));
        assert!(refus_repliable(CodeRefusTva::TaxLineJurisdictionMismatch));
        assert!(!refus_repliable(CodeRefusTva::CodeNotFound));
        assert!(!refus_repliable(CodeRefusTva::GroupMixedCodes));
        assert!(!refus_repliable(CodeRefusTva::TaxLineWithoutBase));
    }

    #[test]
    fn les_avertissements_ont_la_forme_d_un_avertissement_de_document() {
        assert_eq!(
            avertissement_code_inutilisable(CodeRefusTva::CodeInactive),
            json!({ "code": "VAT_DOCUMENT_NOT_CODED",
                "details": { "reason": "code_unusable", "refusal": "VAT_CODE_INACTIVE" } })
        );
        assert_eq!(
            avertissement_part_sans_tva(&[3, 5]),
            json!({ "code": "VAT_DOCUMENT_NOT_CODED",
                "details": { "reason": "untaxed_part", "codeIds": [3, 5] } })
        );
        assert_eq!(
            avertissement_annee_non_servie(RaisonNonServi::FlatRate),
            json!({ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason": "flat_rate" } })
        );
    }
}
