//! Story 66-1a (#1771) — l'**e-mail d'essai** de l'Administrateur :
//! `POST /api/v1/admin/email-test`.
//!
//! Kesh envoie, sur demande, un courriel à l'adresse saisie, **par le même transport et avec
//! le même modèle** (`invoice_send`) que les factures, accompagné d'une QR-facture
//! « SPÉCIMEN » ([`specimen`]), et dit pourquoi l'envoi a échoué — **sans rien écrire dans
//! les livres** (seule une ligne d'audit `admin.email_test`).
//!
//! **Ordre des gardes (F2)** : authentification → anti-clé d'API (`403
//! API_KEY_ADMIN_FORBIDDEN`) → rôle Administrateur (`403 FORBIDDEN`), par les couches du
//! bloc `admin_routes` → corps (`400 VALIDATION_ERROR`) → SMTP prêt (`412
//! SMTP_NOT_CONFIGURED`) → **rendu complet** (société, modèle, PDF spécimen, courriel ; une
//! société incomplète est refusée comme pour une facture : `400 INVOICE_NOT_PDF_READY` ou
//! `400 INVOICE_PDF_HEADER_OVERFLOW`) → **cadence** (`429 RATE_LIMITED`, un essai par 30 s
//! et par Administrateur : le créneau ne se consomme qu'à l'entrée du transport) →
//! transport et audit, **dans une même tâche** `tokio::spawn` (un client parti n'abandonne
//! ni l'essai ni sa ligne d'audit) → **200** dans les deux issues, l'échec se lisant dans le
//! corps (précédent : `run_backup_now`).
//!
//! **Ce que l'essai ne vérifie pas** : le compte bancaire. Le spécimen ne lit jamais
//! `bank_accounts` ; une société sans compte principal passe l'essai, alors qu'une vraie
//! facture serait refusée.

pub(crate) mod specimen;

use std::str::FromStr;

use axum::Extension;
use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use chrono::Days;
use kesh_db::entities::contact::{ContactType, Salutation};
use kesh_db::entities::email_template::EmailTemplateType;
use kesh_db::entities::{AUDIT_ENTITY_ID_NONE, Language, NewAuditLogEntry};
use kesh_db::repositories::{email_templates, vat_settings};
use kesh_i18n::Locale;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::audit::AuditActor;
use crate::errors::AppError;
use crate::helpers::get_company_for;
use crate::mail::{
    EmailAttachment, OutgoingEmail, SecretsSmtp, SmtpFailure, SmtpFailureKind, assainir,
};
use crate::middleware::auth::CurrentUser;
use crate::routes::contacts::{MAX_EMAIL_LEN, is_valid_email_simple};
use crate::routes::invoice_email::{ValeursInvoiceSend, salutation_line, variables_invoice_send};
use crate::routes::invoice_pdf_service::{
    adresse_qr_du_creancier, build_i18n, entete_de_la_societe, fetch_country, map_qrbill_error,
};

use specimen::{NOM_DE_LA_PIECE_JOINTE, NOM_DU_DEBITEUR, TextesDuSpecimen};

/// L'échéance imprimée et annoncée par le spécimen : la date du jour plus 30 jours.
const JOURS_D_ECHEANCE: u64 = 30;

/// Corps de `POST /api/v1/admin/email-test` (F1). **Aucun texte libre** : `subject` ou
/// `body` sont des champs inconnus, refusés (`deny_unknown_fields`).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EmailTestRequest {
    /// L'adresse du destinataire, une seule (F3).
    pub to: String,
    /// La langue du modèle et du spécimen ; à défaut, la langue de l'installation.
    #[serde(default)]
    pub language: Option<Language>,
}

/// L'échec d'un essai, tel que la réponse le rend (F11) : quatre clés, `phase` n'en est
/// pas.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EmailTestFailureBody {
    pub kind: SmtpFailureKind,
    pub smtp_code: Option<u16>,
    pub temporary: bool,
    /// La réponse du serveur, **assainie** (F9) ; `null` pour un délai de Kesh.
    pub server_reply: Option<String>,
}

impl EmailTestFailureBody {
    /// La table `kind` → champs de `failure` : le genre, le code et le caractère temporaire
    /// tels quels, la réponse assainie.
    fn de(echec: &SmtpFailure, secrets: &SecretsSmtp) -> Self {
        Self {
            kind: echec.kind,
            smtp_code: echec.smtp_code,
            temporary: echec.temporary,
            server_reply: echec.server_reply.as_ref().map(|t| assainir(t, secrets)),
        }
    }
}

