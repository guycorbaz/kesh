//! Les services des rapports comptables — le pilote « difficile » du motif :
//! chaque rapport écrit une trace au journal d'audit.
//!
//! Un service de rapport vérifie l'accès, valide la demande **dans l'ordre
//! d'aujourd'hui**, génère le rapport par la [`Lecture`] et rend un
//! [`Rapport`], dont le contenu ne s'obtient que par
//! [`Rapport::afficher`] (trace de consultation) ou [`Rapport::exporter`]
//! (rendu, **puis** trace d'export) : un handler ne peut ni obtenir le contenu
//! sans écrire la trace, ni tracer un export dont le rendu a échoué.
//!
//! La trace s'écrit sur la [`Trace`], par l'une des dix fonctions d'audit de ce
//! module (best-effort : un échec est journalisé par `warn!`, jamais remonté).
//! L'aiguillage `tracer` choisit **quelle fonction** appeler, jamais **quelle
//! action** écrire : l'action reste un littéral à chaque
//! `NewAuditLogEntry::for_actor(`.
//!
//! Chaque trace dit son origine (Story 33-7, #776) : une clé d'API par sa colonne
//! `actor_type`, une clé du serveur MCP par `channel` et `mcp_key_id` au détail, et
//! une session par rien de plus — un détail sans `channel` se lit « écran, ou ligne
//! antérieure à la 0.17.5 ».

use chrono::NaiveDate;
use kesh_core::accounting::vat_form::OmissionDuChiffreDAffaires;
use kesh_core::accounting::vat_returns::AvertissementInstantane;
use kesh_db::entities::AUDIT_ENTITY_ID_NONE;
use kesh_db::entities::Role;
use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::repositories::accounts;
use kesh_report::groupes::{
    ArbreComptes, AvecGroupes, LigneBalanceGroupee, NIVEAU_MAX, NiveauDetail, OptionsGroupes,
    PositionSousTotal, SectionsBilan, SectionsResultat,
};
use kesh_report::presentation::{present_balance_sheet, present_income_statement};
use kesh_report::project_report::{ProjectPeriodMode, resolve_scope};
use kesh_report::{
    AccountSummary, AgedReceivables, BalanceSheet, FiscalYearChoice, GeneralLedger,
    HomepageSummary, IncomeStatement, JournalReport, LedgerOptions, LedgerPeriod, MAX_LEDGER_LIMIT,
    ProjectExpensesReport, ProjectReportScope, ProjectReturnReport, ReportPeriod, TrialBalance,
    generate_account_summary, generate_aged_receivables, generate_balance_sheet,
    generate_general_ledger, generate_homepage_summary_for, generate_income_statement,
    generate_journal_report, generate_project_expenses, generate_project_return,
    generate_trial_balance,
};

use crate::errors::AppError;
use crate::services::acces::{ContexteAcces, Exigence, OrigineTrace, Portee};
use crate::services::poignees::{Lecture, Trace};

// ===========================================================================
// Usage : affichage ou export
// ===========================================================================

/// Format d'un export, validé par le handler (`validate_format`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatExport {
    /// Document PDF.
    Pdf,
    /// Fichier CSV (UTF-8).
    Csv,
}

impl FormatExport {
    /// Nom du format tel qu'écrit au journal d'audit et au `span` d'export.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Csv => "csv",
        }
    }

    /// En-tête `Content-Type` de la réponse (présentation, suit le type).
    pub fn content_type(&self) -> &'static str {
        match self {
            Self::Pdf => "application/pdf",
            Self::Csv => "text/csv; charset=utf-8",
        }
    }

    /// Extension du nom de fichier (présentation, suit le type).
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Csv => "csv",
        }
    }
}

/// Usage « consultation à l'écran » : trace `report.generated`.
#[derive(Debug, Clone, Copy)]
pub struct Affichage;

/// Usage « export » dans un format : trace `report.exported`. Jamais servi au MCP.
#[derive(Debug, Clone, Copy)]
pub struct Export(pub FormatExport);

mod scelle {
    /// Scellé : seuls [`super::Affichage`] et [`super::Export`] sont des usages.
    pub trait Scelle {}
    impl Scelle for super::Affichage {}
    impl Scelle for super::Export {}
}

/// Un usage de rapport : [`Affichage`] ou [`Export`] (trait scellé).
pub trait Usage: scelle::Scelle {
    /// `None` en affichage, le format en export.
    fn format_export(&self) -> Option<FormatExport>;
}

impl Usage for Affichage {
    fn format_export(&self) -> Option<FormatExport> {
        None
    }
}

impl Usage for Export {
    fn format_export(&self) -> Option<FormatExport> {
        Some(self.0)
    }
}

// ===========================================================================
// Exigences (règle R3) — une par opération
// ===========================================================================

/// Les exigences d'un service de rapport, une par usage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExigencesRapport {
    /// Exigence de l'affichage.
    pub affichage: Exigence,
    /// Exigence de l'export.
    pub export: Exigence,
}

impl ExigencesRapport {
    fn pour<U: Usage>(&self, usage: &U) -> Exigence {
        match usage.format_export() {
            None => self.affichage,
            Some(_) => self.export,
        }
    }
}

/// Affichage d'un rapport des livres : tous rôles (`authenticated_routes`) ;
/// portée MCP `BooksRead`.
const AFFICHAGE_LIVRES: Exigence = Exigence {
    role_api: Role::Consultation,
    portee_mcp: Some(Portee::BooksRead),
};

/// Export d'un rapport : tous rôles (`authenticated_routes`) ; jamais servi au
/// MCP.
const EXPORT_SANS_MCP: Exigence = Exigence {
    role_api: Role::Consultation,
    portee_mcp: None,
};

const LIVRES: ExigencesRapport = ExigencesRapport {
    affichage: AFFICHAGE_LIVRES,
    export: EXPORT_SANS_MCP,
};

/// Exigences du bilan.
pub const EXIGENCES_BILAN: ExigencesRapport = LIVRES;
/// Exigences du compte de résultat.
pub const EXIGENCES_COMPTE_DE_RESULTAT: ExigencesRapport = LIVRES;
/// Exigences de la balance des comptes.
pub const EXIGENCES_BALANCE: ExigencesRapport = LIVRES;
/// Exigences des journaux.
pub const EXIGENCES_JOURNAUX: ExigencesRapport = LIVRES;
/// Exigences du formulaire de décompte de la TVA et de la liste des périodes
/// (Story 83-1b, C-1-13) : les livres, comme les autres rapports (l'ancien
/// rapport par taux, dont elles reprenaient l'exigence, est retiré par la
/// Story 83-6).
pub const EXIGENCES_FORMULAIRE_TVA: ExigencesRapport = LIVRES;
/// Exigences du grand livre.
pub const EXIGENCES_GRAND_LIVRE: ExigencesRapport = LIVRES;
/// Exigences des dépenses par projet.
pub const EXIGENCES_DEPENSES_PROJET: ExigencesRapport = LIVRES;
/// Exigences du rendement par projet.
pub const EXIGENCES_RENDEMENT_PROJET: ExigencesRapport = LIVRES;

/// Exigences de la balance âgée : affichage tous rôles, portée MCP
/// `InvoicesRead` ; export **Comptable** (`comptable_routes`, D24), jamais servi
/// au MCP.
pub const EXIGENCES_BALANCE_AGEE: ExigencesRapport = ExigencesRapport {
    affichage: Exigence {
        role_api: Role::Consultation,
        portee_mcp: Some(Portee::InvoicesRead),
    },
    export: Exigence {
        role_api: Role::Comptable,
        portee_mcp: None,
    },
};

/// Exigence de [`identite_societe`] : le plus bas des rôles des dix routes
/// d'export qu'elle sert (règle R3 ; dont l'export du formulaire de décompte de
/// la TVA, depuis la Story 83-2a, et son fichier XML, depuis la Story 83-5b ;
/// l'export de l'ancien rapport par taux est retiré par la Story 83-6) ;
/// jamais servie au MCP — le
/// contexte PDF ne sert qu'aux exports.
pub const EXIGENCE_IDENTITE_SOCIETE: Exigence = Exigence {
    role_api: Role::Consultation,
    portee_mcp: None,
};

// ===========================================================================
// Demandes
// ===========================================================================

/// Demande d'un rapport à période (bilan, compte de résultat, balance).
#[derive(Debug, Clone, Copy)]
pub struct DemandePeriode {
    /// Exercice (`fiscalYearId`), strictement positif.
    pub fiscal_year_id: i64,
    /// Début de période ; défaut : début de l'exercice.
    pub period_start: Option<NaiveDate>,
    /// Fin de période ; défaut : fin de l'exercice.
    pub period_end: Option<NaiveDate>,
}

/// Plus grand nombre d'identifiants dans `open` ou dans `closed` (C-46-1-3).
pub const MAX_GROUPES_MANUELS: usize = 500;

