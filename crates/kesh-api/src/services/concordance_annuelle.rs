//! La concordance annuelle de la TVA — Story 84-5 (Epic 84, TVA-4 de la
//! conception, § 4 ; art. 72 LTVA) : la comparaison, chiffre par chiffre, de
//! la dernière version déposée de chaque période de l'année au grand livre de
//! l'année entière, et le seul delta déposé en `typeOfSubmission = 3`.
//!
//! **Un seul calcul** : [`concordance_annuelle_sur`], appelé par la lecture
//! (`GET /api/v1/vat-returns/annual-reconciliation`), par la création du
//! brouillon ([`creer_concordance_in_tx`]) et par le recalcul du dépôt
//! ([`ecarts_de_la_concordance_in_tx`]) — aucun second chemin. Il lit le grand
//! livre de l'année **une fois** sur la connexion donnée (un instantané de
//! lecture pour la lecture, la transaction d'écriture sinon) ; les chiffres sont
//! les fonctions pures de `kesh_core::accounting::vat_annual`.
//!
//! Les délais de l'art. 72 LTVA et les notices se calculent à part
//! ([`notices_de_la_concordance`]) : un signal, jamais un refus. Aucun nom de
//! code du jeu suisse ; aucune horloge lue ici (la date du jour et l'horloge
//! sont des arguments).

use std::collections::BTreeSet;

use chrono::NaiveDate;
use kesh_core::accounting::vat_annual::{
    BaseDePeriode, Blocage, BrouillonOrphelin, DelaiDeCorrection, ExerciceResume, FaitsDesNotices,
    PeriodeRouverte, Preparation, VersionResume, chiffres_compares, delais_de_correction,
    delta_declare_de_la_periode, ecart_de_ventilation, entree_de_la_periode, est_sans_difference,
    instantane_de_la_concordance, lignes_du_delta, modifiee_depuis_la_concordance, notices,
    periode_de_l_annee, periodes_requises, preparation, somme_des_instantanes,
};
use kesh_core::accounting::vat_form::{
    CHIFFRE_DIVERS, CodeDuFormulaire, EntreeFormulaire, FormulaireTva, est_provisoire,
    motif_d_indisponibilite, periodes_de_l_annee, variante_simple,
};
use kesh_core::accounting::vat_returns::{
    EnteteFige, InstantaneDecompte, LigneInstantanee, VatReturnKind, VatReturnStatus,
    delta_entre_instantanes, instantane_du_formulaire,
};
use kesh_core::accounting::vat_settings::{ReglageAnnee, VatPeriodicity};
use kesh_core::horloge::Horloge;
use kesh_db::entities::FiscalYearStatus;
use kesh_db::entities::vat_return::VatReturnRecord;
use kesh_db::errors::map_db_error;
use kesh_db::repositories::{bank_accounts, vat_returns, vat_settings};
use kesh_db::snapshot::ReadSnapshot;
use rust_decimal::Decimal;
use sqlx::{MySql, MySqlConnection, Transaction};

use crate::errors::AppError;
use crate::services::acces::ContexteAcces;
use crate::services::depots_tva::{
    EXIGENCE_DEPOSER, EXIGENCE_LIRE_DEPOT, Ecarts, EnteteActuel, Notice, VatReturnResume,
    enregistrer_brouillon_in_tx, entete_fige_de_la_societe, nom_de_la_societe, notice,
    statut_de_la_periode,
};
use crate::services::formulaire_tva::{
    entree_de_la_periode_sur, formulaire_qualifie, numero_tva_a_la_date, refus_du_motif,
    reglage_et_inscriptions,
};
use crate::services::poignees::Lecture;
use crate::services::rapports::EXIGENCES_FORMULAIRE_TVA;
use crate::services::vat_xml::texte_du_280;

/// Le libellé de la période d'une concordance dans les refus du formulaire.
const PERIODE_DU_REFUS: &str = "0";

/// Une période de l'année, comparée.
#[derive(Debug, Clone)]
pub struct PeriodeComparee {
    pub periode: kesh_core::accounting::vat_form::PeriodeCalendaire,
    pub requise: bool,
    /// La version de base (dernière version déposée), si la période en a une.
    pub base: Option<VatReturnRecord>,
    /// L'instantané du grand livre de la période (F_p).
    pub grand_livre: InstantaneDecompte,
}

/// Le résultat du calcul de la concordance ([`concordance_annuelle_sur`]).
#[derive(Debug, Clone)]
pub struct ConcordanceCalculee {
    pub reglage: ReglageAnnee,
    /// Le formulaire du grand livre de l'année (F_Y), lignes comprises.
    pub formulaire_annee: FormulaireTva,
    /// Les codes des lignes de l'année.
    pub codes: std::collections::HashMap<i64, CodeDuFormulaire>,
    /// F_Y converti en instantané.
    pub annee: InstantaneDecompte,
    /// Les versions de l'année (toutes périodes, concordance comprise).
    pub versions: Vec<VatReturnRecord>,
    /// Chaque période de la périodicité, requise ou non.
    pub periodes: Vec<PeriodeComparee>,
    pub bases: Vec<BaseDePeriode>,
    pub preparation: Preparation,
    /// Le delta D, instantané de la concordance (en-tête provisoire).
    pub instantane: InstantaneDecompte,
    /// Les lignes du delta, signées.
    pub lignes: Vec<LigneInstantanee>,
    pub ecart_de_ventilation: Vec<u16>,
    pub sans_difference: bool,
}