/// Réponse de `POST /api/v1/admin/email-test` (F11) : `delivered` porte le nom de la pièce
/// jointe, `failed` porte `failure`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmailTestResponse {
    pub status: &'static str,
    pub to: String,
    pub language: Language,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_filename: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure: Option<EmailTestFailureBody>,
}

/// Un rejet du corps (JSON illisible, champ inconnu, `language` hors des quatre, corps vide,
/// `Content-Type` absent) devient `400 VALIDATION_ERROR` enveloppé, jamais le `422` texte
/// d'axum (F1).
fn rejet_du_corps(rejet: JsonRejection) -> AppError {
    let message = match &rejet {
        JsonRejection::MissingJsonContentType(_) => {
            "Content-Type attendu : application/json".to_string()
        }
        // Un corps au-delà du plafond d'axum (2 Mio) : le message le dit, au lieu de
        // laisser croire à un JSON mal formé.
        _ if rejet.status() == axum::http::StatusCode::PAYLOAD_TOO_LARGE => {
            "corps trop volumineux : l'e-mail d'essai n'attend qu'une adresse et une langue"
                .to_string()
        }
        _ => "corps JSON invalide : `to` (une adresse) et `language` facultatif (FR, DE, IT \
              ou EN) attendus, aucun autre champ"
            .to_string(),
    };
    AppError::Validation(message)
}

/// Contrôle de l'adresse (F3), dans l'ordre : `trim` ; vide ; plus de [`MAX_EMAIL_LEN`]
/// caractères ; `is_valid_email_simple` **et** `lettre::Address` (et non `Mailbox`, qui
/// accepte `<a@b.ch>` et `Nom<a@b.ch>`). Une seule adresse ; aucun CR/LF ne passe.
fn valider_l_adresse(brute: &str) -> Result<String, AppError> {
    let to = brute.trim();
    if to.is_empty() {
        return Err(AppError::Validation(
            "L'adresse du destinataire est obligatoire".to_string(),
        ));
    }
    if to.chars().count() > MAX_EMAIL_LEN {
        return Err(AppError::Validation(format!(
            "L'adresse du destinataire doit faire au plus {MAX_EMAIL_LEN} caractères"
        )));
    }
    if !is_valid_email_simple(to) || lettre::Address::from_str(to).is_err() {
        return Err(AppError::Validation(
            "L'adresse du destinataire n'est pas une adresse e-mail valide (une seule \
             adresse, de la forme nom@domaine.ch)"
                .to_string(),
        ));
    }
    Ok(to.to_string())
}

/// Les variables du modèle `invoice_send` pour l'essai : celles d'une facture, par la
/// fonction que celle-ci partage ([`variables_invoice_send`]), avec des valeurs fictives sauf
/// `companyName`.
fn variables_du_modele(
    nom_de_la_societe: &str,
    numero: &str,
    total_ttc: rust_decimal::Decimal,
    echeance: chrono::NaiveDate,
    language: Language,
) -> std::collections::HashMap<String, String> {
    variables_invoice_send(&ValeursInvoiceSend {
        salutation: salutation_line(Salutation::Neutre, ContactType::Entreprise, None, language),
        contact_name: NOM_DU_DEBITEUR.to_string(),
        company_name: nom_de_la_societe.to_string(),
        invoice_number: numero.to_string(),
        total_ttc,
        due_date: Some(echeance),
    })
}