/// Le niveau de détail d'une demande, **avant** validation de sa plage : un
/// entier quelconque, `all` ou `flat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NiveauDemande {
    /// Un entier, valide de 1 à [`NIVEAU_MAX`].
    Niveau(i64),
    /// Tous les groupes ouverts.
    Tous,
    /// La présentation **à plat**, sans groupes (`detailLevel=flat`) : le
    /// moyen d'obtenir d'un export l'ancien rendu, que l'export ne rend plus
    /// sans paramètre (la présentation de l'écran y est le défaut). Sans
    /// effet ailleurs : une route JSON sans `detailLevel` rend déjà le rapport
    /// à plat.
    APlat,
}

/// Demande de présentation par groupes de comptes (Story 46-1) du bilan ou du
/// compte de résultat — choix de présentation, sans effet sur la trace d'audit
/// (AC-11).
///
/// **Un seul endroit de validation, deux entrées** :
/// [`DemandeGroupes::depuis_valeurs`] reçoit des valeurs typées (le MCP, Story
/// 46-4 : tableaux d'entiers) et porte les refus du contrat ;
/// [`DemandeGroupes::depuis_requete`] analyse les chaînes de la route REST
/// (`detailLevel=2`, `open=1,2`), refuse ce qui n'a pas la syntaxe attendue,
/// puis passe par la première.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemandeGroupes {
    /// Les options validées.
    pub options: OptionsGroupes,
}

impl DemandeGroupes {
    /// Entrée typée. `Ok(None)` sans `detail_level` ni rien d'autre, ou avec
    /// [`NiveauDemande::APlat`] seul ; refus `400 VALIDATION_ERROR` qui nomme
    /// le paramètre : niveau hors de 1 à 20, `subtotalPosition`, `open` ou
    /// `closed` sans `detailLevel` ou avec `detailLevel=flat`, plus de 500
    /// identifiants dans une liste, un même identifiant ouvert et fermé.
    pub fn depuis_valeurs(
        detail_level: Option<NiveauDemande>,
        subtotal_position: Option<PositionSousTotal>,
        open: Option<Vec<i64>>,
        closed: Option<Vec<i64>>,
    ) -> Result<Option<Self>, AppError> {
        let niveau = match detail_level {
            Some(NiveauDemande::Tous) => NiveauDetail::Tous,
            Some(NiveauDemande::Niveau(n)) => match u8::try_from(n) {
                Ok(n) if (1..=NIVEAU_MAX).contains(&n) => NiveauDetail::Niveau(n),
                _ => {
                    return Err(AppError::Validation(format!(
                        "detailLevel : attendu un entier de 1 à {NIVEAU_MAX} ou « all » (reçu {n})"
                    )));
                }
            },
            // Sans niveau, ou à plat : aucune présentation par groupes, et
            // aucun autre paramètre de groupes n'a de sens.
            None | Some(NiveauDemande::APlat) => {
                let motif = if detail_level.is_none() {
                    "exige detailLevel (présentation par groupes)"
                } else {
                    "sans objet avec detailLevel=flat (présentation à plat)"
                };
                for (nom, donne) in [
                    ("subtotalPosition", subtotal_position.is_some()),
                    ("open", open.is_some()),
                    ("closed", closed.is_some()),
                ] {
                    if donne {
                        return Err(AppError::Validation(format!("{nom} : {motif}")));
                    }
                }
                return Ok(None);
            }
        };
        let liste = |nom: &str,
                     ids: Option<Vec<i64>>|
         -> Result<std::collections::BTreeSet<i64>, AppError> {
            let ids = ids.unwrap_or_default();
            if ids.len() > MAX_GROUPES_MANUELS {
                return Err(AppError::Validation(format!(
                    "{nom} : au plus {MAX_GROUPES_MANUELS} identifiants (reçu {})",
                    ids.len()
                )));
            }
            Ok(ids.into_iter().collect())
        };
        let ouverts = liste("open", open)?;
        let fermes = liste("closed", closed)?;
        if let Some(id) = ouverts.intersection(&fermes).next() {
            return Err(AppError::Validation(format!(
                "open, closed : le groupe {id} ne peut être à la fois ouvert et fermé"
            )));
        }
        Ok(Some(Self {
            options: OptionsGroupes {
                niveau,
                position: subtotal_position.unwrap_or(PositionSousTotal::Titre),
                ouverts,
                fermes,
            },
        }))
    }

    /// Entrée REST : les chaînes de la requête. Refuse à l'analyse ce qui n'a
    /// pas la syntaxe attendue (`detailLevel` qui n'est ni un entier, ni `all`,
    /// ni `flat` — `2.5`, `ALL`, `FLAT`, vide —, `subtotalPosition` autre que `header` ou
    /// `footer`, un élément de liste qui n'est pas un entier, vide compris),
    /// puis valide par [`DemandeGroupes::depuis_valeurs`].
    pub fn depuis_requete(
        detail_level: Option<&str>,
        subtotal_position: Option<&str>,
        open: Option<&str>,
        closed: Option<&str>,
    ) -> Result<Option<Self>, AppError> {
        let niveau = detail_level
            .map(|v| match v {
                "all" => Ok(NiveauDemande::Tous),
                "flat" => Ok(NiveauDemande::APlat),
                _ => v.parse::<i64>().map(NiveauDemande::Niveau).map_err(|_| {
                    AppError::Validation(format!(
                        "detailLevel : attendu un entier de 1 à {NIVEAU_MAX}, « all » ou « flat » (reçu « {v} »)"
                    ))
                }),
            })
            .transpose()?;
        let position = subtotal_position
            .map(|v| match v {
                "header" => Ok(PositionSousTotal::Titre),
                "footer" => Ok(PositionSousTotal::Pied),
                _ => Err(AppError::Validation(format!(
                    "subtotalPosition : attendu « header » ou « footer » (reçu « {v} »)"
                ))),
            })
            .transpose()?;
        let liste = |nom: &str, v: Option<&str>| -> Result<Option<Vec<i64>>, AppError> {
            v.map(|v| {
                v.split(',')
                    .map(|e| {
                        e.trim().parse::<i64>().map_err(|_| {
                            AppError::Validation(format!(
                                "{nom} : « {} » n'est pas un identifiant entier",
                                e.trim()
                            ))
                        })
                    })
                    .collect()
            })
            .transpose()
        };
        Self::depuis_valeurs(
            niveau,
            position,
            liste("open", open)?,
            liste("closed", closed)?,
        )
    }
}

/// Demande du rapport des journaux.
#[derive(Debug, Clone, Copy)]
pub struct DemandeJournaux {
    /// La période.
    pub periode: DemandePeriode,
    /// Filtre sur un journal ; `None` : les cinq.
    pub journal: Option<Journal>,
}

/// Demande du grand livre — sans exercice : il franchit la borne d'exercice.
#[derive(Debug, Clone)]
pub struct DemandeGrandLivre {
    /// Première date.
    pub from: NaiveDate,
    /// Dernière date.
    pub to: NaiveDate,
    /// Comptes demandés, séparés par des virgules ; absent : ceux qui ont un
    /// mouvement ou un solde d'ouverture.
    pub account_ids: Option<String>,
    /// Rendre aussi les comptes sans mouvement **et** sans solde.
    pub include_zero: bool,
    /// Décalage de pagination (affichage seulement).
    pub offset: Option<i64>,
    /// Lignes par compte (affichage seulement ; défaut et plafond
    /// `MAX_LEDGER_LIMIT`). L'export n'a jamais de borne.
    pub limit: Option<i64>,
    /// Story 56-1 (D11) — l'écriture autour de laquelle rendre la page
    /// (affichage seulement ; voir `LedgerOptions::focus_entry_id`). L'export
    /// l'ignore.
    pub focus_entry_id: Option<i64>,
    /// Lire les justificatifs des écritures (`hasDocuments`), à l'affichage
    /// seulement : la route de l'écran le demande, l'export et l'outil MCP non
    /// (#1741).
    pub with_documents: bool,
}

/// Mode de période d'un rapport de projet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeProjet {
    /// Un exercice (`fiscal_year`) : `fiscal_year_id` requis.
    Exercice,
    /// Cumulé depuis l'origine (`cumulative`), borné par les dates du projet.
    Cumule,
}

/// Demande d'un rapport de projet.
#[derive(Debug, Clone, Copy)]
pub struct DemandeProjet {
    /// Projet ciblé, strictement positif.
    pub project_id: i64,
    /// Mode de période.
    pub mode: ModeProjet,
    /// Exercice — requis en mode [`ModeProjet::Exercice`].
    pub fiscal_year_id: Option<i64>,
    /// Début de période (mode exercice).
    pub period_start: Option<NaiveDate>,
    /// Fin de période (mode exercice).
    pub period_end: Option<NaiveDate>,
}

// ===========================================================================
// Le rapport, et sa trace
// ===========================================================================