/// L'en-tête provisoire d'un instantané calculé (remplacé à la création par
/// `entete_fige_de_la_societe`, comparé à part au dépôt).
fn entete_provisoire() -> EnteteFige {
    EnteteFige {
        uid: String::new(),
        organisation_name: String::new(),
        generation_time: 0,
        product_version: String::new(),
        text280: None,
    }
}

fn instantane_de(
    f: &FormulaireTva,
    codes: &std::collections::HashMap<i64, CodeDuFormulaire>,
) -> Result<(InstantaneDecompte, Vec<LigneInstantanee>), AppError> {
    instantane_du_formulaire(f, codes, entete_provisoire())
        .map_err(|e| AppError::Internal(format!("instantané de la concordance : {e}")))
}

fn resume(v: &VatReturnRecord) -> Result<VersionResume, AppError> {
    Ok(VersionResume {
        id: v.id,
        period: u32::try_from(v.period).map_err(|_| {
            AppError::Internal(format!("vat_returns {} : période {}", v.id, v.period))
        })?,
        kind: v.kind()?,
        revision: v.revision,
        status: v.status()?,
    })
}

/// Calcule la concordance de l'année `year` sur la connexion donnée (AC-9).
///
/// Ordre : exigences (formulaire et lecture des dépôts) ; réglage de l'année
/// (`409 year_not_set`) ; `motif_d_indisponibilite` sur la période de l'année
/// (`409 VAT_FORM_UNAVAILABLE`, mêmes `reason` que le formulaire) ; **une**
/// lecture du grand livre de l'année → F_Y, puis chaque F_p par
/// `entree_de_la_periode` ; les versions de l'année et les lignes de chaque base
/// sur la même connexion ; préparation, delta, lignes du delta. `round_5ct` :
/// l'arrondi du delta (`None` → celui du réglage de l'année).
pub async fn concordance_annuelle_sur(
    conn: &mut MySqlConnection,
    acces: &ContexteAcces,
    aujourd_hui: NaiveDate,
    year: i32,
    round_5ct: Option<bool>,
) -> Result<ConcordanceCalculee, AppError> {
    acces.exiger(EXIGENCES_FORMULAIRE_TVA.affichage)?;
    acces.exiger(EXIGENCE_LIRE_DEPOT)?;
    let company_id = acces.company_id();
    let (reglage, inscriptions) =
        reglage_et_inscriptions(conn, company_id, year, Some(PERIODE_DU_REFUS)).await?;
    let annee = periode_de_l_annee(year);
    if let Some(motif) = motif_d_indisponibilite(&reglage, &annee, &inscriptions) {
        return Err(refus_du_motif(motif, &reglage, Some(PERIODE_DU_REFUS)));
    }
    let arrondi = round_5ct.unwrap_or(reglage.round_payable_to_5ct);
    let requises = periodes_requises(&reglage, &inscriptions);
    let entree: EntreeFormulaire = entree_de_la_periode_sur(
        conn,
        company_id,
        aujourd_hui,
        reglage.clone(),
        annee,
        inscriptions,
    )
    .await?;
    let formulaire_annee = formulaire_qualifie(conn, company_id, &entree).await?;
    let (f_annee, lignes_annee) = instantane_de(&formulaire_annee, &entree.codes)?;
    let versions = vat_returns::list_by_year_on(conn, company_id, year).await?;
    let mut periodiques = Vec::new();
    let mut annual = None;
    for v in &versions {
        let r = resume(v)?;
        if r.kind == VatReturnKind::Annual {
            // Au plus une concordance non brouillon ; un brouillon ne coexiste
            // pas avec une déposée (une concordance déposée ne se corrige plus).
            if annual.is_none() || r.status == VatReturnStatus::Filed {
                annual = Some(r);
            }
        } else {
            periodiques.push(r);
        }
    }
    let prep = preparation(&requises, &periodiques, annual);
    let numeros_requis: BTreeSet<u32> = requises.iter().map(|p| p.numero).collect();
    let mut periodes = Vec::new();
    let mut bases = Vec::new();
    let mut sans_base = Vec::new();
    for p in periodes_de_l_annee(year, reglage.periodicity) {
        let (grand_livre, _) = instantane_de(
            &formulaire_qualifie(conn, company_id, &entree_de_la_periode(&entree, &p)).await?,
            &entree.codes,
        )?;
        let requise = numeros_requis.contains(&p.numero);
        let base_resume = prep
            .bases
            .iter()
            .find(|(q, _)| q.numero == p.numero)
            .and_then(|(_, b)| *b);
        let base = match base_resume {
            Some(b) => {
                let record = versions
                    .iter()
                    .find(|v| v.id == b.id)
                    .cloned()
                    .ok_or_else(|| AppError::Internal(format!("vat_returns {} disparu", b.id)))?;
                let mut lignes = Vec::new();
                for l in vat_returns::list_lines_on(conn, company_id, b.id).await? {
                    lignes.push(l.ligne()?);
                }
                bases.push(BaseDePeriode {
                    periode: p,
                    version: b,
                    instantane: record.instantane()?,
                    lignes,
                    grand_livre: grand_livre.clone(),
                });
                Some(record)
            }
            None => {
                if requise {
                    sans_base.push(grand_livre.clone());
                }
                None
            }
        };
        periodes.push(PeriodeComparee {
            periode: p,
            requise,
            base,
            grand_livre,
        });
    }
    let deposees: Vec<LigneInstantanee> = bases.iter().flat_map(|b| b.lignes.clone()).collect();
    let lignes = lignes_du_delta(&lignes_annee, &deposees);
    let instantane = instantane_de_la_concordance(&f_annee, &bases, &lignes, arrondi);
    let refs: Vec<&InstantaneDecompte> = sans_base.iter().collect();
    let ecart = ecart_de_ventilation(&instantane, &bases, &refs);
    let sans_difference = est_sans_difference(&instantane);
    Ok(ConcordanceCalculee {
        reglage,
        formulaire_annee,
        codes: entree.codes,
        annee: f_annee,
        versions,
        periodes,
        bases,
        preparation: prep,
        instantane,
        lignes,
        ecart_de_ventilation: ecart,
        sans_difference,
    })
}

