//! Textes par défaut des templates d'e-mail (Epic 20 #224, Story 20-1).
//!
//! Constantes Rust plutôt que fichiers `.ftl` : Fluent ignore silencieusement
//! une variable non fournie (`kesh_i18n::loader` ne traite pas
//! `is_missing_variable_error` comme bloquant), ce qui est incompatible avec
//! la validation stricte au save. La syntaxe `{var}` est aussi volontairement
//! différente de `{ $var }` Fluent pour éviter toute confusion visuelle.
//!
//! Chaque texte n'utilise que des tokens déclarés dans
//! `EmailTemplateType::allowed_variables()` — auto-cohérence vérifiée par
//! un test unitaire (aucun défaut cassé ne doit pouvoir passer inaperçu
//! avant le rendu réel, Story 20-3b).

use super::{EmailTemplateType, Language};

/// Retourne `(subject, body)` par défaut pour `(template_type, language, level_number)`.
/// `level_number` n'est significatif que pour `InvoiceReminder` (0/≥4 = générique ;
/// 1..3 = ton en escalade). Pour `InvoiceSend`, `level_number` est ignoré (toujours 0).
pub fn default_template(
    template_type: EmailTemplateType,
    language: Language,
    level_number: i16,
) -> (&'static str, &'static str) {
    match template_type {
        EmailTemplateType::InvoiceSend => invoice_send_default(language),
        EmailTemplateType::InvoiceReminder => reminder_default(language, level_number),
    }
}

fn invoice_send_default(language: Language) -> (&'static str, &'static str) {
    match language {
        Language::Fr => (
            "Facture {invoiceNumber} — {companyName}",
            "{salutation},\n\n\
             Veuillez trouver ci-joint la facture {invoiceNumber} d'un montant de {amount}, \
             à régler d'ici au {dueDate}.\n\n\
             Nous vous remercions de votre confiance.\n\n\
             {companyName}",
        ),
        Language::De => (
            "Rechnung {invoiceNumber} — {companyName}",
            "{salutation}\n\n\
             Anbei erhalten Sie die Rechnung {invoiceNumber} über {amount}, \
             zahlbar bis am {dueDate}.\n\n\
             Wir danken Ihnen für Ihr Vertrauen.\n\n\
             {companyName}",
        ),
        Language::It => (
            "Fattura {invoiceNumber} — {companyName}",
            "{salutation},\n\n\
             In allegato trova la fattura {invoiceNumber} per un importo di {amount}, \
             da saldare entro il {dueDate}.\n\n\
             La ringraziamo per la fiducia accordataci.\n\n\
             {companyName}",
        ),
        Language::En => (
            "Invoice {invoiceNumber} — {companyName}",
            "{salutation},\n\n\
             Please find attached invoice {invoiceNumber} for an amount of {amount}, \
             due by {dueDate}.\n\n\
             Thank you for your business.\n\n\
             {companyName}",
        ),
    }
}