/// Les détails d'une trace, selon la forme du rapport.
#[derive(Debug, Clone)]
enum DetailsTrace {
    /// Rapport à période (bilan, compte de résultat, balance, journaux).
    Periode {
        report_type: &'static str,
        fiscal_year_id: i64,
        period: ReportPeriod,
        journal_filter: Option<String>,
    },
    /// Grand livre.
    GrandLivre {
        period: LedgerPeriod,
        account_ids: Option<Vec<i64>>,
    },
    /// Balance âgée, arrêtée à `as_of`.
    BalanceAgee { as_of: NaiveDate },
    /// Rapport de projet.
    Projet {
        report_type: &'static str,
        project_id: i64,
        mode: ProjectPeriodMode,
    },
    /// Rapport d'une période de TVA (Story 83-1b, C-1-12) : le formulaire de
    /// décompte (`vat-form`), et ceux qui portent leur `report_type` (la
    /// concordance, 83-3a). Bornes **calendaires** de la période ; pas
    /// d'exercice : une période de TVA n'en est pas un.
    PeriodeTva {
        report_type: &'static str,
        year: i32,
        period: u32,
        period_start: NaiveDate,
        period_end: NaiveDate,
    },
}

/// Ce que rend un service de rapport : le contenu `T`, et de quoi écrire sa
/// trace pour l'usage `U`.
///
/// Le contenu **ne s'obtient que** par [`Rapport::afficher`] ou
/// [`Rapport::exporter`], qui écrivent la trace (règle R5). Les accesseurs
/// exposent, sans le contenu, ce qui nomme le fichier d'un export : la période
/// résolue, les bornes du grand livre, la date de la balance âgée — calculée une
/// fois, dans le service —, le mode d'un rapport de projet. Aucune `Lecture`
/// n'y est portée.
pub struct Rapport<T, U> {
    contenu: T,
    details: DetailsTrace,
    auteur: Auteur,
    usage: U,
}

/// L'auteur d'une trace : l'utilisateur, et d'où vient sa lecture (Story 33-7, #776).
#[derive(Debug, Clone, Copy)]
struct Auteur {
    user_id: i64,
    origine: OrigineTrace,
}

impl Auteur {
    fn de(acces: &ContexteAcces) -> Self {
        Self {
            user_id: acces.user_id(),
            origine: acces.origine_trace(),
        }
    }

    /// Le numéro de clé d'API, pour `actor_type` et `actor_api_key_id`. Une clé du
    /// serveur MCP n'en est pas une : elle paraît au nom de son créateur, et son numéro
    /// va au détail ([`Auteur::detail`]).
    fn cle_api(&self) -> Option<i64> {
        match self.origine {
            OrigineTrace::CleApi(id) => Some(id),
            OrigineTrace::Session | OrigineTrace::Mcp(_) => None,
        }
    }

    /// Le détail d'une trace, avec ce qu'il dit de son origine : rien pour une session
    /// ni pour une clé d'API, `channel` et `mcp_key_id` pour le serveur MCP.
    ///
    /// ⚠️ Un détail qui n'est pas un objet JSON est rendu tel quel, **sans** l'origine
    /// MCP : les dix appelants passent tous un `json!({…})`, et un appelant neuf qui
    /// passerait autre chose perdrait `channel` sans rien signaler.
    fn detail(&self, mut detail: serde_json::Value) -> serde_json::Value {
        if let (OrigineTrace::Mcp(id), Some(objet)) = (self.origine, detail.as_object_mut()) {
            objet.insert("channel".into(), serde_json::json!("mcp"));
            objet.insert("mcp_key_id".into(), serde_json::json!(id));
        }
        detail
    }
}

impl<T, U> Rapport<T, U> {
    /// Constructeur commun des dix services.
    fn nouveau(contenu: T, details: DetailsTrace, acces: &ContexteAcces, usage: U) -> Self {
        Self {
            contenu,
            details,
            auteur: Auteur::de(acces),
            usage,
        }
    }

    /// Période résolue (rapports à période ; projet en mode exercice : `None`,
    /// cf. [`Rapport::mode_projet`]).
    pub fn periode(&self) -> Option<&ReportPeriod> {
        match &self.details {
            DetailsTrace::Periode { period, .. } => Some(period),
            _ => None,
        }
    }

    /// Bornes du grand livre.
    pub fn bornes_grand_livre(&self) -> Option<&LedgerPeriod> {
        match &self.details {
            DetailsTrace::GrandLivre { period, .. } => Some(period),
            _ => None,
        }
    }

    /// Date d'arrêté de la balance âgée — celle du contenu et de la trace.
    pub fn as_of(&self) -> Option<NaiveDate> {
        match &self.details {
            DetailsTrace::BalanceAgee { as_of } => Some(*as_of),
            _ => None,
        }
    }

    /// Mode (et bornes) d'un rapport de projet.
    pub fn mode_projet(&self) -> Option<&ProjectPeriodMode> {
        match &self.details {
            DetailsTrace::Projet { mode, .. } => Some(mode),
            _ => None,
        }
    }
}

impl<T> Rapport<T, Affichage> {
    /// Écrit la trace de consultation sur la `Trace`, puis rend le contenu.
    pub async fn afficher(self, trace: &Trace) -> T {
        tracer(trace, self.auteur, &self.details, None).await;
        self.contenu
    }
}

impl<T> Rapport<T, Export> {
    /// Rend le contenu par `rendre`, **puis**, si le rendu a réussi, écrit la
    /// trace d'export sur la `Trace` : un rendu en échec ne laisse aucune trace.
    pub async fn exporter(
        self,
        trace: &Trace,
        rendre: impl FnOnce(&T) -> Result<Vec<u8>, AppError>,
    ) -> Result<Vec<u8>, AppError> {
        let corps = rendre(&self.contenu)?;
        tracer(trace, self.auteur, &self.details, Some(self.usage.0)).await;
        Ok(corps)
    }
}

/// L'aiguillage commun : selon la forme du rapport et l'usage, l'une des dix
/// fonctions d'audit.
async fn tracer(
    trace: &Trace,
    auteur: Auteur,
    details: &DetailsTrace,
    format: Option<FormatExport>,
) {
    match (details, format) {
        (
            DetailsTrace::Periode {
                report_type,
                fiscal_year_id,
                period,
                journal_filter,
            },
            None,
        ) => {
            emit_report_audit(
                trace,
                auteur,
                report_type,
                *fiscal_year_id,
                period.start_date,
                period.end_date,
                journal_filter.as_deref(),
            )
            .await
        }
        (
            DetailsTrace::Periode {
                report_type,
                fiscal_year_id,
                period,
                journal_filter,
            },
            Some(f),
        ) => {
            emit_report_export_audit(
                trace,
                auteur,
                report_type,
                f.as_str(),
                *fiscal_year_id,
                period.start_date,
                period.end_date,
                journal_filter.as_deref(),
            )
            .await
        }
        (
            DetailsTrace::GrandLivre {
                period,
                account_ids,
            },
            None,
        ) => {
            emit_ledger_audit(
                trace,
                auteur,
                period.from,
                period.to,
                account_ids.as_deref(),
            )
            .await
        }
        (
            DetailsTrace::GrandLivre {
                period,
                account_ids,
            },
            Some(f),
        ) => {
            emit_ledger_export_audit(
                trace,
                auteur,
                f.as_str(),
                period.from,
                period.to,
                account_ids.as_deref(),
            )
            .await
        }
        (DetailsTrace::BalanceAgee { as_of }, None) => {
            emit_aged_receivables_audit(trace, auteur, *as_of).await
        }
        (DetailsTrace::BalanceAgee { as_of }, Some(_)) => {
            emit_aged_receivables_export_audit(trace, auteur, *as_of).await
        }
        (
            DetailsTrace::Projet {
                report_type,
                project_id,
                mode,
            },
            None,
        ) => {
            emit_project_report_audit(trace, auteur, report_type, *project_id, mode.as_str()).await
        }
        (
            DetailsTrace::Projet {
                report_type,
                project_id,
                mode,
            },
            Some(f),
        ) => {
            emit_project_report_export_audit(
                trace,
                auteur,
                report_type,
                f.as_str(),
                *project_id,
                mode.as_str(),
            )
            .await
        }
        (
            DetailsTrace::PeriodeTva {
                report_type,
                year,
                period,
                period_start,
                period_end,
            },
            None,
        ) => {
            emit_vat_period_report_audit(
                trace,
                auteur,
                report_type,
                *year,
                *period,
                *period_start,
                *period_end,
            )
            .await
        }
        (
            DetailsTrace::PeriodeTva {
                report_type,
                year,
                period,
                period_start,
                period_end,
            },
            Some(f),
        ) => {
            emit_vat_period_report_export_audit(
                trace,
                auteur,
                report_type,
                f.as_str(),
                *year,
                *period,
                *period_start,
                *period_end,
            )
            .await
        }
    }
}

// ===========================================================================
// Les services
// ===========================================================================

