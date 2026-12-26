//! Le **codage TVA du solde** d'une facture client — escompte accordé, perte sur
//! débiteur (correctif #2167).
//!
//! Un solde qui corrige la TVA (`SettlementWriteOffNature::corrects_vat`) débite
//! la TVA due au prorata des taux de la facture
//! ([`kesh_core::accounting::vat::write_off_vat_shares`]). Jusqu'à la 0.27.0, ces
//! lignes étaient toutes **sans code** : le décompte tiré du grand livre ne les
//! comptait qu'une fois recodées à la main. Ce module décide, à la date du solde,
//! d'écrire la **version codée** — chaque ligne de TVA due d'une part reprend le
//! code et le rôle de la ligne de TVA de l'écriture de vente **de son taux**,
//! groupe = rang de la part, base déclarée = base de la part — ou le **repli**,
//! l'écriture de la 0.27.0 :
//!
//! - (a) l'écriture de vente est **codée taux par taux** ([`apparier`]) — sinon
//!   repli `origine_non_codee` ;
//! - (b) les contrôles de fond de l'Epic 81 ne refusent pas la version codée
//!   ([`super::vat_lines::controler_lignes`]) — un refus de rang 2 à 8 replie
//!   ([`refus_repliable`]), un refus de rang 1, 9 ou 10 est un défaut de
//!   construction ([`DbError::Invariant`]) ;
//! - (c) la date du solde n'est pas dans une période de TVA déposée et non
//!   rouverte ([`super::journal_entries::refuser_si_periode_tva_deposee`]) —
//!   sinon repli `periode_deposee`.
//!
//! Le repli n'est **jamais** un refus : le contrat de `POST …/write-off` ne
//! change pas. Il est tracé (`tracing::info!`), sans contrat.
//!
//! **Verrous** : aucun verrou exclusif. Les codes se lisent sans verrou
//! ([`super::vat_codes::find_by_id_for_company`]) ; les comptes de l'écriture,
//! puis `vat_returns`, en partagé ([`Lecture::Verrouillante`]) — l'ordre
//! « exercice, comptes, puis `vat_returns` » de `journal_entries::create_in_tx`,
//! que l'appelant suit en décidant après le verrou de l'exercice.

use std::collections::{BTreeMap, HashSet};

use chrono::NaiveDate;
use kesh_core::accounting::vat::VatRateShare;
use kesh_core::accounting::vat_codes::VatCodeKind;
use kesh_core::accounting::vat_lines::CodeRefusTva;
use rust_decimal::Decimal;
use sqlx::{MySql, Transaction};

use super::invoice_settlements::PartDeSolde;
use super::journal_entries::Lecture;
use crate::entities::{LineVat, NewJournalEntryLine, VatLineRole};
use crate::errors::{DbError, map_db_error};

/// Une ligne de TVA de l'écriture de vente (rôle `tax` ou `tax_deferred`), avec
/// ce que l'appariement lit de son code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneTvaDeVente {
    /// Débit de la ligne.
    pub debit: Decimal,
    /// Crédit de la ligne.
    pub credit: Decimal,
    /// Le code TVA de la ligne (`vat_code_id`).
    pub code_id: i64,
    /// Le rôle lu (`None` : rôle illisible).
    pub role: Option<VatLineRole>,
    /// Le genre du code (`None` : code introuvable dans la société, ou genre
    /// illisible).
    pub genre: Option<VatCodeKind>,
    /// Le code est de juridiction suisse (`CH`).
    pub suisse: bool,
}

/// Le code et le rôle de la ligne de TVA de la vente, **par taux** (taux
/// normalisés à deux décimales, comme
/// [`kesh_core::accounting::vat::vat_breakdown_by_rate`]).
pub type CodesDesTaux = BTreeMap<Decimal, (i64, VatLineRole)>;