/// Le dernier jour assujetti de l'année (bornes assujetties du delta, à défaut
/// le 31 décembre).
pub fn dernier_jour_assujetti(i: &InstantaneDecompte) -> NaiveDate {
    i.period.till.unwrap_or(i.period.calendar_till)
}

/// Les périodes rouvertes comptées par le calcul et leur `declaredDelta`, lu
/// dans `annual` de l'instantané calculé (création, lecture).
pub fn rouvertes_du_calcul(c: &ConcordanceCalculee) -> Vec<PeriodeRouverte> {
    let Some(a) = &c.instantane.annual else {
        return Vec::new();
    };
    c.preparation
        .reopened
        .iter()
        .map(|&period| PeriodeRouverte {
            period,
            declared_delta: delta_declare_de_la_periode(a, period),
        })
        .collect()
}

/// Les exercices de la société, lus sur la connexion donnée.
async fn exercices_sur(
    conn: &mut MySqlConnection,
    company_id: i64,
) -> Result<Vec<ExerciceResume>, AppError> {
    let lignes: Vec<(i64, String, NaiveDate, NaiveDate, String)> = sqlx::query_as(
        "SELECT id, name, start_date, end_date, status FROM fiscal_years \
         WHERE company_id = ? ORDER BY start_date",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    Ok(lignes
        .into_iter()
        .map(|(id, name, start, end, status)| ExerciceResume {
            id,
            name,
            start,
            end,
            closed: status == FiscalYearStatus::Closed.as_str(),
        })
        .collect())
}

/// Les délais de correction de l'art. 72 LTVA d'une année civile, lus sur la
/// connexion donnée : les exercices de la société et la périodicité réglée de
/// `year + 1`, puis [`delais_de_correction`] avec `periodicite` (celle de
/// l'année). Seule lecture des délais : la concordance et l'échéancier
/// (Story 87-4, C-4-9) l'appellent.
pub(crate) async fn delais_de_l_annee_sur(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
    periodicite: VatPeriodicity,
    aujourd_hui: NaiveDate,
) -> Result<Vec<DelaiDeCorrection>, AppError> {
    Ok(
        delais_de_l_annee_avec_exercices(conn, company_id, year, periodicite, aujourd_hui)
            .await?
            .1,
    )
}

/// [`delais_de_l_annee_sur`], les exercices lus rendus avec (la concordance les
/// passe à ses notices).
async fn delais_de_l_annee_avec_exercices(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
    periodicite: VatPeriodicity,
    aujourd_hui: NaiveDate,
) -> Result<(Vec<ExerciceResume>, Vec<DelaiDeCorrection>), AppError> {
    let exercices = exercices_sur(conn, company_id).await?;
    let (_, annees) = vat_settings::load_for_company_on(conn, company_id).await?;
    let suivante: Option<VatPeriodicity> = annees
        .iter()
        .find(|a| i32::from(a.year) == year + 1)
        .and_then(|a| a.reglage())
        .map(|r| r.periodicity);
    let delais = delais_de_correction(&exercices, year, suivante, periodicite, aujourd_hui);
    Ok((exercices, delais))
}

/// Le message traduit d'une notice de la concordance.
fn notice_traduite(n: &kesh_core::accounting::vat_annual::NoticeConcordance) -> Notice {
    use kesh_core::accounting::vat_annual as a;
    let date = |cle: &str| {
        n.params[cle]
            .as_str()
            .and_then(|s| s.parse::<NaiveDate>().ok())
            .map(|d| kesh_i18n::format_date(&d))
            .unwrap_or_default()
    };
    let liste = |cle: &str| {
        n.params[cle]
            .as_array()
            .map(|v| {
                v.iter()
                    .map(|x| match x {
                        serde_json::Value::Object(o) => {
                            o.get("period").map(ToString::to_string).unwrap_or_default()
                        }
                        autre => autre.to_string(),
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default()
    };
    let (args, defaut): (Vec<(&str, String)>, String) = match n.code {
        a::NOTICE_PERIOD_REOPENED => {
            let p = liste("periods");
            (
                vec![("periods", p.clone())],
                format!(
                    "Périodes rouvertes ({p}) : elles sont regelées au dépôt de la concordance annuelle ; leurs corrections sont déclarées par elle."
                ),
            )
        }
        a::NOTICE_CORRECTION_DRAFT_ORPHANED => {
            let p = liste("periods");
            (
                vec![("periods", p.clone())],
                format!(
                    "Brouillons rectificatifs devenus sans objet (périodes {p}) : la concordance a déclaré les corrections de ces périodes et les a regelées ; ces brouillons ne se déposent plus. Supprimez-les ; si une correction reste à faire, rouvrez la période."
                ),
            )
        }
        a::NOTICE_FISCAL_YEAR_OPEN => {
            let nom = n.params["fiscalYearName"].as_str().unwrap_or_default().to_string();
            (
                vec![("name", nom.clone())],
                format!(
                    "« {nom} » n'est pas clos : la concordance annuelle s'établit après la clôture des comptes."
                ),
            )
        }
        a::NOTICE_CORRECTION_DEADLINE_PASSED => {
            let d = date("filingDue");
            (
                vec![("date", d.clone())],
                format!(
                    "Le délai de correction de l'exercice est dépassé (décompte dû le {d}, art. 72 LTVA)."
                ),
            )
        }
        a::NOTICE_PERIOD_FINALIZED => {
            let d = date("finalizedOn");
            (
                vec![("date", d.clone())],
                format!("L'AFC tient l'année pour finalisée depuis le {d}."),
            )
        }
        a::NOTICE_PERIOD_SPLIT_MISMATCH => {
            let b = liste("boxes");
            (
                vec![("boxes", b.clone())],
                format!(
                    "La somme des différences par période ne donne pas celle de l'année aux chiffres {b} : la différence de l'année fait foi."
                ),
            )
        }
        a::NOTICE_PERIOD_OUTSIDE_REGISTRATION => {
            let p = liste("periods");
            (
                vec![("periods", p.clone())],
                format!(
                    "Périodes déposées hors de l'inscription ({p}) : la concordance annuelle ne les compte pas."
                ),
            )
        }
        a::NOTICE_PORTAL_IMPORT_UNCONFIRMED => (
            Vec::new(),
            "L'import de la concordance annuelle (type 3) au portail de l'AFC n'est confirmé par aucune page de l'AFC : si le portail le refuse, saisissez la colonne « Différence » du tableau imprimé.".to_string(),
        ),
        a::NOTICE_NO_DIFFERENCE => (
            Vec::new(),
            "Aucune différence avec les décomptes déposés : il n'y a rien à déposer.".to_string(),
        ),
        // Revue de code P1 (L7) : un code hors de la liste fermée (`vat_annual::NOTICE_CODES`)
        // est un invariant rompu ; jamais la phrase d'une autre notice.
        autre => {
            tracing::error!(code = autre, "notice de concordance annuelle sans phrase");
            (
                Vec::new(),
                "Kesh signale un point à vérifier sur la concordance annuelle ; le journal d'audit en garde le détail.".to_string(),
            )
        }
    };
    notice(n.code, n.params.clone(), &args, &defaut)
}

/// Les délais de l'art. 72 LTVA et les notices de la concordance (AC-7, AC-8),
/// lus sur la connexion donnée (exercices, périodicité de l'année suivante) :
/// un signal, jamais un refus. `rouvertes` : les périodes à nommer dans
/// `PERIOD_REOPENED` (celles du calcul à la création, les versions regelées au
/// dépôt).
pub async fn notices_de_la_concordance(
    conn: &mut MySqlConnection,
    acces: &ContexteAcces,
    c: &ConcordanceCalculee,
    aujourd_hui: NaiveDate,
    rouvertes: Vec<PeriodeRouverte>,
) -> Result<(Vec<Notice>, Vec<DelaiDeCorrection>), AppError> {
    notices_de_la_concordance_avec(conn, acces, c, aujourd_hui, rouvertes, Vec::new()).await
}

/// [`notices_de_la_concordance`] avec les brouillons rectificatifs rendus
/// orphelins par la regel (Story 84-7, AC-8) : non vides au seul dépôt de la
/// concordance ([`notices_du_depot_in_tx`]).
async fn notices_de_la_concordance_avec(
    conn: &mut MySqlConnection,
    acces: &ContexteAcces,
    c: &ConcordanceCalculee,
    aujourd_hui: NaiveDate,
    rouvertes: Vec<PeriodeRouverte>,
    brouillons_orphelins: Vec<BrouillonOrphelin>,
) -> Result<(Vec<Notice>, Vec<DelaiDeCorrection>), AppError> {
    let company_id = acces.company_id();
    let (exercices, delais) = delais_de_l_annee_avec_exercices(
        conn,
        company_id,
        c.reglage.year,
        c.reglage.periodicity,
        aujourd_hui,
    )
    .await?;
    let n = notices(&FaitsDesNotices {
        rouvertes,
        brouillons_orphelins,
        exercices: &exercices,
        year: c.reglage.year,
        delais: &delais,
        ecart_de_ventilation: c.ecart_de_ventilation.clone(),
        hors_inscription: c.preparation.hors_inscription.clone(),
        sans_difference: c.sans_difference,
    });
    Ok((n.iter().map(notice_traduite).collect(), delais))
}

/// Le texte du chiffre 280 de la concordance (C-5-20) : la fonction de 83-5b
/// (C-5b-11) appliquée au formulaire de l'année réduit aux lignes des écritures
/// du delta au chiffre 280, le chiffre 280 étant celui du delta ; `None` si le
/// delta du 280 est nul.
pub fn texte_280_de_la_concordance(c: &ConcordanceCalculee) -> Option<String> {
    let ecritures: BTreeSet<(i64, i64)> = c
        .lignes
        .iter()
        .filter(|l| l.form_box == Some(CHIFFRE_DIVERS))
        .map(|l| (l.journal_entry_id, l.vat_code_id))
        .collect();
    let mut f = c.formulaire_annee.clone();
    f.lines
        .retain(|l| ecritures.contains(&(l.entry_id, l.vat_code_id)));
    for m in &mut f.figures {
        m.amount = c
            .instantane
            .figures
            .iter()
            .find(|x| x.chiffre == m.chiffre)
            .map_or(Decimal::ZERO, |x| x.amount);
    }
    let texte = texte_du_280(&f, &c.codes);
    (!texte.is_empty()).then_some(texte)
}

/// Un refus de préparation (AC-11 étapes 4 à 7), dans cet ordre :
/// `year_not_ended`, concordance déposée, brouillon de concordance, période non
/// déposée ou brouillon en attente, delta nul.
pub fn refus_de_preparation(c: &ConcordanceCalculee, aujourd_hui: NaiveDate) -> Option<AppError> {
    let year = c.reglage.year;
    let till = dernier_jour_assujetti(&c.instantane);
    if est_provisoire(till, aujourd_hui) {
        return Some(AppError::VatReturnPeriodNotEnded {
            year,
            period: 0,
            till,
        });
    }
    if let Some(a) = c.preparation.annual {
        if a.status == VatReturnStatus::Filed {
            return Some(AppError::VatReturnAlreadyFiled {
                existing_id: a.id,
                status: a.status.as_str(),
                revision: a.revision,
            });
        }
        if a.status == VatReturnStatus::Draft {
            return Some(AppError::VatReturnDraftExists { existing_id: a.id });
        }
    }
    let mut periods = Vec::new();
    for p in c.preparation.non_deposees() {
        periods.push(serde_json::json!({ "period": p, "reason": "period_not_filed" }));
    }
    for b in c.preparation.brouillons() {
        periods.push(serde_json::json!({
            "period": b.period, "reason": "period_draft_pending", "returnId": b.return_id,
        }));
    }
    if let Some(premier) = periods.first() {
        let reason = if premier["reason"] == "period_not_filed" {
            "period_not_filed"
        } else {
            "period_draft_pending"
        };
        return Some(AppError::VatAnnualReconciliationNotReady { reason, periods });
    }
    if c.sans_difference {
        return Some(AppError::VatAnnualReconciliationNotReady {
            reason: "no_difference",
            periods: Vec::new(),
        });
    }
    None
}

/// Crée le brouillon de la concordance de l'année (AC-11), dans la transaction
/// du handler : rang 1 (sentinelle ; les rangs 2 et 4 sont pris par
/// `create_draft_in_tx`, comme pour `creer_brouillon_in_tx`) ; la date du jour
/// lue **après** le verrou (C-0-18) ; le calcul **sur la transaction** ; les
/// refus de [`refus_de_preparation`] ; l'en-tête figé (jour = dernier jour
/// assujetti, texte du 280 du delta, C-5-20) ; puis
/// `enregistrer_brouillon_in_tx` de 84-3a (XML d'essai type 3, insertion).
/// Rend la version créée, le calcul et ses notices.
pub async fn creer_concordance_in_tx(
    tx: &mut Transaction<'_, MySql>,
    acces: &ContexteAcces,
    horloge: &(dyn Horloge + 'static),
    year: i32,
    arrondi: Option<bool>,
) -> Result<(VatReturnRecord, ConcordanceCalculee, Vec<Notice>), AppError> {
    acces.exiger(EXIGENCE_DEPOSER)?;
    bank_accounts::acquire_company_sentinel_lock(tx, acces.company_id()).await?;
    let aujourd_hui = horloge.aujourd_hui();
    let c = concordance_annuelle_sur(tx, acces, aujourd_hui, year, arrondi).await?;
    if let Some(refus) = refus_de_preparation(&c, aujourd_hui) {
        return Err(refus);
    }
    let entete = entete_fige_de_la_societe(
        tx,
        acces,
        horloge,
        dernier_jour_assujetti(&c.instantane),
        texte_280_de_la_concordance(&c),
    )
    .await?;
    let mut instantane = c.instantane.clone();
    instantane.header = entete;
    let v = enregistrer_brouillon_in_tx(
        tx,
        acces,
        horloge,
        VatReturnKind::Annual,
        None,
        &instantane,
        &c.lignes,
    )
    .await?;
    let (n, _) =
        notices_de_la_concordance(tx, acces, &c, aujourd_hui, rouvertes_du_calcul(&c)).await?;
    Ok((v, c, n))
}

/// Les notices du dépôt d'une concordance (AC-12.5) : `PERIOD_REOPENED` liste
/// les versions **regelées** par `mark_reopened_refiled_in_tx`, leur
/// `declaredDelta` lu dans l'instantané déposé (ce qui a été envoyé au portail,
/// jamais le recalcul) ; les autres notices viennent du recalcul s'il a eu
/// lieu, sinon seule celle du portail s'y ajoute.
///
/// Story 84-7 (AC-8) : `orphelins` — les brouillons rectificatifs des versions
/// regelées ([`brouillons_orphelins_in_tx`]) — donne la notice
/// `CORRECTION_DRAFT_ORPHANED`, rangée après `PERIOD_REOPENED`.
pub async fn notices_du_depot_in_tx(
    tx: &mut Transaction<'_, MySql>,
    acces: &ContexteAcces,
    calcul: Option<&ConcordanceCalculee>,
    instantane: &InstantaneDecompte,
    regelees: &[VatReturnRecord],
    orphelins: &[VatReturnRecord],
    aujourd_hui: NaiveDate,
) -> Result<Vec<Notice>, AppError> {
    let mut brouillons_orphelins = Vec::new();
    for o in orphelins {
        brouillons_orphelins.push(BrouillonOrphelin {
            period: u32::try_from(o.period)
                .map_err(|_| AppError::Internal(format!("vat_returns {} : période", o.id)))?,
            return_id: o.id,
        });
    }
    let mut rouvertes = Vec::new();
    for r in regelees {
        let period = u32::try_from(r.period)
            .map_err(|_| AppError::Internal(format!("vat_returns {} : période", r.id)))?;
        rouvertes.push(PeriodeRouverte {
            period,
            declared_delta: instantane
                .annual
                .as_ref()
                .map(|a| delta_declare_de_la_periode(a, period))
                .unwrap_or_default(),
        });
    }
    match calcul {
        Some(c) => Ok(notices_de_la_concordance_avec(
            tx,
            acces,
            c,
            aujourd_hui,
            rouvertes,
            brouillons_orphelins,
        )
        .await?
        .0),
        None => Ok(notices(&FaitsDesNotices {
            rouvertes,
            brouillons_orphelins,
            year: instantane.period.year,
            ..FaitsDesNotices::default()
        })
        .iter()
        .map(notice_traduite)
        .collect()),
    }
}

/// Story 84-7 (AC-8, AC-9) : les brouillons rectificatifs (`correction`,
/// `draft`) dont la version remplacée vient d'être **regelée** par le dépôt de
/// la concordance (C-0-16) — devenus sans objet. Lus sur la transaction du
/// dépôt, après `mark_reopened_refiled_in_tx` : les versions de l'année sont
/// déjà verrouillées au rang 4 par `lock_for_filing_in_tx` d'un `annual`
/// (A-1) ; aucun verrou neuf. Société de la session seule.
pub async fn brouillons_orphelins_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    year: i32,
    regelees: &[VatReturnRecord],
) -> Result<Vec<VatReturnRecord>, AppError> {
    if regelees.is_empty() {
        return Ok(Vec::new());
    }
    let ids: BTreeSet<i64> = regelees.iter().map(|r| r.id).collect();
    Ok(vat_returns::list_by_year_on(tx, company_id, year)
        .await?
        .into_iter()
        .filter(|r| {
            r.kind == VatReturnKind::Correction.as_str()
                && r.status == VatReturnStatus::Draft.as_str()
                && r.supersedes_id.is_some_and(|s| ids.contains(&s))
        })
        .collect())
}

/// L'ensemble `(période, returnId, révision)` des bases comptées.
fn ensemble_des_bases(i: &InstantaneDecompte) -> BTreeSet<(u32, i64, i32)> {
    i.annual
        .iter()
        .flat_map(|a| a.basis.iter().map(|b| (b.period, b.return_id, b.revision)))
        .collect()
}

/// Recalcule la concordance **sur la transaction du dépôt**, après
/// `lock_for_filing_in_tx`, et rend ses écarts (AC-12 étapes 3 et 4) et le
/// calcul s'il a eu lieu. Le réglage de l'année est comparé avant tout recalcul
/// (changé ou disparu : `settingsChanged`, non accusable, C-0-20) ; le recalcul
/// se fait à l'arrondi de l'instantané ; un refus du recalcul devient `reason`
/// (accusable) ; les écarts sont ceux de `ecarts` (84-3a) plus `basisChanged`
/// et `blocking` (`period_not_filed`, `period_draft_pending` du recalcul).
pub async fn ecarts_de_la_concordance_in_tx(
    tx: &mut Transaction<'_, MySql>,
    acces: &ContexteAcces,
    horloge: &(dyn Horloge + 'static),
    v: &VatReturnRecord,
    instantane: &InstantaneDecompte,
) -> Result<(Ecarts, Option<ConcordanceCalculee>), AppError> {
    acces.exiger(EXIGENCE_DEPOSER)?;
    let company_id = acces.company_id();
    let (inscriptions, annees) = vat_settings::load_for_company_on(tx, company_id).await?;
    let nom = nom_de_la_societe(tx, company_id).await?;
    let p = &instantane.period;
    let reglage = annees
        .iter()
        .find(|a| i32::from(a.year) == p.year)
        .and_then(|a| a.reglage());
    let reglage_change = match &reglage {
        None => true,
        Some(r) => {
            r.method != instantane.method
                || r.periodicity != p.periodicity
                || r.consideration != instantane.consideration
        }
    };
    let sans_recalcul = |settings_changed: bool, raison: serde_json::Value| {
        let mut e = Ecarts::sans_recalcul(instantane, &nom, settings_changed, Some(raison));
        e.basis_changed = Some(false);
        e.blocking = Some(Vec::new());
        e
    };
    if reglage_change {
        let raison = serde_json::json!({ "code": "settings_changed" });
        return Ok((sans_recalcul(true, raison), None));
    }
    let lu = concordance_annuelle_sur(
        tx,
        acces,
        horloge.aujourd_hui(),
        p.year,
        Some(instantane.round_payable_to_5ct),
    )
    .await;
    let c = match lu {
        Ok(c) => c,
        Err(AppError::VatFormUnavailable { reason, .. }) => {
            let raison = serde_json::json!({
                "code": "VAT_FORM_UNAVAILABLE",
                "reason": reason.as_str(),
            });
            return Ok((sans_recalcul(false, raison), None));
        }
        Err(e) => return Err(e),
    };
    let mut recalcule = c.instantane.clone();
    recalcule.header = instantane.header.clone();
    let mut figees = Vec::new();
    for l in vat_returns::list_lines_on(tx, company_id, v.id).await? {
        figees.push(l.ligne()?);
    }
    let actuel = EnteteActuel {
        uid: numero_tva_a_la_date(&inscriptions, dernier_jour_assujetti(&recalcule))
            .map(str::to_string),
        organisation_name: nom,
    };
    let mut e =
        crate::services::depots_tva::ecarts(instantane, &figees, &recalcule, &c.lignes, &actuel);
    e.basis_changed = Some(ensemble_des_bases(instantane) != ensemble_des_bases(&recalcule));
    e.blocking = Some(
        c.preparation
            .blocking
            .iter()
            .filter(|b| {
                matches!(
                    b,
                    Blocage::PeriodNotFiled { .. } | Blocage::PeriodDraftPending { .. }
                )
            })
            .map(|b| serde_json::json!({ "code": b.code(), "params": b.params() }))
            .collect(),
    );
    Ok((e, Some(c)))
}

// ---------------------------------------------------------------------------
// La lecture (AC-10)
// ---------------------------------------------------------------------------

/// Un total comparé `{ filed, ledger, delta }`.
fn total(filed: Decimal, ledger: Decimal) -> serde_json::Value {
    serde_json::json!({
        "filed": filed.to_string(),
        "ledger": ledger.to_string(),
        "delta": (ledger - filed).to_string(),
    })
}

fn par_taux(v: &[kesh_core::accounting::vat_returns::DeltaParTaux]) -> Vec<serde_json::Value> {
    v.iter()
        .map(|p| {
            serde_json::json!({
                "box": p.chiffre,
                "category": p.category,
                "rate": p.rate.to_string(),
                "filedBase": p.previous_base.to_string(),
                "ledgerBase": p.current_base.to_string(),
                "deltaBase": p.delta_base.to_string(),
                "filedTax": p.previous_tax.to_string(),
                "ledgerTax": p.current_tax.to_string(),
                "deltaTax": p.delta_tax.to_string(),
            })
        })
        .collect()
}

/// Story 86-5a2 (AC-1) — les lignes par activité du delta de l'année (patron de
/// [`par_taux`]) : `rate` et les trois impôts `null` quand le taux manque.
fn par_activite(
    v: &[kesh_core::accounting::vat_returns::DeltaParActivite],
) -> Vec<serde_json::Value> {
    let texte = |d: Option<Decimal>| d.map(|x| x.to_string());
    v.iter()
        .map(|a| {
            serde_json::json!({
                "box": a.chiffre,
                "activityId": a.activity_id,
                "activityNumber": a.activity_number,
                "label": a.label,
                "rate": texte(a.rate),
                "filedBase": a.previous_base.to_string(),
                "ledgerBase": a.current_base.to_string(),
                "deltaBase": a.delta_base.to_string(),
                "filedTax": texte(a.previous_tax),
                "ledgerTax": texte(a.current_tax),
                "deltaTax": texte(a.delta_tax),
            })
        })
        .collect()
}

/// `GET /api/v1/vat-returns/annual-reconciliation?year=` (AC-10) : la
/// comparaison du moment, sur un instantané de lecture, au jour de l'horloge de
/// la `Lecture` ; lecture sans trace.
pub async fn lecture_de_la_concordance(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
) -> Result<serde_json::Value, AppError> {
    acces.exiger(EXIGENCE_LIRE_DEPOT)?;
    let aujourd_hui = lecture.aujourd_hui();
    let mut snap = ReadSnapshot::begin(lecture.pool()).await?;
    let c = concordance_annuelle_sur(snap.conn(), acces, aujourd_hui, year, None).await?;
    let (notices, delais) =
        notices_de_la_concordance(snap.conn(), acces, &c, aujourd_hui, rouvertes_du_calcul(&c))
            .await?;
    snap.finish().await?;
    corps_de_la_lecture(&c, notices, delais, aujourd_hui)
}

/// Le corps de la lecture (AC-10), pur.
fn corps_de_la_lecture(
    c: &ConcordanceCalculee,
    notices: Vec<Notice>,
    delais: Vec<DelaiDeCorrection>,
    aujourd_hui: NaiveDate,
) -> Result<serde_json::Value, AppError> {
    let year = c.reglage.year;
    let d = &c.instantane;
    let till = dernier_jour_assujetti(d);
    let mut blocking: Vec<serde_json::Value> = c
        .preparation
        .blocking
        .iter()
        .map(|b| serde_json::json!({ "code": b.code(), "params": b.params() }))
        .collect();
    let year_not_ended = est_provisoire(till, aujourd_hui);
    if year_not_ended {
        let b = Blocage::YearNotEnded { till };
        blocking.push(serde_json::json!({ "code": b.code(), "params": b.params() }));
    }
    let period_not_filed = !c.preparation.non_deposees().is_empty();
    // La concordance déposée et son instantané (`declared`).
    let deposee = c.versions.iter().find(|v| {
        v.kind == VatReturnKind::Annual.as_str() && v.status == VatReturnStatus::Filed.as_str()
    });
    let brouillon = c.versions.iter().find(|v| {
        v.kind == VatReturnKind::Annual.as_str() && v.status == VatReturnStatus::Draft.as_str()
    });
    let instantane_depose = match deposee {
        Some(v) => Some(v.instantane()?),
        None => None,
    };
    let parties: Vec<&InstantaneDecompte> = c.bases.iter().map(|b| &b.instantane).collect();
    let somme = somme_des_instantanes(&c.annee, &parties);
    let mut figures = Vec::new();
    for x in chiffres_compares(&somme, &c.annee) {
        let mut f = serde_json::json!({
            "box": x.chiffre,
            "filed": x.filed.to_string(),
            "ledger": x.ledger.to_string(),
            "delta": x.delta.to_string(),
        });
        if let Some(i) = &instantane_depose {
            let declare = i
                .figures
                .iter()
                .find(|y| y.chiffre == x.chiffre)
                .map_or(Decimal::ZERO, |y| y.amount);
            f["declared"] = serde_json::json!(declare.to_string());
        } else {
            f["declared"] = serde_json::Value::Null;
        }
        figures.push(f);
    }
    let delta = delta_entre_instantanes(&somme, &c.annee);
    let (s, a) = (&somme.totals, &c.annee.totals);
    let mut payable = total(s.payable, a.payable);
    payable["declared"] = match &instantane_depose {
        Some(i) => serde_json::json!(i.totals.payable.to_string()),
        None => serde_json::Value::Null,
    };
    let mut periods = Vec::new();
    for pc in &c.periodes {
        let versions: Vec<VatReturnResume> = c
            .versions
            .iter()
            .filter(|v| u32::try_from(v.period).ok() == Some(pc.periode.numero))
            .map(|v| {
                Ok(VatReturnResume {
                    id: v.id,
                    status: v.status()?,
                    revision: v.revision,
                    filed_at: v.filed_at,
                })
            })
            .collect::<Result<_, AppError>>()?;
        let zero = somme_des_instantanes(&c.annee, &[]);
        let depose = match &pc.base {
            Some(v) => v.instantane()?,
            None => zero,
        };
        let chiffres: Vec<serde_json::Value> = if pc.requise {
            chiffres_compares(&depose, &pc.grand_livre)
                .into_iter()
                .filter(|x| !x.delta.is_zero())
                .map(|x| {
                    serde_json::json!({
                        "box": x.chiffre,
                        "filed": x.filed.to_string(),
                        "ledger": x.ledger.to_string(),
                        "delta": x.delta.to_string(),
                    })
                })
                .collect()
        } else {
            Vec::new()
        };
        let lignes = c
            .lignes
            .iter()
            .filter(|l| pc.periode.du <= l.entry_date && l.entry_date <= pc.periode.au)
            .count();
        let mut periode = serde_json::json!({
            "period": pc.periode.numero,
            "from": pc.periode.du,
            "till": pc.periode.au,
            "required": pc.requise,
            "filing": statut_de_la_periode(&versions),
            "figures": chiffres,
            "linesDelta": lignes,
        });
        if let (Some(i), Some(v)) = (&instantane_depose, deposee) {
            let annual = i.annual.clone().unwrap_or(
                kesh_core::accounting::vat_annual::BaseDeLaConcordance {
                    basis: Vec::new(),
                    reopened_periods: Vec::new(),
                },
            );
            periode["declaredDelta"] =
                serde_json::to_value(delta_declare_de_la_periode(&annual, pc.periode.numero))
                    .unwrap_or_default();
            let changee = match &pc.base {
                Some(b) => modifiee_depuis_la_concordance(
                    &annual,
                    &resume(b)?,
                    b.reopened_at,
                    v.filed_at.unwrap_or_default(),
                    pc.periode.numero,
                ),
                None => false,
            };
            periode["changedSinceAnnual"] = serde_json::json!(changee);
        }
        periods.push(periode);
    }
    let sans_difference = c.sans_difference;
    let mut corps = serde_json::json!({
        "year": year,
        "from": d.period.from,
        "till": d.period.till,
        "method": c.reglage.method.as_str(),
        "periodicity": c.reglage.periodicity.as_str(),
        "consideration": c.reglage.consideration.as_str(),
        "roundPayableTo5ct": c.reglage.round_payable_to_5ct,
        "ready": blocking.is_empty() && !sans_difference,
        "provisional": year_not_ended || period_not_filed,
        "blocking": blocking,
        "notices": notices,
        "deadlines": delais,
        "annual": if deposee.is_some() || brouillon.is_some() {
            serde_json::json!({
                "draftId": brouillon.map(|v| v.id),
                "filedId": deposee.map(|v| v.id),
                "filedAt": deposee.and_then(|v| v.filed_at),
            })
        } else {
            serde_json::Value::Null
        },
        "figures": figures,
        "suppliesPerRate": par_taux(&delta.supplies_per_rate),
        "acquisitions": par_taux(&delta.acquisitions),
        "totals": {
            "taxDue": total(s.tax_due, a.tax_due),
            "inputTax": total(s.input_tax, a.input_tax),
            "payable": payable,
            "payableRounded": { "delta": d.totals.payable_rounded.to_string() },
        },
        "periods": periods,
        "lines": c.lignes,
    });
    // Story 86-5a2 (AC-1, C-5a2-2) : les lignes par activité, présentes (même
    // `[]`) dès que la méthode est simple, omises en méthode effective.
    if variante_simple(c.reglage.method).is_some() {
        corps["suppliesPerActivity"] =
            serde_json::Value::Array(par_activite(&delta.supplies_per_activity));
    }
    Ok(corps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kesh_core::accounting::vat_annual::{NOTICE_CODES, NoticeConcordance};

    /// Revue de code P1 (L7) : chaque code de la liste fermée a sa phrase propre,
    /// distincte des autres ; un code hors liste prend la phrase neutre, jamais
    /// celle de `NO_DIFFERENCE`.
    #[test]
    fn chaque_notice_a_sa_phrase_et_l_inconnue_une_phrase_neutre() {
        let phrase = |code: &'static str| {
            notice_traduite(&NoticeConcordance {
                code,
                params: serde_json::json!({}),
            })
            .message
        };
        let phrases: BTreeSet<String> = NOTICE_CODES.iter().map(|c| phrase(c)).collect();
        assert_eq!(phrases.len(), NOTICE_CODES.len(), "{phrases:?}");
        let inconnue = phrase("CODE_INCONNU");
        assert!(!phrases.contains(&inconnue), "{inconnue}");
        assert!(inconnue.contains("point à vérifier"), "{inconnue}");
    }
}