/// Défauts de rappel par langue et niveau. Niveaux 1/2/3 = ton en escalade
/// (courtois → ferme → dernier rappel) ; le bras `_` (niveau 0
/// générique ou ≥ 4) est un rappel neutre-ferme. N'utilise que des tokens déclarés
/// dans `allowed_variables(InvoiceReminder)` (`reminderLevel` volontairement non utilisé).
///
/// ⛔ Story 25-4-b2 (#416) : aucune phrase de frais n'est écrite en dur — les
/// frais passent par `{feeNotice}`, vide quand ils sont nuls. `{totalDue}` est le
/// **reste dû** plus les frais cumulés ; `{amount}` reste le TTC de la facture.
fn reminder_default(language: Language, level_number: i16) -> (&'static str, &'static str) {
    match (language, level_number) {
        // ---- Français ----
        (Language::Fr, 1) => (
            "Rappel de paiement — facture {invoiceNumber}",
            "{salutation},\n\n\
             Sauf erreur de notre part, la facture {invoiceNumber} d'un montant de {amount}, \
             échue le {dueDate}, demeure impayée à ce jour ({daysOverdue} jours de retard).\n\n\
             Nous vous remercions de bien vouloir régler le montant dû de {totalDue} dans les meilleurs délais.{feeNotice}\n\n\
             Avec nos meilleures salutations,\n{companyName}",
        ),
        (Language::Fr, 2) => (
            "2e rappel — facture {invoiceNumber}",
            "{salutation},\n\n\
             Malgré notre premier rappel, la facture {invoiceNumber} de {amount}, échue le {dueDate}, \
             reste impayée ({daysOverdue} jours de retard).\n\n\
             Le montant dû s'élève à {totalDue}.{feeNotice} \
             Nous vous invitons à le régler sous huitaine.\n\n\
             Avec nos salutations,\n{companyName}",
        ),
        (Language::Fr, 3) => (
            "Dernier rappel — facture {invoiceNumber}",
            "{salutation},\n\n\
             La facture {invoiceNumber} de {amount}, échue le {dueDate}, demeure impayée malgré nos rappels \
             ({daysOverdue} jours de retard).\n\n\
             Nous vous prions de régler le montant dû de {totalDue} dans les dix jours.{feeNotice} \
             Sans paiement de votre part, nous nous réservons d'entreprendre les démarches de recouvrement.\n\n\
             {companyName}",
        ),
        (Language::Fr, _) => (
            "Rappel de paiement — facture {invoiceNumber}",
            "{salutation},\n\n\
             La facture {invoiceNumber} d'un montant de {amount}, échue le {dueDate}, \
             reste impayée ({daysOverdue} jours de retard).\n\n\
             Nous vous prions de régler le montant dû de {totalDue} dans les meilleurs délais.{feeNotice}\n\n\
             Avec nos meilleures salutations,\n{companyName}",
        ),
        // ---- Deutsch ----
        (Language::De, 1) => (
            "Zahlungserinnerung — Rechnung {invoiceNumber}",
            "{salutation}\n\n\
             Sofern sich unsere Angaben mit den Ihren decken, ist die Rechnung {invoiceNumber} über {amount}, \
             fällig am {dueDate}, bis heute unbeglichen ({daysOverdue} Tage überfällig).\n\n\
             Wir bitten Sie, den offenen Betrag von {totalDue} baldmöglichst zu begleichen.{feeNotice}\n\n\
             Freundliche Grüsse\n{companyName}",
        ),
        (Language::De, 2) => (
            "2. Mahnung — Rechnung {invoiceNumber}",
            "{salutation}\n\n\
             Trotz unserer ersten Erinnerung ist die Rechnung {invoiceNumber} über {amount}, \
             fällig am {dueDate}, weiterhin offen ({daysOverdue} Tage überfällig).\n\n\
             Der offene Betrag beläuft sich auf {totalDue}.{feeNotice} \
             Wir bitten um Begleichung innert acht Tagen.\n\n\
             Freundliche Grüsse\n{companyName}",
        ),
        (Language::De, 3) => (
            "Letzte Mahnung — Rechnung {invoiceNumber}",
            "{salutation}\n\n\
             Die Rechnung {invoiceNumber} über {amount}, fällig am {dueDate}, ist trotz unserer Mahnungen \
             unbeglichen ({daysOverdue} Tage überfällig).\n\n\
             Wir bitten Sie, den offenen Betrag von {totalDue} \
             innert zehn Tagen zu begleichen.{feeNotice} Ohne Zahlung Ihrerseits behalten wir uns vor, Inkassomassnahmen zu ergreifen.\n\n\
             {companyName}",
        ),
        (Language::De, _) => (
            "Mahnung — Rechnung {invoiceNumber}",
            "{salutation}\n\n\
             Die Rechnung {invoiceNumber} über {amount}, fällig am {dueDate}, ist offen \
             ({daysOverdue} Tage überfällig).\n\n\
             Wir bitten Sie, den offenen Betrag von {totalDue} baldmöglichst zu begleichen.{feeNotice}\n\n\
             Freundliche Grüsse\n{companyName}",
        ),
        // ---- Italiano ----
        (Language::It, 1) => (
            "Sollecito di pagamento — fattura {invoiceNumber}",
            "{salutation},\n\n\
             Salvo errore da parte nostra, la fattura {invoiceNumber} di {amount}, scaduta il {dueDate}, \
             risulta ancora non saldata ({daysOverdue} giorni di ritardo).\n\n\
             La preghiamo di saldare l'importo dovuto di {totalDue} al più presto.{feeNotice}\n\n\
             Distinti saluti,\n{companyName}",
        ),
        (Language::It, 2) => (
            "2° sollecito — fattura {invoiceNumber}",
            "{salutation},\n\n\
             Nonostante il nostro primo sollecito, la fattura {invoiceNumber} di {amount}, scaduta il {dueDate}, \
             risulta ancora non saldata ({daysOverdue} giorni di ritardo).\n\n\
             L'importo dovuto ammonta a {totalDue}.{feeNotice} \
             La invitiamo a saldarlo entro otto giorni.\n\n\
             Distinti saluti,\n{companyName}",
        ),
        (Language::It, 3) => (
            "Ultimo sollecito — fattura {invoiceNumber}",
            "{salutation},\n\n\
             La fattura {invoiceNumber} di {amount}, scaduta il {dueDate}, risulta non saldata nonostante i nostri solleciti \
             ({daysOverdue} giorni di ritardo).\n\n\
             La preghiamo di saldare l'importo dovuto di {totalDue} \
             entro dieci giorni.{feeNotice} In mancanza di pagamento, ci riserviamo di intraprendere le azioni per il recupero del credito.\n\n\
             {companyName}",
        ),
        (Language::It, _) => (
            "Sollecito — fattura {invoiceNumber}",
            "{salutation},\n\n\
             La fattura {invoiceNumber} di {amount}, scaduta il {dueDate}, risulta non saldata \
             ({daysOverdue} giorni di ritardo).\n\n\
             La preghiamo di saldare l'importo dovuto di {totalDue} al più presto.{feeNotice}\n\n\
             Distinti saluti,\n{companyName}",
        ),
        // ---- English ----
        (Language::En, 1) => (
            "Payment reminder — invoice {invoiceNumber}",
            "{salutation},\n\n\
             Unless our records are mistaken, invoice {invoiceNumber} for {amount}, due on {dueDate}, \
             remains unpaid ({daysOverdue} days overdue).\n\n\
             We kindly ask you to settle the amount due of {totalDue} at your earliest convenience.{feeNotice}\n\n\
             Kind regards,\n{companyName}",
        ),
        (Language::En, 2) => (
            "Second reminder — invoice {invoiceNumber}",
            "{salutation},\n\n\
             Despite our first reminder, invoice {invoiceNumber} for {amount}, due on {dueDate}, \
             remains unpaid ({daysOverdue} days overdue).\n\n\
             The amount due is {totalDue}.{feeNotice} \
             Please settle it within eight days.\n\n\
             Kind regards,\n{companyName}",
        ),
        (Language::En, 3) => (
            "Final reminder — invoice {invoiceNumber}",
            "{salutation},\n\n\
             Invoice {invoiceNumber} for {amount}, due on {dueDate}, remains unpaid despite our reminders \
             ({daysOverdue} days overdue).\n\n\
             Please pay the amount due of {totalDue} \
             within ten days.{feeNotice} Failing payment, we reserve the right to take steps to recover the debt.\n\n\
             {companyName}",
        ),
        (Language::En, _) => (
            "Payment reminder — invoice {invoiceNumber}",
            "{salutation},\n\n\
             Invoice {invoiceNumber} for {amount}, due on {dueDate}, remains unpaid \
             ({daysOverdue} days overdue).\n\n\
             Please settle the amount due of {totalDue} at your earliest convenience.{feeNotice}\n\n\
             Kind regards,\n{companyName}",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Auto-cohérence : chaque défaut ne référence que des tokens déclarés
    /// par `allowed_variables()` de son type (AC #8).
    #[test]
    fn all_defaults_only_use_allowed_variables() {
        for template_type in EmailTemplateType::ALL {
            let allowed = template_type.allowed_variables();
            // Niveaux à couvrir : 0 pour invoice_send ; 0..=4 pour invoice_reminder
            // (0/4 = générique, 1..3 = spécifiques) — le bras `_` doit aussi être sain.
            let levels: &[i16] = match template_type {
                EmailTemplateType::InvoiceSend => &[0],
                EmailTemplateType::InvoiceReminder => &[0, 1, 2, 3, 4],
            };
            for language in [Language::Fr, Language::De, Language::It, Language::En] {
                for &level in levels {
                    let (subject, body) = default_template(template_type, language, level);
                    let combined = format!("{subject} {body}");
                    let tokens = kesh_core::email_template_engine::extract_tokens(&combined);
                    for token in &tokens {
                        assert!(
                            allowed.contains(&token.as_str()),
                            "défaut {template_type:?}/{language:?}/niv{level} contient un token non déclaré : {{{token}}}"
                        );
                    }
                }
            }
        }
    }
    /// Story 25-4-b2 (AC 3) — à frais nuls (`{feeNotice}` vide), aucun rappel par
    /// défaut ne parle de frais, dans aucune langue ni à aucun niveau. Avant la
    /// story, les niveaux 2 et 3 écrivaient « frais de rappel de {reminderFee} »
    /// en dur — soit « frais de 0.00 » sans frais configurés.
    #[test]
    fn reminder_defaults_say_nothing_of_fees_when_there_are_none() {
        let mut vars = std::collections::HashMap::new();
        for name in EmailTemplateType::InvoiceReminder.allowed_variables() {
            vars.insert(name.to_string(), "X".to_string());
        }
        vars.insert("feeNotice".to_string(), String::new());
        for language in [Language::Fr, Language::De, Language::It, Language::En] {
            for level in 0..=4 {
                let (subject, body) =
                    default_template(EmailTemplateType::InvoiceReminder, language, level);
                let text =
                    kesh_core::email_template_engine::render(&format!("{subject} {body}"), &vars)
                        .to_lowercase();
                for word in ["frais", "gebühr", "spese", "fee"] {
                    assert!(
                        !text.contains(word),
                        "{language:?}/niv{level} parle de frais sans frais : « {word} »"
                    );
                }
                // Anti-vacuité : le gabarit porte bien la variable.
                assert!(
                    format!("{subject} {body}").contains("{feeNotice}"),
                    "{language:?}/niv{level} n'emploie pas {{feeNotice}}"
                );
            }
        }
    }

    /// #1927 — le rappel de niveau 3 ne promet ni mise en demeure ni procédure :
    /// il demande de payer dans les dix jours et se réserve des démarches de
    /// recouvrement. Texte français arrêté par Guy le 2026-12-05 ; les trois
    /// autres langues sont épinglées de même (attendus littéraux, objet et corps).
    #[test]
    fn reminder_level_3_defaults_are_pinned() {
        let attendus: [(Language, &str, &str); 4] = [
            (
                Language::Fr,
                "Dernier rappel — facture {invoiceNumber}",
                "{salutation},\n\nLa facture {invoiceNumber} de {amount}, échue le {dueDate}, demeure impayée malgré nos rappels ({daysOverdue} jours de retard).\n\nNous vous prions de régler le montant dû de {totalDue} dans les dix jours.{feeNotice} Sans paiement de votre part, nous nous réservons d'entreprendre les démarches de recouvrement.\n\n{companyName}",
            ),
            (
                Language::De,
                "Letzte Mahnung — Rechnung {invoiceNumber}",
                "{salutation}\n\nDie Rechnung {invoiceNumber} über {amount}, fällig am {dueDate}, ist trotz unserer Mahnungen unbeglichen ({daysOverdue} Tage überfällig).\n\nWir bitten Sie, den offenen Betrag von {totalDue} innert zehn Tagen zu begleichen.{feeNotice} Ohne Zahlung Ihrerseits behalten wir uns vor, Inkassomassnahmen zu ergreifen.\n\n{companyName}",
            ),
            (
                Language::It,
                "Ultimo sollecito — fattura {invoiceNumber}",
                "{salutation},\n\nLa fattura {invoiceNumber} di {amount}, scaduta il {dueDate}, risulta non saldata nonostante i nostri solleciti ({daysOverdue} giorni di ritardo).\n\nLa preghiamo di saldare l'importo dovuto di {totalDue} entro dieci giorni.{feeNotice} In mancanza di pagamento, ci riserviamo di intraprendere le azioni per il recupero del credito.\n\n{companyName}",
            ),
            (
                Language::En,
                "Final reminder — invoice {invoiceNumber}",
                "{salutation},\n\nInvoice {invoiceNumber} for {amount}, due on {dueDate}, remains unpaid despite our reminders ({daysOverdue} days overdue).\n\nPlease pay the amount due of {totalDue} within ten days.{feeNotice} Failing payment, we reserve the right to take steps to recover the debt.\n\n{companyName}",
            ),
        ];
        for (language, objet, corps) in attendus {
            let (subject, body) = default_template(EmailTemplateType::InvoiceReminder, language, 3);
            assert_eq!(subject, objet, "{language:?} : objet du niveau 3");
            assert_eq!(body, corps, "{language:?} : corps du niveau 3");
            // Mots écartés (AC-11) : la promesse d'une mise en demeure ou d'une procédure.
            let texte = format!("{subject} {body}").to_lowercase();
            let interdits: &[&str] = match language {
                Language::Fr => &[
                    "mise en demeure",
                    "mettons en demeure",
                    "procédure",
                    "poursuite",
                    "sans autre avis",
                ],
                Language::De => &["betreibung"],
                Language::It => &["esecuzione", "esecutiv", "diffid"],
                Language::En => &[
                    "proceedings",
                    "formally",
                    "debt collection",
                    "debt-collection",
                ],
            };
            for mot in interdits {
                assert!(
                    !texte.contains(mot),
                    "{language:?}/niv3 contient encore « {mot} »"
                );
            }
        }
    }
}