/// Les **taux attendus** de la facture viennent de
/// [`kesh_core::accounting::pied::Pied::tva_attendue_par_taux`] (taux > 0, TVA >
/// 0, par taux croissant), seule agrégation de ce fait (Story 85-3, C-1-8) —
/// exactement la suite des lignes de TVA due que le générateur de l'écriture de
/// vente écrit. Ce module n'en tient aucune seconde (revue d'intégration de la
/// reprise de la 0.28.0, L2).
///
/// **L'appariement** des taux attendus aux lignes de TVA de l'écriture de vente
/// (prédicat « écriture de vente codée taux par taux », C-2167-4) : par **rang
/// et montant exact**, jamais par le taux du code — le générateur écrit une
/// ligne par taux, par taux croissant, et le recodage (geste « attributs de
/// ligne », lot de l'Epic 82) ne déplace rien.
///
/// Rend la table taux → (code, rôle) si, et seulement si, les lignes sont **au
/// nombre** des taux attendus, et que la i-ème est au crédit seul, de crédit
/// égal **au centime près exactement** à la TVA du i-ème taux, de rôle `tax`
/// (un rôle différé, illisible ou autre est refusé), et que son code est un
/// code de **vente** de juridiction **suisse**. Sinon `None` (repli). Une
/// facture sans taux attendu et une vente sans ligne de TVA s'apparient à une
/// table vide.
pub fn apparier(
    attendus: &[(Decimal, Decimal)],
    lignes: &[LigneTvaDeVente],
) -> Option<CodesDesTaux> {
    if attendus.len() != lignes.len() {
        return None;
    }
    let mut table = CodesDesTaux::new();
    for ((rate, vat), l) in attendus.iter().zip(lignes) {
        let role = l.role.filter(|r| *r == VatLineRole::Tax)?;
        if !l.debit.is_zero() || l.credit != *vat {
            return None;
        }
        if l.genre != Some(VatCodeKind::Sale) || !l.suisse {
            return None;
        }
        table.insert(rate.round_dp(2), (l.code_id, role));
    }
    Some(table)
}

/// Les attributs TVA de chaque part du solde, dans l'ordre des parts : code et
/// rôle de la ligne de TVA de la vente **de son taux** (cherchés dans `table`
/// par `rate_percent`, jamais par le rang : les parts vont par taux
/// décroissant et omettent un taux dont la TVA s'arrondit à zéro), groupe = rang
/// de la part (1, 2…, C-2167-2), base déclarée = `base_ht` de la part.
///
/// Une part dont le taux manque à la table, ou dont la base n'est pas
/// strictement positive, est un [`DbError::Invariant`] (inatteignable : chaque
/// part vient d'un taux attendu, et sa base dépasse sa TVA).
pub fn attributs_des_parts(
    shares: &[VatRateShare],
    table: &CodesDesTaux,
) -> Result<Vec<LineVat>, DbError> {
    shares
        .iter()
        .enumerate()
        .map(|(i, part)| {
            let (code_id, role) = table.get(&part.rate_percent.round_dp(2)).ok_or_else(|| {
                DbError::Invariant(format!(
                    "solde codé : aucun code pour le taux {}",
                    part.rate_percent
                ))
            })?;
            if part.base_ht <= Decimal::ZERO {
                return Err(DbError::Invariant(format!(
                    "solde codé : base de la part au taux {} non positive ({})",
                    part.rate_percent, part.base_ht
                )));
            }
            let group = i16::try_from(i + 1)
                .map_err(|_| DbError::Invariant("solde codé : trop de parts".into()))?;
            Ok(LineVat {
                code_id: *code_id,
                role: *role,
                group,
                base_amount: Some(part.base_ht),
                activity_id: None,
            })
        })
        .collect()
}

/// Les parts du repli portant les attributs TVA de [`attributs_des_parts`], une
/// à une et dans l'ordre (la version codée du repli, #2167) : comptes, montants
/// et ordre inchangés. Des attributs d'une autre longueur que les parts sont un
/// [`DbError::Invariant`] (défaut de construction).
///
/// Chaque part reçoit aussi le code de la vente dans sa ventilation
/// (`VatRateShare::vat_code_id`) : la version recodée d'un document non codé
/// dont l'écriture de vente a été recodée (fusion de la release 0.29.0, qui
/// tenait une seconde copie de cette fonction dans `invoice_settlements_write` ;
/// une seule depuis la reprise de la v0.29.0 dans l'Epic 87).
pub fn parts_avec_attributs(
    parts: &[PartDeSolde],
    attrs: &[LineVat],
) -> Result<Vec<PartDeSolde>, DbError> {
    if attrs.len() != parts.len() {
        return Err(DbError::Invariant(format!(
            "solde : {} attributs TVA pour {} parts",
            attrs.len(),
            parts.len()
        )));
    }
    Ok(parts
        .iter()
        .zip(attrs)
        .map(|(p, a)| {
            let mut p = p.clone();
            p.share.vat_code_id = Some(a.code_id);
            p.vat = Some(a.clone());
            p
        })
        .collect())
}