/// Validation `fiscalYearId > 0` (Pass 1 ECH-06 + Pass 3 BH3-01).
///
/// Le parsing serde i64 accepte 0 et négatifs sans erreur. Ce check explicite
/// retourne 400 `VALIDATION_ERROR` en JSON (via `build_response` standard).
fn validate_fiscal_year_id(fiscal_year_id: i64) -> Result<(), AppError> {
    if fiscal_year_id <= 0 {
        return Err(AppError::Validation(format!(
            "fiscalYearId must be > 0 (got {fiscal_year_id})"
        )));
    }
    Ok(())
}

/// Découpe `accountIds`. Une entrée non numérique est un 400 : mieux vaut
/// refuser que rendre silencieusement le grand livre d'un autre périmètre.
fn parse_ledger_account_ids(raw: Option<&str>) -> Result<Option<Vec<i64>>, AppError> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let mut ids = Vec::new();
    for part in trimmed.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        let id: i64 = p.parse().map_err(|_| {
            AppError::Validation(format!("accountIds : « {p} » n'est pas un identifiant"))
        })?;
        if id <= 0 {
            return Err(AppError::Validation(format!(
                "accountIds : « {p} » n'est pas un identifiant"
            )));
        }
        ids.push(id);
    }
    Ok(if ids.is_empty() { None } else { Some(ids) })
}

/// Résout la période d'un rapport à période (après validation).
async fn resoudre_periode(
    acces: &ContexteAcces,
    lecture: &Lecture,
    demande: &DemandePeriode,
) -> Result<ReportPeriod, AppError> {
    Ok(ReportPeriod::resolve(
        lecture.pool(),
        acces.company_id(),
        demande.fiscal_year_id,
        demande.period_start,
        demande.period_end,
    )
    .await?)
}

/// Détails de trace d'un rapport à période.
fn details_periode(
    report_type: &'static str,
    demande: &DemandePeriode,
    period: &ReportPeriod,
    journal_filter: Option<String>,
) -> DetailsTrace {
    DetailsTrace::Periode {
        report_type,
        fiscal_year_id: demande.fiscal_year_id,
        period: period.clone(),
        journal_filter,
    }
}

/// Lit l'arbre des comptes de la société — **une seule** requête, archivés
/// compris (un groupe archivé dont un enfant porte un solde reste un groupe),
/// et seulement quand des groupes sont demandés (AC-10).
async fn arbre_des_comptes(
    acces: &ContexteAcces,
    lecture: &Lecture,
) -> Result<ArbreComptes, AppError> {
    let comptes = accounts::list_by_company(lecture.pool(), acces.company_id(), true).await?;
    Ok(ArbreComptes::depuis(&comptes))
}

/// Le bilan, sans groupes : [`bilan_par_groupes`] sans demande de groupes.
pub async fn bilan<U: Usage>(
    acces: &ContexteAcces,
    lecture: &Lecture,
    demande: DemandePeriode,
    usage: U,
) -> Result<Rapport<AvecGroupes<BalanceSheet, SectionsBilan>, U>, AppError> {
    bilan_par_groupes(acces, lecture, demande, None, usage).await
}

/// Le bilan, et, si `groupes` est donné, ses sections par groupes de comptes
/// (Story 46-1). Sans `groupes`, le contenu est le bilan seul — sérialisé à
/// l'octet comme avant (NFR-46-1) — et aucune requête n'est ajoutée.
pub async fn bilan_par_groupes<U: Usage>(
    acces: &ContexteAcces,
    lecture: &Lecture,
    demande: DemandePeriode,
    groupes: Option<DemandeGroupes>,
    usage: U,
) -> Result<Rapport<AvecGroupes<BalanceSheet, SectionsBilan>, U>, AppError> {
    acces.exiger(EXIGENCES_BILAN.pour(&usage))?;
    validate_fiscal_year_id(demande.fiscal_year_id)?;
    let period = resoudre_periode(acces, lecture, &demande).await?;
    let brut = generate_balance_sheet(lecture.pool(), acces.company_id(), &period).await?;
    // Toujours présenté (Story 47-3, R6) ; liens lus sans instantané commun avec
    // les soldes : un lien modifié entre les deux ne change qu'une présentation.
    let liens = accounts::mirror_links(lecture.pool(), acces.company_id()).await?;
    // La présentation miroir s'applique au bilan brut **avant** le regroupement
    // (Story 46-1 AC-9, fiche 47-3 § *Recâblage*, « miroir puis groupes ») : les
    // groupes se calculent sur les sections présentées, et la ligne d'un miroir
    // entre dans le groupe du miroir.
    let bilan = present_balance_sheet(brut, &liens);
    let contenu = match groupes {
        None => AvecGroupes::sans_groupes(bilan),
        Some(g) => AvecGroupes::bilan(bilan, &arbre_des_comptes(acces, lecture).await?, &g.options),
    };
    let details = details_periode("balance-sheet", &demande, &period, None);
    Ok(Rapport::nouveau(contenu, details, acces, usage))
}

/// Le compte de résultat, sans groupes : [`compte_de_resultat_par_groupes`]
/// sans demande de groupes.
pub async fn compte_de_resultat<U: Usage>(
    acces: &ContexteAcces,
    lecture: &Lecture,
    demande: DemandePeriode,
    usage: U,
) -> Result<Rapport<AvecGroupes<IncomeStatement, SectionsResultat>, U>, AppError> {
    compte_de_resultat_par_groupes(acces, lecture, demande, None, usage).await
}

/// Le compte de résultat, et, si `groupes` est donné, ses sections par groupes
/// de comptes (Story 46-1) ; même régime que [`bilan_par_groupes`].
pub async fn compte_de_resultat_par_groupes<U: Usage>(
    acces: &ContexteAcces,
    lecture: &Lecture,
    demande: DemandePeriode,
    groupes: Option<DemandeGroupes>,
    usage: U,
) -> Result<Rapport<AvecGroupes<IncomeStatement, SectionsResultat>, U>, AppError> {
    acces.exiger(EXIGENCES_COMPTE_DE_RESULTAT.pour(&usage))?;
    validate_fiscal_year_id(demande.fiscal_year_id)?;
    let period = resoudre_periode(acces, lecture, &demande).await?;
    let brut = generate_income_statement(lecture.pool(), acces.company_id(), &period).await?;
    let liens = accounts::mirror_links(lecture.pool(), acces.company_id()).await?;
    // Présentation miroir avant le regroupement (Story 46-1 AC-9, fiche 47-3
    // § *Recâblage*) : les groupes se calculent sur les sections présentées.
    let resultat = present_income_statement(brut, &liens);
    let contenu = match groupes {
        None => AvecGroupes::sans_groupes(resultat),
        Some(g) => AvecGroupes::compte_de_resultat(
            resultat,
            &arbre_des_comptes(acces, lecture).await?,
            &g.options,
        ),
    };
    let details = details_periode("income-statement", &demande, &period, None);
    Ok(Rapport::nouveau(contenu, details, acces, usage))
}

/// La balance des comptes, sans groupes : [`balance_par_groupes`] sans
/// demande de groupes.
pub async fn balance<U: Usage>(
    acces: &ContexteAcces,
    lecture: &Lecture,
    demande: DemandePeriode,
    usage: U,
) -> Result<Rapport<AvecGroupes<TrialBalance, Vec<LigneBalanceGroupee>>, U>, AppError> {
    balance_par_groupes(acces, lecture, demande, None, usage).await
}

/// La balance des comptes, et, si `groupes` est donné, ses lignes par groupes
/// de comptes (Story 46-6a ; la nature débitrice ou créditrice pour partition) ;
/// même régime que [`bilan_par_groupes`] : sans `groupes`, la balance seule,
/// à l'octet, et aucune requête de plus.
pub async fn balance_par_groupes<U: Usage>(
    acces: &ContexteAcces,
    lecture: &Lecture,
    demande: DemandePeriode,
    groupes: Option<DemandeGroupes>,
    usage: U,
) -> Result<Rapport<AvecGroupes<TrialBalance, Vec<LigneBalanceGroupee>>, U>, AppError> {
    acces.exiger(EXIGENCES_BALANCE.pour(&usage))?;
    validate_fiscal_year_id(demande.fiscal_year_id)?;
    let period = resoudre_periode(acces, lecture, &demande).await?;
    let balance = generate_trial_balance(lecture.pool(), acces.company_id(), &period).await?;
    let contenu = match groupes {
        None => AvecGroupes::sans_groupes(balance),
        Some(g) => AvecGroupes::balance(
            balance,
            &arbre_des_comptes(acces, lecture).await?,
            &g.options,
        ),
    };
    let details = details_periode("trial-balance", &demande, &period, None);
    Ok(Rapport::nouveau(contenu, details, acces, usage))
}