/// Le courriel de l'essai, **rendu en entier** avant tout trafic (F2, F5, F6) : société et
/// pays lus (seules lectures, avec le modèle), créancier contrôlé comme pour une facture,
/// spécimen construit en mémoire et rendu en PDF à filigrane, modèle `invoice_send` effectif
/// de la langue rendu avec des variables fictives sauf `companyName`.
async fn rendre_le_courriel(
    state: &AppState,
    company: &kesh_db::entities::Company,
    language: Language,
    to: &str,
) -> Result<OutgoingEmail, AppError> {
    let locale = Locale::from(language.as_str());
    let texte = |cle: &str| state.i18n.format(&locale, cle, None);

    // Le créancier : la société, refusée comme elle le serait par une facture (D8).
    let pays = fetch_country(&state.pool, "companies", company.id).await?;
    let creancier = adresse_qr_du_creancier(company, &pays)?;

    let aujourd_hui = state.horloge.aujourd_hui();
    // Story 85-6 (AC-11) — le N° TVA de la société à la date (fictive) du spécimen, par le
    // seul lecteur du statut ; ses lignes fictives n'ont pas de code, donc aucune mention.
    let (_, numero_tva) =
        vat_settings::status_and_number_at(&state.pool, company.id, aujourd_hui).await?;
    let entete = entete_de_la_societe(company, numero_tva.as_deref());
    let echeance = aujourd_hui
        .checked_add_days(Days::new(JOURS_D_ECHEANCE))
        .ok_or_else(|| AppError::Internal("échéance du spécimen hors calendrier".to_string()))?;
    let i18n_du_pdf = build_i18n(&state.i18n, locale);
    let textes = TextesDuSpecimen {
        numero: texte("email-test-specimen-number"),
        ne_pas_payer: texte("email-test-specimen-do-not-pay"),
        ligne_1: texte("email-test-specimen-line-1"),
        ligne_2: texte("email-test-specimen-line-2"),
        suffixe_tva: i18n_du_pdf.get("invoice-pdf-vat").to_string(),
    };
    let spec = specimen::construire(entete, creancier, &textes, aujourd_hui, echeance);
    let octets = kesh_qrbill::generate_specimen_qr_bill_pdf(&spec.qr, &spec.pdf, &i18n_du_pdf)
        .map_err(map_qrbill_error)?;

    // Le modèle effectif `invoice_send` de la langue (lecture seule).
    let modele = email_templates::get_effective(
        &state.pool,
        company.id,
        EmailTemplateType::InvoiceSend,
        language,
        0,
    )
    .await?;
    let vars = variables_du_modele(
        &company.name,
        &textes.numero,
        spec.total_ttc,
        echeance,
        language,
    );
    let objet = kesh_core::email_template_engine::render(&modele.subject, &vars);
    let corps = kesh_core::email_template_engine::render(&modele.body, &vars);

    Ok(OutgoingEmail {
        to: to.to_string(),
        subject: format!("{} {objet}", texte("email-test-subject-prefix")),
        body: format!("{}\n\n{corps}", texte("email-test-body-notice")),
        // From et Reply-To comme une facture : nom de la société, e-mail de la société.
        from_display_name: Some(company.name.clone()),
        reply_to: company.email.clone(),
        attachment: Some(EmailAttachment {
            filename: NOM_DE_LA_PIECE_JOINTE.to_string(),
            content_type: "application/pdf".to_string(),
            bytes: octets,
        }),
    })
}