/// **Le juge des refus** des contrôles de l'Epic 81 sur la version codée : un
/// refus de rang 2 à 8 (rang 6 bis compris) dit un code devenu inutilisable
/// depuis la vente → `true` (repli) ; un refus de rang 1 (code inconnu), 9
/// (groupe mixte) ou 10 (ligne de TVA sans base) est un défaut de construction
/// de la version codée → `false` (l'appelant rend un [`DbError::Invariant`]).
/// `match` exhaustif, sans bras `_` : une variante neuve ne compile pas sans
/// être classée.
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
        | CodeRefusTva::TaxLineWithoutBase
        // Story 86-3b : un document ne pose jamais d'activité ; refus non repliable.
        | CodeRefusTva::LineActivityNotAllowed
        | CodeRefusTva::ActivityNotFound => false,
    }
}

/// Les lignes de TVA (`tax`, `tax_deferred`) de l'écriture de vente
/// `sale_entry_id`, scopée par `company_id`, dans l'ordre `line_order`, avec le
/// genre et la juridiction de leur code (lus sans verrou : une écriture de
/// vente ne se modifie plus que par ses attributs, et ce qui compte est l'état
/// lu par les contrôles qui suivent).
async fn lignes_de_tva_de_vente(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    sale_entry_id: i64,
) -> Result<Vec<LigneTvaDeVente>, DbError> {
    let brutes: Vec<(Decimal, Decimal, i64, String)> = sqlx::query_as(
        "SELECT jel.debit, jel.credit, jel.vat_code_id, jel.vat_role \
         FROM journal_entry_lines jel JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE jel.entry_id = ? AND je.company_id = ? \
           AND jel.vat_code_id IS NOT NULL AND jel.vat_role IN ('tax', 'tax_deferred') \
         ORDER BY jel.line_order",
    )
    .bind(sale_entry_id)
    .bind(company_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let mut lignes = Vec::with_capacity(brutes.len());
    for (debit, credit, code_id, role) in brutes {
        let code = super::vat_codes::find_by_id_for_company(tx, company_id, code_id).await?;
        lignes.push(LigneTvaDeVente {
            debit,
            credit,
            code_id,
            role: role.parse().ok(),
            genre: code.as_ref().and_then(|c| c.kind()),
            suisse: code
                .as_ref()
                .and_then(|c| c.juridiction())
                .is_some_and(|j| j.est_suisse()),
        });
    }
    Ok(lignes)
}

/// Les contrôles de fond de l'Epic 81 sur `lignes`, sans écrire, à `date` :
/// `None` si rien n'est refusé (avertissements base × taux ignorés), le code
/// d'un refus repliable, [`DbError::Invariant`] pour un refus de construction ;
/// toute autre erreur remonte. Rôles et types des comptes lus en partagé.
async fn controler_sans_ecrire(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    lignes: &[NewJournalEntryLine],
) -> Result<Option<CodeRefusTva>, DbError> {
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
            "solde codé : version codée refusée au rang de construction ({})",
            r.code.as_str()
        ))),
        Err(e) => Err(e),
    }
}

/// Trace un repli (sans contrat).
fn tracer_repli(company_id: i64, invoice_id: i64, motif: &str) {
    tracing::info!(
        company_id,
        invoice_id,
        motif,
        "solde d'une facture : écriture non codée (repli)"
    );
}