/// Les journaux (cinq sections, ou un seul journal filtré).
pub async fn journaux<U: Usage>(
    acces: &ContexteAcces,
    lecture: &Lecture,
    demande: DemandeJournaux,
    usage: U,
) -> Result<Rapport<JournalReport, U>, AppError> {
    acces.exiger(EXIGENCES_JOURNAUX.pour(&usage))?;
    validate_fiscal_year_id(demande.periode.fiscal_year_id)?;
    let period = resoudre_periode(acces, lecture, &demande.periode).await?;
    // #1741 : les justificatifs ne sont lus que pour l'écran.
    let with_documents = usage.format_export().is_none();
    let contenu = generate_journal_report(
        lecture.pool(),
        acces.company_id(),
        &period,
        demande.journal,
        with_documents,
    )
    .await?;
    let journal_filter = demande.journal.map(|j| j.as_str().to_string());
    let details = details_periode("journals", &demande.periode, &period, journal_filter);
    Ok(Rapport::nouveau(contenu, details, acces, usage))
}

/// Story 83-1b (AC-6, AC-7, D-1b-1) — le formulaire de décompte de la TVA d'une
/// période, **tracé** : générique sur l'usage dès cette story (l'affichage
/// trace `report.generated`, l'export `report.exported` avec son format ;
/// `report_type` `vat-form`, bornes calendaires de la période).
///
/// Exige `EXIGENCES_FORMULAIRE_TVA` pour l'usage, puis lit et calcule par
/// [`formulaire_tva`](crate::services::formulaire_tva::formulaire_tva) (aucun
/// chiffre recalculé ici). `year` est déjà contrôlée par le handler ; `period`
/// est le segment brut du chemin.
pub async fn formulaire_tva_rapport<U: Usage>(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
    period: &str,
    usage: U,
) -> Result<Rapport<kesh_core::accounting::vat_form::FormulaireTva, U>, AppError> {
    acces.exiger(EXIGENCES_FORMULAIRE_TVA.pour(&usage))?;
    let contenu =
        crate::services::formulaire_tva::formulaire_tva(acces, lecture, year, period).await?;
    let details = DetailsTrace::PeriodeTva {
        report_type: "vat-form",
        year: contenu.period.year,
        period: contenu.period.number,
        period_start: contenu.period.calendar_from,
        period_end: contenu.period.calendar_till,
    };
    Ok(Rapport::nouveau(contenu, details, acces, usage))
}

/// Story 83-3a (AC-10) — la concordance de la TVA d'une période, **tracée** :
/// affichage seul (la concordance n'a pas d'export), trace `report.generated`,
/// `report_type` `vat-concordance`, bornes calendaires de la période.
///
/// Exige `EXIGENCES_FORMULAIRE_TVA.affichage`, puis lit et calcule par
/// [`concordance_tva`](crate::services::concordance_tva::concordance_tva) (un
/// seul instantané de lecture). `year` est déjà contrôlée par le handler ;
/// `period` est le segment brut du chemin.
pub async fn concordance_tva_rapport(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
    period: &str,
    usage: Affichage,
) -> Result<Rapport<kesh_core::accounting::vat_concordance::ConcordanceTva, Affichage>, AppError> {
    acces.exiger(EXIGENCES_FORMULAIRE_TVA.pour(&usage))?;
    let contenu =
        crate::services::concordance_tva::concordance_tva(acces, lecture, year, period).await?;
    let details = DetailsTrace::PeriodeTva {
        report_type: "vat-concordance",
        year: contenu.period.year,
        period: contenu.period.number,
        period_start: contenu.period.calendar_from,
        period_end: contenu.period.calendar_till,
    };
    Ok(Rapport::nouveau(contenu, details, acces, usage))
}

/// Le grand livre — deux régimes : l'affichage lit `offset` et borne `limit`
/// (défaut et plafond `MAX_LEDGER_LIMIT`) ; l'export rend le livre **entier**
/// (`offset` 0, aucune borne, `focus_entry_id` ignoré) : un export tronqué
/// n'aurait aucune valeur probante.
pub async fn grand_livre<U: Usage>(
    acces: &ContexteAcces,
    lecture: &Lecture,
    demande: DemandeGrandLivre,
    usage: U,
) -> Result<Rapport<GeneralLedger, U>, AppError> {
    acces.exiger(EXIGENCES_GRAND_LIVRE.pour(&usage))?;
    let period = LedgerPeriod::new(demande.from, demande.to)?;
    let account_ids = parse_ledger_account_ids(demande.account_ids.as_deref())?;
    let (offset, limit, focus_entry_id) = match usage.format_export() {
        // Écran : le défaut est le plafond.
        None => (
            demande.offset.unwrap_or(0),
            Some(demande.limit.unwrap_or(MAX_LEDGER_LIMIT)),
            demande.focus_entry_id,
        ),
        // Export : `None` = aucune borne, ni fenêtre (le livre entier).
        Some(_) => (0, None, None),
    };
    // #1741 : jamais à l'export, et à l'écran seulement sur demande.
    let with_documents = usage.format_export().is_none() && demande.with_documents;
    let options = LedgerOptions {
        with_documents,
        account_ids,
        include_zero: demande.include_zero,
        offset,
        limit,
        focus_entry_id,
    };
    let contenu =
        generate_general_ledger(lecture.pool(), acces.company_id(), &period, &options).await?;
    let details = DetailsTrace::GrandLivre {
        period,
        account_ids: options.account_ids,
    };
    Ok(Rapport::nouveau(contenu, details, acces, usage))
}

/// La balance âgée des débiteurs, arrêtée à la date du jour de Zurich (l'horloge
/// de la `Lecture`, Story 35-5b, #929) — date lue **une fois**, ici : le
/// contenu, la trace et le nom de fichier portent la même.
pub async fn balance_agee<U: Usage>(
    acces: &ContexteAcces,
    lecture: &Lecture,
    usage: U,
) -> Result<Rapport<AgedReceivables, U>, AppError> {
    acces.exiger(EXIGENCES_BALANCE_AGEE.pour(&usage))?;
    let as_of = lecture.aujourd_hui();
    let contenu = generate_aged_receivables(lecture.pool(), acces.company_id(), as_of).await?;
    let details = DetailsTrace::BalanceAgee { as_of };
    Ok(Rapport::nouveau(contenu, details, acces, usage))
}

/// Résout `(scope, ProjectPeriodMode)` d'un rapport de projet. Valide
/// `project_id > 0` et, en mode exercice, la présence de `fiscalYearId` — dans
/// l'ordre d'aujourd'hui (le projet est lu avant la validation de l'exercice).
async fn resoudre_projet(
    acces: &ContexteAcces,
    lecture: &Lecture,
    demande: &DemandeProjet,
) -> Result<(ProjectReportScope, ProjectPeriodMode), AppError> {
    let company_id = acces.company_id();
    if demande.project_id <= 0 {
        return Err(AppError::Validation(
            "projectId doit être strictement positif".into(),
        ));
    }
    let scope = resolve_scope(lecture.pool(), company_id, demande.project_id).await?;

    let mode = match demande.mode {
        ModeProjet::Exercice => {
            let fy_id = demande.fiscal_year_id.ok_or_else(|| {
                AppError::Validation("fiscalYearId requis en mode fiscal_year".into())
            })?;
            validate_fiscal_year_id(fy_id)?;
            let period = ReportPeriod::resolve(
                lecture.pool(),
                company_id,
                fy_id,
                demande.period_start,
                demande.period_end,
            )
            .await?;
            ProjectPeriodMode::FiscalYear { period }
        }
        ModeProjet::Cumule => {
            // Borne haute = date de fin du projet si définie, sinon la date du
            // jour de Zurich, lue sur l'horloge de la `Lecture` (Story 35-5b).
            //
            // Note (Pass 3 Opus, DC4) : les bornes proviennent du projet **ciblé**
            // (racine du scope). Pour un rapport racine agrégeant des sous-projets,
            // les écritures d'un sous-projet hors de la fenêtre de dates de la racine
            // sont donc exclues — comportement voulu (« borné par les dates du
            // projet »). Une racine sans start_date (cas courant) ⇒ pas de borne
            // basse (`entry_date <= end`), donc tous les enfants sont inclus.
            let today = lecture.aujourd_hui();
            let end = scope.root.end_date.unwrap_or(today);
            ProjectPeriodMode::Cumulative {
                start: scope.root.start_date,
                end,
            }
        }
    };
    Ok((scope, mode))
}

/// Les dépenses par projet.
pub async fn depenses_projet<U: Usage>(
    acces: &ContexteAcces,
    lecture: &Lecture,
    demande: DemandeProjet,
    usage: U,
) -> Result<Rapport<ProjectExpensesReport, U>, AppError> {
    acces.exiger(EXIGENCES_DEPENSES_PROJET.pour(&usage))?;
    let (scope, mode) = resoudre_projet(acces, lecture, &demande).await?;
    let contenu =
        generate_project_expenses(lecture.pool(), acces.company_id(), &scope, &mode).await?;
    let details = DetailsTrace::Projet {
        report_type: "project-expenses",
        project_id: demande.project_id,
        mode,
    };
    Ok(Rapport::nouveau(contenu, details, acces, usage))
}

