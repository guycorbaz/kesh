//! La concordance de la TVA d'une période — Story 83-3a (#392, TVA-3 de la
//! conception, ligne 3.3).
//!
//! Une **lecture sans trace qui rend directement** (règle R5) ; la version
//! tracée est
//! [`rapports::concordance_tva_rapport`](crate::services::rapports::concordance_tva_rapport).
//!
//! **Un seul instantané** : le formulaire et son entrée (par le service de la
//! Story 83-1b, appelé tel quel), le grand livre et les comptes désignés se
//! lisent sur la connexion d'**un** [`ReadSnapshot`] pris une fois au pool de la
//! `Lecture` (C-3a-7) ; sans lui, une écriture passée entre deux lectures ferait
//! un faux écart, ou un invariant rompu. Aucun taux n'est lu ici : ceux de
//! l'entrée du formulaire, de tout genre (83-1b, D-1b-4).
//!
//! **Un seul calcul** : `kesh_core::accounting::vat_concordance::concorder`. Un
//! invariant rompu est un bug de lecture : `tracing::error!` et
//! `AppError::Internal`, jamais un écart. Les refus du formulaire passent tels
//! quels (`409 VAT_FORM_UNAVAILABLE`, `404 VAT_PERIOD_NOT_FOUND`) ; aucun code
//! d'erreur neuf.
//!
//! **L'écriture de décompte** (Story tva4b-2) : l'ensemble des écritures de
//! décompte de la période (vivantes, annulées, contre-passations) se lit sur le
//! même instantané (`vat_concordance::ecritures_de_decompte`), puis chaque
//! ligne reçoit sa marque (`marquer_les_ecritures_de_decompte`) ; le calcul
//! décide seul de l'exclusion et de l'écart.

use kesh_core::accounting::vat_concordance::{
    ConcordanceTva, EntreeConcordance, InvariantConcordance, concorder, concorder_les_differes,
    marquer_les_ecritures_de_decompte,
};
use kesh_core::accounting::vat_settings::VatConsideration;
use kesh_db::repositories::vat_concordance;
use kesh_db::snapshot::ReadSnapshot;

use crate::errors::AppError;
use crate::services::acces::ContexteAcces;
use crate::services::formulaire_tva::formulaire_tva_et_entree_sur;
use crate::services::poignees::Lecture;
use crate::services::rapports::EXIGENCES_FORMULAIRE_TVA;

/// La concordance de la période `period` (segment brut du chemin) de l'année
/// `year` (contrôlée par le handler) : exige `EXIGENCES_FORMULAIRE_TVA.affichage`,
/// ouvre **un** instantané de lecture, y lit le formulaire et son entrée, le
/// grand livre sur les bornes **calendaires** de la période, les écritures de
/// décompte de ces bornes et les comptes désignés, puis calcule.
pub async fn concordance_tva(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
    period: &str,
) -> Result<ConcordanceTva, AppError> {
    acces.exiger(EXIGENCES_FORMULAIRE_TVA.affichage)?;
    let company_id = acces.company_id();
    let mut instantane = ReadSnapshot::begin(lecture.pool()).await?;
    let (entree, formulaire) = formulaire_tva_et_entree_sur(
        instantane.conn(),
        acces,
        lecture.aujourd_hui(),
        year,
        period,
    )
    .await?;
    let mut grand_livre = vat_concordance::lignes_de_concordance(
        instantane.conn(),
        company_id,
        entree.periode.du,
        entree.periode.au,
    )
    .await?;
    // Story tva4b-2 : les écritures de décompte de la période, sur le même
    // instantané, et leur marque posée ligne par ligne (C-2-8).
    let decomptes = vat_concordance::ecritures_de_decompte(
        instantane.conn(),
        company_id,
        entree.periode.du,
        entree.periode.au,
    )
    .await?;
    marquer_les_ecritures_de_decompte(&mut grand_livre, &decomptes);
    let comptes_designes =
        vat_concordance::comptes_designes_et_roles(instantane.conn(), company_id).await?;
    // Story 87-3a (AC-13) — le bloc des comptes différés, lu dans le MÊME
    // instantané, après les écritures de décompte et avant le calcul ; présent
    // quand l'année est en reçu ou qu'un compte différé a un solde non nul à la
    // fin de la période (sinon la réponse est celle de 83-3a, octet pour octet).
    let differes = kesh_db::repositories::vat_mode_transitions::entree_des_differes(
        instantane.conn(),
        company_id,
        entree.periode.au,
    )
    .await?;
    let en_recu = entree.reglage.consideration == VatConsideration::Received;
    let invariant_rompu = |invariant: InvariantConcordance| {
        tracing::error!(
            %invariant,
            company_id,
            year,
            period,
            "concordance de la TVA : invariant rompu"
        );
        AppError::Internal(invariant.to_string())
    };
    let mut bloc = concorder_les_differes(&differes).map_err(invariant_rompu)?;
    // Story 87-3b (revue P1, M-1) — les numéros des pièces et des écritures des
    // écarts, lus dans le même instantané, après le calcul (qui ne les connaît pas).
    kesh_db::repositories::vat_mode_transitions::nommer_les_ecarts_in(
        instantane.conn(),
        company_id,
        &mut bloc,
    )
    .await?;
    instantane.finish().await?;
    let present = en_recu || bloc.accounts.iter().any(|a| !a.balance.is_zero());
    let mut concordance = concorder(&EntreeConcordance {
        formulaire,
        entree,
        grand_livre,
        comptes_designes,
    })
    .map_err(invariant_rompu)?;
    concordance.deferred_accounts = present.then_some(bloc);
    Ok(concordance)
}