/// **La décision** d'AC-1, dans la transaction du solde, après les verrous du
/// flux (comptes, TVA due, exercice) et avant `journal_entries::create_in_tx` :
/// rend les attributs TVA des parts (la version codée) ou `None` (le repli,
/// tracé). `attendus` : la TVA du pied de la facture par taux (taux croissants,
/// sans taux ni TVA nuls), telle que l'appelant la tient de la ventilation du
/// pied ; `shares` : les parts du solde, non vides ; `version_codee` construit
/// les lignes de l'écriture avec les attributs (les parts du repli,
/// [`super::invoice_settlements::PartDeSolde`], portant ces attributs par
/// [`parts_avec_attributs`], écrites par
/// `invoice_settlements::write_off_journal_lines`). Les appelants décident avant
/// (année servie, document non codé dont la vente est recodée) ; cette fonction
/// ne juge que l'appariement, les contrôles de fond et le gel.
///
/// Ordre : (a) appariement, (b) contrôles de fond, (c) gel de la période de TVA.
/// Le gel est **lu**, jamais opposé : `VAT_PERIOD_FILED` replie (AC-5).
#[allow(clippy::too_many_arguments)]
pub(crate) async fn decider_codage_du_solde<F>(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    invoice_id: i64,
    sale_entry_id: i64,
    settled_on: NaiveDate,
    attendus: &[(Decimal, Decimal)],
    shares: &[VatRateShare],
    version_codee: F,
) -> Result<Option<Vec<LineVat>>, DbError>
where
    F: FnOnce(&[LineVat]) -> Result<Vec<NewJournalEntryLine>, DbError>,
{
    // (a) L'écriture de vente, codée taux par taux.
    let lignes_vente = lignes_de_tva_de_vente(tx, company_id, sale_entry_id).await?;
    let Some(table) = apparier(attendus, &lignes_vente) else {
        tracer_repli(company_id, invoice_id, "origine_non_codee");
        return Ok(None);
    };
    let attributs = attributs_des_parts(shares, &table)?;
    let lignes = version_codee(&attributs)?;
    // (b) Les contrôles de fond, à la date du solde.
    if let Some(code) = controler_sans_ecrire(tx, company_id, settled_on, &lignes).await? {
        tracer_repli(company_id, invoice_id, code.as_str());
        return Ok(None);
    }
    // (c) Le gel de la période de TVA, lu sans s'appuyer sur le refus.
    let comptes: Vec<i64> = lignes.iter().map(|l| l.account_id).collect();
    match super::journal_entries::refuser_si_periode_tva_deposee(
        tx,
        company_id,
        settled_on,
        &comptes,
        true,
        Lecture::Verrouillante,
    )
    .await
    {
        Ok(()) => Ok(Some(attributs)),
        Err(DbError::VatPeriodFiled { .. }) => {
            tracer_repli(company_id, invoice_id, "periode_deposee");
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::invoice_settlements::write_off_journal_lines;
    use rust_decimal_macros::dec;

    /// Une ligne de TVA de vente : crédit `credit`, code `code_id` de vente
    /// suisse, rôle `tax`.
    fn ligne(code_id: i64, credit: Decimal) -> LigneTvaDeVente {
        LigneTvaDeVente {
            debit: Decimal::ZERO,
            credit,
            code_id,
            role: Some(VatLineRole::Tax),
            genre: Some(VatCodeKind::Sale),
            suisse: true,
        }
    }

    /// Deux taux attendus, normal et réduit (taux croissant).
    fn deux_taux() -> Vec<(Decimal, Decimal)> {
        vec![(dec!(2.60), dec!(13.00)), (dec!(8.10), dec!(81.00))]
    }

    fn part(rate: Decimal, base: Decimal, vat: Decimal) -> VatRateShare {
        VatRateShare {
            rate_percent: rate,
            base_ht: base,
            vat_amount: vat,
            vat_code_id: None,
        }
    }

    /// U1 — l'appariement, cas par cas.
    #[test]
    fn appariement_par_rang_et_montant_exact() {
        let attendus = deux_taux();
        // Nominal : la table est rendue par taux, le code d'un taux est celui
        // de sa ligne.
        let table = apparier(&attendus, &[ligne(11, dec!(13)), ligne(22, dec!(81.00))])
            .expect("codée taux par taux");
        assert_eq!(
            table,
            BTreeMap::from([
                (dec!(2.60), (11, VatLineRole::Tax)),
                (dec!(8.10), (22, VatLineRole::Tax)),
            ])
        );
        // Aucune ligne `tax` (vente non recodée).
        assert_eq!(apparier(&attendus, &[]), None);
        // Une de trop, une de moins (recodage partiel).
        assert_eq!(
            apparier(
                &attendus,
                &[
                    ligne(11, dec!(13)),
                    ligne(22, dec!(81)),
                    ligne(33, dec!(0.5))
                ]
            ),
            None
        );
        assert_eq!(apparier(&attendus, &[ligne(11, dec!(13))]), None);
        assert_eq!(apparier(&attendus, &[ligne(22, dec!(81))]), None);
        // Montant à un centime près.
        assert_eq!(
            apparier(&attendus, &[ligne(11, dec!(13.01)), ligne(22, dec!(81))]),
            None
        );
        assert_eq!(
            apparier(&attendus, &[ligne(11, dec!(13)), ligne(22, dec!(80.99))]),
            None
        );
        // Ligne `tax` au débit (même si le crédit coïncide).
        let mut au_debit = ligne(22, dec!(81));
        au_debit.debit = dec!(81);
        assert_eq!(apparier(&attendus, &[ligne(11, dec!(13)), au_debit]), None);
        // Rôle différé, rôle illisible.
        let mut differe = ligne(22, dec!(81));
        differe.role = Some(VatLineRole::TaxDeferred);
        assert_eq!(apparier(&attendus, &[ligne(11, dec!(13)), differe]), None);
        let mut illisible = ligne(22, dec!(81));
        illisible.role = None;
        assert_eq!(apparier(&attendus, &[ligne(11, dec!(13)), illisible]), None);
        // Ordre inversé des deux taux : refusé (montants permutés).
        assert_eq!(
            apparier(&attendus, &[ligne(22, dec!(81)), ligne(11, dec!(13))]),
            None
        );
        // Facture sans taux > 0 : rien à apparier, table vide.
        assert_eq!(apparier(&[], &[]), Some(CodesDesTaux::new()));
        // Code d'achat, de correction, d'acquisition, hors champ, introuvable, étranger.
        for genre in [
            Some(VatCodeKind::Purchase),
            Some(VatCodeKind::Correction),
            Some(VatCodeKind::Acquisition),
            Some(VatCodeKind::Outside),
            None,
        ] {
            let mut l = ligne(22, dec!(81));
            l.genre = genre;
            assert_eq!(
                apparier(&attendus, &[ligne(11, dec!(13)), l]),
                None,
                "{genre:?}"
            );
        }
        let mut etranger = ligne(22, dec!(81));
        etranger.suisse = false;
        assert_eq!(apparier(&attendus, &[ligne(11, dec!(13)), etranger]), None);
    }

    /// U1 (fin) — le code d'une part est celui de **son taux**, quel que soit
    /// l'ordre des parts (décroissant) et même si une part manque.
    #[test]
    fn le_code_d_une_part_est_celui_de_son_taux() {
        let table = apparier(&deux_taux(), &[ligne(11, dec!(13)), ligne(22, dec!(81))]).unwrap();
        let parts = [
            part(dec!(8.10), dec!(9.26), dec!(0.75)),
            part(dec!(2.60), dec!(4.63), dec!(0.12)),
        ];
        let attrs = attributs_des_parts(&parts, &table).unwrap();
        assert_eq!(
            attrs,
            vec![
                LineVat {
                    code_id: 22,
                    role: VatLineRole::Tax,
                    group: 1,
                    base_amount: Some(dec!(9.26)),
                    activity_id: None,
                },
                LineVat {
                    code_id: 11,
                    role: VatLineRole::Tax,
                    group: 2,
                    base_amount: Some(dec!(4.63)),
                    activity_id: None,
                },
            ]
        );
        // Une seule part, au taux réduit : le code du taux réduit, groupe 1.
        let attrs =
            attributs_des_parts(&[part(dec!(2.6), dec!(1.00), dec!(0.03))], &table).unwrap();
        assert_eq!((attrs[0].code_id, attrs[0].group), (11, 1));
        // Taux absent de la table, base nulle : invariant.
        assert!(matches!(
            attributs_des_parts(&[part(dec!(3.80), dec!(1), dec!(0.04))], &table),
            Err(DbError::Invariant(_))
        ));
        assert!(matches!(
            attributs_des_parts(&[part(dec!(8.10), dec!(0), dec!(0.04))], &table),
            Err(DbError::Invariant(_))
        ));
    }

    /// U2 — la version codée du repli : chaque ligne de TVA due porte les
    /// attributs de sa part (code, rôle, groupe, base déclarée), la nature, la
    /// fraction de centime et la créance restent sans code ; comptes, montants
    /// et ordre sont ceux du repli sans attributs (branche des documents codés :
    /// les attributs voyagent sur [`PartDeSolde`], posés par
    /// [`parts_avec_attributs`]) ; des attributs d'une autre longueur que les
    /// parts sont un invariant.
    #[test]
    fn la_version_codee_ne_change_que_les_attributs_des_lignes_de_tva() {
        let (nature, creance, tva, arrondi) = (40, 11, 22, 68);
        let parts = [
            part(dec!(8.10), dec!(92.50), dec!(7.49)),
            part(dec!(2.60), dec!(46.25), dec!(1.20)),
        ];
        let attrs = [
            LineVat {
                code_id: 7,
                role: VatLineRole::Tax,
                group: 1,
                base_amount: Some(dec!(92.50)),
                activity_id: None,
            },
            LineVat {
                code_id: 5,
                role: VatLineRole::Tax,
                group: 2,
                base_amount: Some(dec!(46.25)),
                activity_id: None,
            },
        ];
        let de_solde = |vat: &[Option<LineVat>]| -> Vec<PartDeSolde> {
            parts
                .iter()
                .zip(vat)
                .map(|(p, v)| PartDeSolde {
                    share: p.clone(),
                    account_id: tva,
                    vat: v.clone(),
                })
                .collect()
        };
        // Reste exact à quatre décimales : une fraction de centime séparée.
        let amount = dec!(147.4449);
        let repli = write_off_journal_lines(
            nature,
            creance,
            Some(arrondi),
            amount,
            &de_solde(&[None, None]),
            &[],
        )
        .unwrap();
        let codee = write_off_journal_lines(
            nature,
            creance,
            Some(arrondi),
            amount,
            &parts_avec_attributs(&de_solde(&[None, None]), &attrs).unwrap(),
            &[],
        )
        .unwrap();
        // Des attributs d'une autre longueur que les parts : invariant.
        assert!(matches!(
            parts_avec_attributs(&de_solde(&[None, None]), &attrs[..1]),
            Err(DbError::Invariant(_))
        ));
        assert!(matches!(
            parts_avec_attributs(&de_solde(&[None, None])[..1], &attrs),
            Err(DbError::Invariant(_))
        ));
        assert_eq!(codee.len(), 5, "nature, centime, deux TVA, créance");
        assert!(repli.iter().all(|l| l.vat.is_none()), "repli sans code");
        for (r, c) in repli.iter().zip(&codee) {
            assert_eq!(
                (r.account_id, r.debit, r.credit),
                (c.account_id, c.debit, c.credit)
            );
        }
        assert_eq!(codee[0].account_id, nature);
        assert_eq!(codee[0].vat, None, "nature sans code");
        assert_eq!(codee[1].account_id, arrondi);
        assert_eq!(codee[1].vat, None, "fraction de centime sans code");
        assert_eq!((codee[2].account_id, codee[2].debit), (tva, dec!(7.49)));
        assert_eq!(codee[2].vat.as_ref(), Some(&attrs[0]));
        assert_eq!((codee[3].account_id, codee[3].debit), (tva, dec!(1.20)));
        assert_eq!(codee[3].vat.as_ref(), Some(&attrs[1]));
        assert_eq!(codee[4].account_id, creance);
        assert_eq!(codee[4].vat, None, "créance sans code");
        // Le code de la vente passe aussi dans la ventilation de chaque part
        // (fusion de la release 0.29.0).
        let posees = parts_avec_attributs(&de_solde(&[None, None]), &attrs).unwrap();
        assert_eq!(posees[0].share.vat_code_id, Some(7));
        assert_eq!(posees[1].share.vat_code_id, Some(5));
    }

    /// U3 — le juge des refus : une assertion par variante de `CodeRefusTva`.
    #[test]
    fn rangs_repliables_et_rangs_de_construction() {
        assert!(!refus_repliable(CodeRefusTva::CodeNotFound), "rang 1");
        assert!(refus_repliable(CodeRefusTva::CodeInactive), "rang 2");
        assert!(refus_repliable(CodeRefusTva::NotRegistered), "rang 3");
        assert!(refus_repliable(CodeRefusTva::NotValidForMethod), "rang 4");
        assert!(refus_repliable(CodeRefusTva::TaxLineNotAllowed), "rang 5");
        assert!(
            refus_repliable(CodeRefusTva::TaxLineNotOnVatAccount),
            "rang 6"
        );
        assert!(
            refus_repliable(CodeRefusTva::TaxLineJurisdictionMismatch),
            "rang 6 bis"
        );
        assert!(
            refus_repliable(CodeRefusTva::BaseLineOnVatAccount),
            "rang 7"
        );
        assert!(
            refus_repliable(CodeRefusTva::SaleCodeOnExpenseDebit),
            "rang 8"
        );
        assert!(!refus_repliable(CodeRefusTva::GroupMixedCodes), "rang 9");
        assert!(
            !refus_repliable(CodeRefusTva::TaxLineWithoutBase),
            "rang 10"
        );
    }
}