/// Le rendement par projet.
pub async fn rendement_projet<U: Usage>(
    acces: &ContexteAcces,
    lecture: &Lecture,
    demande: DemandeProjet,
    usage: U,
) -> Result<Rapport<ProjectReturnReport, U>, AppError> {
    acces.exiger(EXIGENCES_RENDEMENT_PROJET.pour(&usage))?;
    let (scope, mode) = resoudre_projet(acces, lecture, &demande).await?;
    let contenu =
        generate_project_return(lecture.pool(), acces.company_id(), &scope, &mode).await?;
    let details = DetailsTrace::Projet {
        report_type: "project-return",
        project_id: demande.project_id,
        mode,
    };
    Ok(Rapport::nouveau(contenu, details, acces, usage))
}

/// Nom et `accounting_language` de la société du contexte — ce que le handler
/// met en forme en contexte PDF et en nom de fichier d'un export.
///
/// **Scoping multi-tenant** (Pass 1 code-review H5) : `company_id` est celui du
/// contexte, établi par le middleware d'authentification depuis le claim JWT
/// signé ; il n'y a donc pas d'IDOR ici tant que le JWT guard est sain
/// (Limitations L13).
pub async fn identite_societe(
    acces: &ContexteAcces,
    lecture: &Lecture,
) -> Result<(String, String), AppError> {
    acces.exiger(EXIGENCE_IDENTITE_SOCIETE)?;
    let row: (String, String) =
        sqlx::query_as("SELECT name, accounting_language FROM companies WHERE id = ?")
            .bind(acces.company_id())
            .fetch_one(lecture.pool())
            .await
            .map_err(kesh_db::errors::map_db_error)?;
    Ok(row)
}

/// Exigence de [`synthese_accueil`] : tous rôles (les droits des rapports) ;
/// jamais servie au MCP (C-e332-11 : ouvrir un outil est une décision à part).
pub const EXIGENCE_SYNTHESE_ACCUEIL: Exigence = Exigence {
    role_api: Role::Consultation,
    portee_mcp: None,
};

/// La synthèse des graphiques de l'accueil (Story 33-3a, #918) : sans paramètre,
/// l'exercice ouvert à la date du jour ; avec `fiscal_year_id`, cet exercice (clos
/// ou non, passé ou à venir ; `404` s'il est inconnu ou d'une autre société) ; avec
/// `default_fiscal_year`, celui du jour (clos ou non), sinon le dernier terminé
/// (Story 95-5, #1951). Les deux ensemble : `400`.
///
/// Une lecture **sans trace**, qui rend directement (règle R5) : l'accueil se
/// charge à chaque visite, une trace par visite noierait le journal, et les trois
/// tuiles n'en écrivent aucune (C-e332-11). La date est celle du jour à Zurich,
/// lue sur l'horloge de la `Lecture` (Story 35-5b, #929) : à 00 h 30 le 1er
/// janvier, l'accueil lit le nouvel exercice.
pub async fn synthese_accueil(
    acces: &ContexteAcces,
    lecture: &Lecture,
    fiscal_year_id: Option<i64>,
    default_fiscal_year: bool,
) -> Result<HomepageSummary, AppError> {
    acces.exiger(EXIGENCE_SYNTHESE_ACCUEIL)?;
    // Les refus d'abord, avant toute lecture : deux demandes d'exercice qui se
    // contredisent ne se tranchent pas, et un identifiant ≤ 0 est une erreur de forme.
    let choice = match (fiscal_year_id, default_fiscal_year) {
        (Some(_), true) => {
            return Err(AppError::Validation(
                "defaultFiscalYear=true et fiscalYearId s'excluent".into(),
            ));
        }
        (Some(id), false) => {
            validate_fiscal_year_id(id)?;
            FiscalYearChoice::ById(id)
        }
        (None, true) => FiscalYearChoice::Default,
        (None, false) => FiscalYearChoice::OpenCovering,
    };
    let today = lecture.aujourd_hui();
    Ok(generate_homepage_summary_for(lecture.pool(), acces.company_id(), today, choice).await?)
}

/// Exigence de [`resume_compte`] : tous rôles (les droits des rapports) ;
/// jamais servie au MCP (Story 74-4a, D6 : ouvrir un outil est une décision à
/// part, comme pour la synthèse de l'accueil).
pub const EXIGENCE_RESUME_COMPTE: Exigence = Exigence {
    role_api: Role::Consultation,
    portee_mcp: None,
};

/// Le résumé d'un compte à une date, pour la bulle d'information « i » (Story
/// 74-4a) : nom, solde d'ouverture de l'exercice en cours à la date, solde à la
/// date, cinq derniers mouvements ([`kesh_report::account_summary`]).
///
/// Une lecture **sans trace**, qui rend directement (règle R5), sur le
/// précédent de [`synthese_accueil`] : une bulle s'ouvre d'un clic, une trace
/// par bulle noierait le journal ; le grand livre qu'elle ouvre trace, lui. Sans
/// `date`, la date du jour à Zurich (horloge de la `Lecture`). Compte inconnu ou
/// d'une autre société : `404`.
pub async fn resume_compte(
    acces: &ContexteAcces,
    lecture: &Lecture,
    account_id: i64,
    date: Option<NaiveDate>,
) -> Result<AccountSummary, AppError> {
    acces.exiger(EXIGENCE_RESUME_COMPTE)?;
    let date = date.unwrap_or_else(|| lecture.aujourd_hui());
    generate_account_summary(lecture.pool(), acces.company_id(), account_id, date)
        .await?
        .ok_or(AppError::Database(kesh_db::errors::DbError::NotFound))
}

// ===========================================================================
// La trace — dix fonctions d'audit, sur la `Trace`
// ===========================================================================

/// Story 21-7 — audit best-effort génération balance âgée (as_of, pas de période).
/// Bespoke (ne réutilise pas `emit_report_audit`, signature période).
async fn emit_aged_receivables_audit(trace: &Trace, auteur: Auteur, as_of: NaiveDate) {
    let result = async {
        let mut tx = trace
            .pool()
            .begin()
            .await
            .map_err(kesh_db::errors::map_db_error)?;
        kesh_db::repositories::audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::for_actor(
                auteur.user_id,
                auteur.cle_api(),
                "report.generated",
                "report",
                AUDIT_ENTITY_ID_NONE,
                Some(auteur.detail(serde_json::json!({
                    "report_type": "aged-receivables",
                    "as_of": as_of.format("%Y-%m-%d").to_string(),
                }))),
            ),
        )
        .await?;
        tx.commit().await.map_err(kesh_db::errors::map_db_error)?;
        Ok::<(), kesh_db::errors::DbError>(())
    }
    .await;
    if let Err(e) = result {
        tracing::warn!(error = ?e, user_id = auteur.user_id, "audit insert failed (report.generated aged) — non-blocking");
    }
}

/// Story 21-7 — audit best-effort export balance âgée (CSV).
async fn emit_aged_receivables_export_audit(trace: &Trace, auteur: Auteur, as_of: NaiveDate) {
    let result = async {
        let mut tx = trace
            .pool()
            .begin()
            .await
            .map_err(kesh_db::errors::map_db_error)?;
        kesh_db::repositories::audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::for_actor(
                auteur.user_id,
                auteur.cle_api(),
                "report.exported",
                "report",
                AUDIT_ENTITY_ID_NONE,
                Some(auteur.detail(serde_json::json!({
                    "report_type": "aged-receivables",
                    "format": "csv",
                    "as_of": as_of.format("%Y-%m-%d").to_string(),
                }))),
            ),
        )
        .await?;
        tx.commit().await.map_err(kesh_db::errors::map_db_error)?;
        Ok::<(), kesh_db::errors::DbError>(())
    }
    .await;
    if let Err(e) = result {
        tracing::warn!(error = ?e, user_id = auteur.user_id, "audit insert failed (report.exported aged) — non-blocking");
    }
}

/// Trace la consultation du grand livre.
///
/// Audit distinct de [`emit_report_audit`] : celui-ci exige un `fiscal_year_id`,
/// que le grand livre n'a pas — il franchit les exercices.
async fn emit_ledger_audit(
    trace: &Trace,
    auteur: Auteur,
    from: NaiveDate,
    to: NaiveDate,
    account_ids: Option<&[i64]>,
) {
    let result = async {
        let mut tx = trace
            .pool()
            .begin()
            .await
            .map_err(kesh_db::errors::map_db_error)?;
        kesh_db::repositories::audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::for_actor(
                auteur.user_id,
                auteur.cle_api(),
                "report.generated",
                "report",
                AUDIT_ENTITY_ID_NONE,
                Some(auteur.detail(serde_json::json!({
                    "report_type": "general-ledger",
                    "period_start": from.format("%Y-%m-%d").to_string(),
                    "period_end": to.format("%Y-%m-%d").to_string(),
                    "account_ids": account_ids,
                }))),
            ),
        )
        .await?;
        tx.commit().await.map_err(kesh_db::errors::map_db_error)?;
        Ok::<(), kesh_db::errors::DbError>(())
    }
    .await;

    if let Err(e) = result {
        tracing::warn!(error = %e, "audit report.generated (general-ledger) non enregistré");
    }
}