/// `POST /api/v1/admin/email-test` — Administrateur seul, refusé aux clés d'API (couches
/// du bloc `admin_routes`). Voir le doc-comment du module pour l'ordre des gardes.
pub async fn send_test_email(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    corps: Result<Json<EmailTestRequest>, JsonRejection>,
) -> Result<Json<EmailTestResponse>, AppError> {
    let Json(requete) = corps.map_err(rejet_du_corps)?;
    let to = valider_l_adresse(&requete.to)?;
    if !state.smtp_ready {
        return Err(AppError::SmtpNotConfigured);
    }
    let company = get_company_for(&current_user, &state.pool).await?;
    let language = requete.language.unwrap_or(company.instance_language);
    let courriel = rendre_le_courriel(&state, &company, language, &to).await?;

    // La cadence, à l'entrée du transport seulement (F2, F4) : vérification et
    // enregistrement atomiques.
    if let Err(rejet) = state
        .rate_limiter_email_test
        .check_and_record((company.id, current_user.user_id))
    {
        tracing::warn!(
            company_id = company.id,
            user_id = current_user.user_id,
            retry_after = rejet.retry_after_secs,
            "e-mail d'essai : cadence dépassée"
        );
        return Err(AppError::RateLimited {
            retry_after: rejet.retry_after_secs,
        });
    }

    // Transport ET audit dans la même tâche : un navigateur fermé pendant l'essai
    // n'abandonne ni l'un ni l'autre (F7).
    let secrets = SecretsSmtp::from_config(&state.config);
    let etat = state.clone();
    let acteur = current_user.clone();
    let destinataire = to.clone();
    let secrets_tache = secrets.clone();
    let tache = tokio::spawn(async move {
        let issue = etat.mailer.send_test_email(&courriel).await?;
        if let Err(echec) = &issue {
            tracing::warn!(
                kind = echec.kind.as_str(),
                smtp_code = ?echec.smtp_code,
                phase = echec.phase.map(|p| p.as_str()),
                detail = %echec
                    .server_reply
                    .as_ref()
                    .map(|t| assainir(t, &secrets_tache))
                    .unwrap_or_default(),
                "e-mail d'essai en échec"
            );
        }
        let mut details = serde_json::json!({
            "to": destinataire,
            "language": language,
            "status": if issue.is_ok() { "delivered" } else { "failed" },
        });
        if let Err(echec) = &issue {
            details["failureKind"] = serde_json::json!(echec.kind.as_str());
            if let Some(code) = echec.smtp_code {
                details["smtpCode"] = serde_json::json!(code);
            }
        }
        crate::audit::emit_audit(
            &etat.pool,
            NewAuditLogEntry::from_current_user(
                &acteur,
                "admin.email_test",
                "installation",
                AUDIT_ENTITY_ID_NONE,
                Some(details),
            ),
        )
        .await;
        Ok::<_, AppError>(issue)
    });
    let issue = tache.await.map_err(|e| {
        tracing::error!(error = %e, "e-mail d'essai : la tâche a paniqué");
        AppError::Internal(format!("tâche de l'e-mail d'essai : {e}"))
    })??;

    Ok(Json(match issue {
        Ok(()) => EmailTestResponse {
            status: "delivered",
            to,
            language,
            attachment_filename: Some(NOM_DE_LA_PIECE_JOINTE),
            failure: None,
        },
        Err(echec) => EmailTestResponse {
            status: "failed",
            to,
            language,
            attachment_filename: None,
            failure: Some(EmailTestFailureBody::de(&echec, &secrets)),
        },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mail::{SmtpPhase, TexteServeurBrut};

    /// Garde : le modèle `invoice_send` n'a aucune variable que l'essai ne fournisse (une
    /// accolade brute resterait dans le courriel), ni l'inverse.
    #[test]
    fn l_essai_fournit_toutes_les_variables_du_modele() {
        for language in [Language::Fr, Language::De, Language::It, Language::En] {
            let vars = variables_du_modele(
                "Société",
                "SPÉCIMEN",
                rust_decimal::Decimal::new(10_000, 2),
                chrono::NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
                language,
            );
            let mut fournies: Vec<&str> = vars.keys().map(String::as_str).collect();
            fournies.sort_unstable();
            let mut attendues = EmailTemplateType::InvoiceSend.allowed_variables().to_vec();
            attendues.sort_unstable();
            assert_eq!(fournies, attendues, "{language:?}");
        }
    }

    #[test]
    fn l_adresse_est_rognee_et_controlee() {
        assert_eq!(valider_l_adresse("  a@b.ch \t").unwrap(), "a@b.ch");
        for refusee in [
            "",
            "   ",
            "pas une adresse",
            "Nom <a@b.ch>",
            "<a@b.ch>",
            "Nom<a@b.ch>",
            "a@b.ch\r\nBcc: x@y.ch",
            "a@b.ch, c@d.ch",
            "a@b.ch,c@d.ch",
        ] {
            assert!(
                matches!(valider_l_adresse(refusee), Err(AppError::Validation(_))),
                "{refusee:?} doit être refusée"
            );
        }
        let longue = format!("{}@b.ch", "a".repeat(MAX_EMAIL_LEN));
        match valider_l_adresse(&longue) {
            Err(AppError::Validation(m)) => assert!(m.contains("320"), "{m}"),
            autre => panic!("321+ caractères refusés : {autre:?}"),
        }
    }

    /// AC12 — la table `kind` → champs de `failure`, pour les sept genres : rien de perdu,
    /// rien de permuté, la réponse assainie.
    #[test]
    fn la_table_des_echecs_couvre_les_sept_genres() {
        use SmtpFailureKind as K;
        let secrets = SecretsSmtp::new(Some("u".into()), Some("Mot-De-Passe-1".into()));
        for (i, kind) in [
            K::Unreachable,
            K::Timeout,
            K::Tls,
            K::AuthRejected,
            K::ServerRejected,
            K::SendRejected,
            K::Other,
        ]
        .into_iter()
        .enumerate()
        {
            let code = 400 + i as u16;
            let echec = SmtpFailure {
                kind,
                smtp_code: Some(code),
                temporary: i % 2 == 0,
                server_reply: Some(TexteServeurBrut::new(format!("réponse {i} Mot-De-Passe-1"))),
                phase: Some(SmtpPhase::Envoi),
            };
            let corps = EmailTestFailureBody::de(&echec, &secrets);
            assert_eq!(
                corps,
                EmailTestFailureBody {
                    kind,
                    smtp_code: Some(code),
                    temporary: i % 2 == 0,
                    server_reply: Some(format!("réponse {i} ***")),
                }
            );
            let json = serde_json::to_value(&corps).unwrap();
            let mut cles: Vec<&String> = json.as_object().unwrap().keys().collect();
            cles.sort();
            assert_eq!(
                cles,
                ["kind", "serverReply", "smtpCode", "temporary"],
                "quatre clés, sans phase"
            );
            assert_eq!(json["kind"], kind.as_str());
        }
    }
}
