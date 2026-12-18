//! Le service du plan comptable — le pilote « simple » du motif : une lecture
//! sans trace (aujourd'hui aucune), qui rend directement (règle R5).

use chrono::NaiveDate;
use kesh_db::entities::Role;
use kesh_db::entities::account::Account;
use kesh_db::errors::map_db_error;
use kesh_db::repositories::{accounts, letterings};

use crate::errors::AppError;
use crate::services::acces::{ContexteAcces, Exigence, Portee};
use crate::services::poignees::Lecture;

/// Un compte du plan, avec sa lettrabilité.
#[derive(Debug, Clone)]
pub struct CompteDuPlan {
    /// Le compte.
    pub compte: Account,
    /// Le compte peut-il porter des lettrages (Story 15-1b) ?
    pub lettrable: bool,
    /// La devise du compte est-elle verrouillée (Story 37-1, AC-4) : le compte
    /// porte au moins une ligne d'écriture.
    pub devise_verrouillee: bool,
}

/// Exigence de [`lister`] : tous rôles (`GET /api/v1/accounts`,
/// `authenticated_routes`) ; portée MCP `BooksRead`.
pub const EXIGENCE_LISTER: Exigence = Exigence {
    role_api: Role::Consultation,
    portee_mcp: Some(Portee::BooksRead),
};

/// Les comptes du plan de la société du contexte, archivés compris sur demande.
///
/// Dans l'ordre d'aujourd'hui : la société est lue d'abord (erreur `Internal` si
/// elle manque — jeton orphelin, cf. `helpers::get_company_for`), puis les
/// comptes, puis la lettrabilité de tout le plan en **une** requête, puis le
/// verrou de devise de tout le plan en une requête (Story 37-1).
pub async fn lister(
    acces: &ContexteAcces,
    lecture: &Lecture,
    inclure_archives: bool,
) -> Result<Vec<CompteDuPlan>, AppError> {
    acces.exiger(EXIGENCE_LISTER)?;
    // Société existante (défensif : fenêtre d'obsolescence du company_id).
    let _ = crate::helpers::company_for_ids(lecture.pool(), acces.company_id(), acces.user_id())
        .await?;

    let list =
        accounts::list_by_company(lecture.pool(), acces.company_id(), inclure_archives).await?;
    // Story 15-1b (AC11) : la lettrabilité de tout le plan en UNE requête.
    let mut conn = lecture.pool().acquire().await.map_err(map_db_error)?;
    let lettrables = letterings::letterable_account_ids(&mut conn, acces.company_id()).await?;
    // Story 37-1 (AC-4) : le verrou de devise de tout le plan, en UNE requête.
    let verrouilles = accounts::currency_locked_account_ids(&mut conn, acces.company_id()).await?;
    Ok(list
        .into_iter()
        .map(|compte| {
            let lettrable = lettrables.contains(&compte.id);
            let devise_verrouillee = verrouilles.contains(&compte.id);
            CompteDuPlan {
                compte,
                lettrable,
                devise_verrouillee,
            }
        })
        .collect())
}

/// Exigence de [`exporter`] (Story 100-1, #2056) : tous rôles, comme la lecture
/// du plan (`authenticated_routes`) ; **jamais servie au MCP** (comme
/// `EXPORT_SANS_MCP` des rapports).
pub const EXIGENCE_EXPORTER: Exigence = Exigence {
    role_api: Role::Consultation,
    portee_mcp: None,
};

/// Ce qu'imprime ou exporte le plan comptable : les comptes (dans l'ordre de la
/// base, par numéro), l'identité de la société, et le jour d'impression.
#[derive(Debug, Clone)]
pub struct PlanAExporter {
    /// Les comptes, archivés compris sur demande.
    pub comptes: Vec<Account>,
    /// Nom de la société.
    pub nom_societe: String,
    /// `companies.accounting_language` (`FR`, `DE`, `IT`, `EN`) : la langue des
    /// libellés du document (décision de Guy du 2026-12-11, Q2).
    pub langue_comptable: String,
    /// Le jour d'impression, jour de Zurich, **lu une seule fois** : l'en-tête
    /// « Imprimé le » et le nom du fichier portent le même.
    pub date: NaiveDate,
}

/// Les comptes du plan à imprimer ou à exporter, avec l'identité de la société.
///
/// Réutilise [`lister`] (même contrôle d'accès, même société existante, **mêmes
/// comptes** que l'écran ; la lettrabilité et le verrou de devise qu'il lit en
/// plus sont inutiles ici — plan borné, une lecture par clic, réemploi accepté
/// par DRY). Une lecture **sans trace** d'audit (décision de Guy du 2026-12-11,
/// Q3 : cette impression n'a aucun aspect légal).
pub async fn exporter(
    acces: &ContexteAcces,
    lecture: &Lecture,
    inclure_archives: bool,
) -> Result<PlanAExporter, AppError> {
    acces.exiger(EXIGENCE_EXPORTER)?;
    let date = lecture.aujourd_hui();
    let comptes = lister(acces, lecture, inclure_archives)
        .await?
        .into_iter()
        .map(|c| c.compte)
        .collect();
    let (nom_societe, langue_comptable) =
        crate::services::rapports::identite_societe(acces, lecture).await?;
    Ok(PlanAExporter {
        comptes,
        nom_societe,
        langue_comptable,
        date,
    })
}