/// Trace l'export du grand livre (Story 33-7, #729) : `report.exported`, avec son
/// format, comme les autres exports ; distincte de [`emit_ledger_audit`], la
/// consultation.
async fn emit_ledger_export_audit(
    trace: &Trace,
    auteur: Auteur,
    format: &str,
    from: NaiveDate,
    to: NaiveDate,
    account_ids: Option<&[i64]>,
) {
    let result = async {
        let mut tx = trace
            .pool()
            .begin()
            .await
            .map_err(kesh_db::errors::map_db_error)?;
        kesh_db::repositories::audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::for_actor(
                auteur.user_id,
                auteur.cle_api(),
                "report.exported",
                "report",
                AUDIT_ENTITY_ID_NONE,
                Some(auteur.detail(serde_json::json!({
                    "report_type": "general-ledger",
                    "format": format,
                    "period_start": from.format("%Y-%m-%d").to_string(),
                    "period_end": to.format("%Y-%m-%d").to_string(),
                    "account_ids": account_ids,
                }))),
            ),
        )
        .await?;
        tx.commit().await.map_err(kesh_db::errors::map_db_error)?;
        Ok::<(), kesh_db::errors::DbError>(())
    }
    .await;

    if let Err(e) = result {
        tracing::warn!(error = %e, format, "audit report.exported (general-ledger) non enregistré");
    }
}

/// Audit log `report.generated` — best-effort (Pass 1 ECH-15).
///
/// Pattern strict : log `warn!` sur erreur, ne JAMAIS faire échouer la réponse rapport.
///
/// ## Convention projet — `audit_log.details_json` JSON keys
///
/// **Snake_case obligatoire** pour les clés JSON de `details_json` (cohérent SQL
/// JSON path `details_json->>'$.field_name'` future-proof, AC #23 Story 9-2b
/// explicite). Les autres surfaces API restent **camelCase** par convention
/// REST/JS :
///
/// | Surface | Convention | Exemple |
/// |---|---|---|
/// | Query params HTTP URL | camelCase | `?fiscalYearId=...&periodStart=...` |
/// | Request/Response body HTTP | camelCase (via `#[serde(rename_all = "camelCase")]`) | `{"reportType": "..."}` |
/// | `AppError.details` HTTP error body | camelCase | `{"details": {"fiscalYearId": ...}}` (cf. `errors.rs`) |
/// | Frontend `metadata.json` | camelCase | `{"keshVersion", "exportDate"}` |
/// | **`audit_log.details_json` (serveur)** | **snake_case** | `{"report_type", "fiscal_year_id"}` |
///
/// **Référence canonique** : `emit_global_export_audit` (Story 9-2b
/// `crates/kesh-api/src/routes/exports.rs`) — premier `emit_*_audit` snake_case.
/// Migration camelCase → snake_case appliquée 2026-05-18 Story 9-5-2 pour
/// `emit_report_audit` (Story 9-1) + `emit_report_export_audit` (Story 9-2a).
/// Référence pour futures fonctions audit Epic 10+ (`vat.calculated`,
/// `payment.created`, etc.).
async fn emit_report_audit(
    trace: &Trace,
    auteur: Auteur,
    report_type: &str,
    fiscal_year_id: i64,
    period_start: NaiveDate,
    period_end: NaiveDate,
    journal_filter: Option<&str>,
) {
    let result = async {
        let mut tx = trace
            .pool()
            .begin()
            .await
            .map_err(kesh_db::errors::map_db_error)?;
        kesh_db::repositories::audit_log::insert_in_tx(
            &mut tx,
            // Story 9-5-2 (Epic 9.5) — clés snake_case pour cohérence SQL JSON
            // path `details_json->>'$.field_name'` future-proof.
            NewAuditLogEntry::for_actor(
                auteur.user_id,
                auteur.cle_api(),
                "report.generated",
                "report",
                AUDIT_ENTITY_ID_NONE,
                Some(auteur.detail(serde_json::json!({
                    "report_type": report_type,
                    "fiscal_year_id": fiscal_year_id,
                    "period_start": period_start.format("%Y-%m-%d").to_string(),
                    "period_end": period_end.format("%Y-%m-%d").to_string(),
                    "journal_filter": journal_filter,
                }))),
            ),
        )
        .await?;
        tx.commit().await.map_err(kesh_db::errors::map_db_error)?;
        Ok::<(), kesh_db::errors::DbError>(())
    }
    .await;

    if let Err(e) = result {
        tracing::warn!(
            error = ?e,
            user_id = auteur.user_id,
            report_type,
            fiscal_year_id,
            "audit insert failed (report.generated) — non-blocking"
        );
    }
}

/// Story 9-2a — audit log `report.exported` (best-effort, distinct de
/// `report.generated` pour faciliter les requêtes audit — Pass 1 BH-M2).
///
/// Fonction **séparée** de `emit_report_audit` — la modifier briserait les
/// 4 callers Story 9-1.
#[allow(clippy::too_many_arguments)]
async fn emit_report_export_audit(
    trace: &Trace,
    auteur: Auteur,
    report_type: &str,
    format: &str,
    fiscal_year_id: i64,
    period_start: NaiveDate,
    period_end: NaiveDate,
    journal_filter: Option<&str>,
) {
    let result = async {
        let mut tx = trace
            .pool()
            .begin()
            .await
            .map_err(kesh_db::errors::map_db_error)?;
        kesh_db::repositories::audit_log::insert_in_tx(
            &mut tx,
            // Story 9-5-2 (Epic 9.5) — clés snake_case.
            NewAuditLogEntry::for_actor(
                auteur.user_id,
                auteur.cle_api(),
                "report.exported",
                "report",
                AUDIT_ENTITY_ID_NONE,
                Some(auteur.detail(serde_json::json!({
                    "report_type": report_type,
                    "format": format,
                    "fiscal_year_id": fiscal_year_id,
                    "period_start": period_start.format("%Y-%m-%d").to_string(),
                    "period_end": period_end.format("%Y-%m-%d").to_string(),
                    "journal_filter": journal_filter,
                }))),
            ),
        )
        .await?;
        tx.commit().await.map_err(kesh_db::errors::map_db_error)?;
        Ok::<(), kesh_db::errors::DbError>(())
    }
    .await;

    if let Err(e) = result {
        tracing::warn!(
            error = ?e,
            user_id = auteur.user_id,
            report_type,
            format,
            fiscal_year_id,
            "audit insert failed (report.exported) — non-blocking"
        );
    }
}

/// Story 19-6a — audit best-effort génération d'un rapport projet.
async fn emit_project_report_audit(
    trace: &Trace,
    auteur: Auteur,
    report_type: &str,
    project_id: i64,
    mode: &str,
) {
    let result = async {
        let mut tx = trace
            .pool()
            .begin()
            .await
            .map_err(kesh_db::errors::map_db_error)?;
        kesh_db::repositories::audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::for_actor(
                auteur.user_id,
                auteur.cle_api(),
                "report.generated",
                "report",
                AUDIT_ENTITY_ID_NONE,
                Some(auteur.detail(serde_json::json!({
                    "report_type": report_type,
                    "project_id": project_id,
                    "mode": mode,
                }))),
            ),
        )
        .await?;
        tx.commit().await.map_err(kesh_db::errors::map_db_error)?;
        Ok::<(), kesh_db::errors::DbError>(())
    }
    .await;
    if let Err(e) = result {
        tracing::warn!(error = ?e, user_id = auteur.user_id, report_type, project_id, "audit insert failed (report.generated project) — non-blocking");
    }
}

/// Story 19-6a — audit best-effort export d'un rapport projet.
async fn emit_project_report_export_audit(
    trace: &Trace,
    auteur: Auteur,
    report_type: &str,
    format: &str,
    project_id: i64,
    mode: &str,
) {
    let result = async {
        let mut tx = trace
            .pool()
            .begin()
            .await
            .map_err(kesh_db::errors::map_db_error)?;
        kesh_db::repositories::audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::for_actor(
                auteur.user_id,
                auteur.cle_api(),
                "report.exported",
                "report",
                AUDIT_ENTITY_ID_NONE,
                Some(auteur.detail(serde_json::json!({
                    "report_type": report_type,
                    "format": format,
                    "project_id": project_id,
                    "mode": mode,
                }))),
            ),
        )
        .await?;
        tx.commit().await.map_err(kesh_db::errors::map_db_error)?;
        Ok::<(), kesh_db::errors::DbError>(())
    }
    .await;
    if let Err(e) = result {
        tracing::warn!(error = ?e, user_id = auteur.user_id, report_type, format, project_id, "audit insert failed (report.exported project) — non-blocking");
    }
}

/// Le détail d'une trace de période de TVA (Story 83-1b, C-1-12) : clés
/// snake_case, bornes **calendaires**, pas d'exercice ; `format` en export.
fn details_periode_tva(
    report_type: &str,
    format: Option<&str>,
    year: i32,
    period: u32,
    period_start: NaiveDate,
    period_end: NaiveDate,
) -> serde_json::Value {
    let mut details = serde_json::json!({
        "report_type": report_type,
        "year": year,
        "period": period,
        "period_start": period_start.format("%Y-%m-%d").to_string(),
        "period_end": period_end.format("%Y-%m-%d").to_string(),
    });
    if let Some(f) = format {
        details["format"] = serde_json::json!(f);
    }
    details
}

/// Story 83-1b (AC-7) — audit best-effort `report.generated` d'un rapport de
/// période de TVA (le formulaire de décompte).
async fn emit_vat_period_report_audit(
    trace: &Trace,
    auteur: Auteur,
    report_type: &str,
    year: i32,
    period: u32,
    period_start: NaiveDate,
    period_end: NaiveDate,
) {
    let result = async {
        let mut tx = trace
            .pool()
            .begin()
            .await
            .map_err(kesh_db::errors::map_db_error)?;
        kesh_db::repositories::audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::for_actor(
                auteur.user_id,
                auteur.cle_api(),
                "report.generated",
                "report",
                AUDIT_ENTITY_ID_NONE,
                Some(auteur.detail(details_periode_tva(
                    report_type,
                    None,
                    year,
                    period,
                    period_start,
                    period_end,
                ))),
            ),
        )
        .await?;
        tx.commit().await.map_err(kesh_db::errors::map_db_error)?;
        Ok::<(), kesh_db::errors::DbError>(())
    }
    .await;
    if let Err(e) = result {
        tracing::warn!(error = ?e, user_id = auteur.user_id, report_type, year, period, "audit insert failed (report.generated vat period) — non-blocking");
    }
}

/// Story 83-1b (AC-6) — audit best-effort `report.exported` d'un rapport de
/// période de TVA, avec son format (l'export du formulaire est monté par la
/// story qui écrit le PDF et le CSV).
#[allow(clippy::too_many_arguments)]
async fn emit_vat_period_report_export_audit(
    trace: &Trace,
    auteur: Auteur,
    report_type: &str,
    format: &str,
    year: i32,
    period: u32,
    period_start: NaiveDate,
    period_end: NaiveDate,
) {
    let result = async {
        let mut tx = trace
            .pool()
            .begin()
            .await
            .map_err(kesh_db::errors::map_db_error)?;
        kesh_db::repositories::audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::for_actor(
                auteur.user_id,
                auteur.cle_api(),
                "report.exported",
                "report",
                AUDIT_ENTITY_ID_NONE,
                Some(auteur.detail(details_periode_tva(
                    report_type,
                    Some(format),
                    year,
                    period,
                    period_start,
                    period_end,
                ))),
            ),
        )
        .await?;
        tx.commit().await.map_err(kesh_db::errors::map_db_error)?;
        Ok::<(), kesh_db::errors::DbError>(())
    }
    .await;
    if let Err(e) = result {
        tracing::warn!(error = ?e, user_id = auteur.user_id, report_type, format, year, period, "audit insert failed (report.exported vat period) — non-blocking");
    }
}

/// Story 83-5b (C-5b-15) — ce que la trace d'un fichier XML du décompte ajoute
/// aux clés de l'export du formulaire : le type de dépôt, l'arrondi et le 500
/// du fichier. Bornes **calendaires** de la période (`period_start`,
/// `period_end`), au même sens que l'affichage et les exports PDF et CSV.
#[derive(Debug, Clone)]
pub struct DetailsExportXml {
    pub year: i32,
    pub period: u32,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub submission_type: u8,
    pub rounding: &'static str,
    pub payable_tax: String,
    /// Story 86-9 — les lignes non comptées que l'utilisateur a confirmées ; vide
    /// quand il n'y en a pas (rien n'est alors ajouté à la trace).
    pub lines_not_counted: Vec<AvertissementInstantane>,
}

/// Story 86-9 — ajoute à une trace d'audit la confirmation des lignes que Kesh ne
/// compte pas, ces lignes, et ce que leur omission fait au chiffre d'affaires
/// déclaré. Commune au dépôt (`vat_return.filed`) et au fichier XML d'une période
/// (`report.exported`). Sans ligne, rien n'est ajouté.
pub fn tracer_les_lignes_non_comptees<'a>(
    details: &mut serde_json::Value,
    lignes: impl IntoIterator<Item = &'a AvertissementInstantane>,
) {
    let lignes: Vec<_> = lignes.into_iter().collect();
    if lignes.is_empty() {
        return;
    }
    let o = OmissionDuChiffreDAffaires::des_ecarts(lignes.iter().map(|w| w.turnover_gap));
    details["lines_not_counted_acknowledged"] = serde_json::json!(true);
    details["turnover_too_low"] = serde_json::json!(o.turnover_too_low.to_string());
    details["turnover_not_reduced"] = serde_json::json!(o.turnover_not_reduced.to_string());
    details["lines_not_counted"] = lignes
        .iter()
        .map(|w| {
            serde_json::json!({
                "entry_id": w.entry_id,
                "entry_number": w.entry_number,
                "line_id": w.line_id,
                "amount": w.amount.map(|m| m.to_string()),
                "turnover_gap": w.turnover_gap.map(|m| m.to_string()),
                "reason": w.reason,
                "variant": w.variant,
                "origin": w.origin,
                "obstacles": w.obstacles,
            })
        })
        .collect();
}

/// Story 83-5b (C-5b-16) — audit best-effort `report.exported` d'un fichier XML
/// du décompte de la TVA (`report_type` `vat-form`, `format` `xml`), appelé par
/// le service XML **après** une génération réussie : la trace suit le rendu,
/// comme [`Rapport::exporter`]. `FormatExport` n'est pas étendu (il reste
/// `Pdf | Csv`). L'auteur est celui du contexte (une clé d'API écrit
/// `actor_type = 'api_key'`).
pub async fn tracer_export_xml_tva(trace: &Trace, acces: &ContexteAcces, d: DetailsExportXml) {
    let auteur = Auteur::de(acces);
    let mut details = details_periode_tva(
        "vat-form",
        Some("xml"),
        d.year,
        d.period,
        d.period_start,
        d.period_end,
    );
    details["submission_type"] = serde_json::json!(d.submission_type);
    details["rounding"] = serde_json::json!(d.rounding);
    details["payable_tax"] = serde_json::json!(d.payable_tax);
    tracer_les_lignes_non_comptees(&mut details, &d.lines_not_counted);
    if let Err(e) = inserer_export_xml(trace, &auteur, details).await {
        tracing::warn!(error = ?e, user_id = auteur.user_id, year = d.year, period = d.period, "audit insert failed (report.exported vat xml) — non-blocking");
    }
}

/// L'insertion de la trace `report.exported` d'un fichier XML de TVA (entité
/// `report`, sans identifiant), commune au XML d'une période (83-5b) et à celui
/// d'un décompte déposé (84-3a), sur la `Trace`.
async fn inserer_export_xml(
    trace: &Trace,
    auteur: &Auteur,
    details: serde_json::Value,
) -> Result<(), kesh_db::errors::DbError> {
    let mut tx = trace
        .pool()
        .begin()
        .await
        .map_err(kesh_db::errors::map_db_error)?;
    kesh_db::repositories::audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::for_actor(
            auteur.user_id,
            auteur.cle_api(),
            "report.exported",
            "report",
            AUDIT_ENTITY_ID_NONE,
            Some(auteur.detail(details)),
        ),
    )
    .await?;
    tx.commit().await.map_err(kesh_db::errors::map_db_error)
}

/// Story 84-3a (C-3a-13) — ce que la trace du XML d'un décompte déposé porte :
/// `report_type` `vat-return`, `format` `xml`, l'identifiant, la période, le
/// genre, la révision, le statut et le type de dépôt.
#[derive(Debug, Clone)]
pub struct DetailsExportXmlDepot {
    pub vat_return_id: i64,
    pub year: i32,
    pub period: u32,
    pub kind: &'static str,
    pub revision: i32,
    pub status: &'static str,
    pub submission_type: u8,
}

/// Story 84-3a (C-3a-13) — audit best-effort `report.exported` du XML d'un
/// décompte déposé (ou de son brouillon), sœur de [`tracer_export_xml_tva`],
/// appelée **après** un rendu réussi ; l'auteur est celui du contexte.
pub async fn tracer_export_xml_depot_tva(
    trace: &Trace,
    acces: &ContexteAcces,
    d: DetailsExportXmlDepot,
) {
    let auteur = Auteur::de(acces);
    let details = serde_json::json!({
        "report_type": "vat-return",
        "format": "xml",
        "vat_return_id": d.vat_return_id,
        "year": d.year,
        "period": d.period,
        "kind": d.kind,
        "revision": d.revision,
        "status": d.status,
        "submission_type": d.submission_type,
    });
    if let Err(e) = inserer_export_xml(trace, &auteur, details).await {
        tracing::warn!(error = ?e, user_id = auteur.user_id, vat_return_id = d.vat_return_id, "audit insert failed (report.exported vat return xml) — non-blocking");
    }
}
