//! Les libellés du journal d'audit — **source unique** (Story 25-1c-a).
//!
//! Le journal stocke des **codes** : `invoice.validated`, `contact`. Ce module
//! est le seul endroit qui les traduit, et il sert la liste JSON, la route de
//! vocabulaire et l'export CSV. L'écran, lui, ne traduit rien : il affiche ce
//! que la route lui rend (25-1c-b1).
//!
//! ⚠️ **Module PUBLIC, délibérément** : la garde
//! `tests/audit_label_registry.rs` est une **crate externe** et ne voit que le
//! `pub` de `kesh_api`. Sans cela, elle devrait recopier les deux listes et la
//! dérivation des clés — et ne verrait plus une mutation de la vraie.
//!
//! ⛔ **La langue est celle de l'INSTALLATION** (`state.config.locale`,
//! `KESH_LANG`), jamais la `accounting_language` de la société : c'est la langue
//! que l'interface affiche, et le journal se lit à l'écran.

use kesh_i18n::{I18nBundle, Locale};

/// Les types d'entité écrits par le code de production, **triés par code**.
///
/// ⚠️ Les codes au pluriel (`bank_imports`, `bank_profiles`,
/// `reconciliation_rules`) sont les codes **réels** de la base : ne pas les
/// « corriger ». Leur libellé, lui, est au singulier — il désigne une entrée.
pub const ENTITY_TYPES: &[&str] = &[
    "account",
    "api_key",
    "bank_account",
    "bank_imports",
    "bank_profiles",
    "bank_transaction",
    // Story 80-4a (#223) — les immeubles et leurs objets.
    "building",
    "building_unit",
    "company",
    "company_dunning_settings",
    "company_invoice_settings",
    "contact",
    "contact_person",
    "credit_note",
    "dunning_level",
    "email_template",
    "exchange_rate",
    "export",
    "fiscal_year",
    "imported_supplier_invoice",
    "installation",
    "invoice",
    "journal_entry",
    // Story 41-4a (#235) — une pièce jointe à une écriture.
    "journal_entry_document",
    "lease",
    "lettering",
    "mcp_key",
    "mcp_prompt",
    "mcp_send",
    "mcp_server_settings",
    "payment_batch",
    "product",
    "project",
    "reconciliation_rules",
    "report",
    "supplier_invoice",
    "user",
    // Story 86-1b — les activités TVA (TDFN, taux forfaitaire).
    "vat_activity",
    // Story tva1-1a (#394) — les codes TVA.
    "vat_code",
    // Story 87-5a — les acomptes du décompte annuel.
    "vat_instalment",
    // Story 86-1b — les taux nets des activités.
    "vat_net_rate",
    "vat_rate",
    // Story tva1-3 — les réglages TVA : inscription et année.
    "vat_registration",
    // Story 84-3a — les décomptes de TVA déposés.
    "vat_return",
    "vat_year",
];

/// Les actions écrites par le code de production, **triées par code**.
///
/// ⚠️ **Dix d'entre elles ne s'écrivent pas en toutes lettres** au site
/// d'appel : elles passent par une variable conditionnelle
/// (`user.role_changed`, `invoice.paid`…) ou par le helper `build_audit_entry`
/// des exercices comptables. Un inventaire par « littéraux » en manquait dix,
/// dont `invoice.paid`. C'est la garde de `tests/audit_label_registry.rs` qui
/// fixe cette liste, pas la lecture d'un humain.
///
/// ⚠️ `admin_break_glass_reset` **n'a pas de point** et reste une action.
pub const ACTIONS: &[&str] = &[
    "account.archived",
    "account.chart_loaded",
    "account.created",
    "account.freeze_restored",
    "account.frozen",
    "account.reactivated",
    "account.retyped",
    "account.unfrozen",
    "account.updated",
    "admin.backup_downloaded",
    "admin.backup_run",
    "admin.backup_schedule_updated",
    "admin.email_test",
    "admin.full_export",
    "admin.full_import",
    "admin.remember_device_disabled",
    "admin.session_settings_updated",
    "admin_break_glass_reset",
    "api_key.created",
    "api_key.revoked",
    "auth.password_changed",
    "auth.password_reset_completed",
    "auth.password_reset_requested",
    "auth.remember_device_login",
    "auth.session_theft_detected",
    "bank_account.archived",
    "bank_account.closed",
    "bank_account.created",
    "bank_account.opening_balance_entered",
    "bank_account.reopened",
    "bank_account.updated",
    "bank_import.created",
    "bank_import.deleted",
    "bank_import.entered_manually",
    "bank_profile.created",
    "bank_profile.deleted",
    "bank_profile.updated",
    "books.locked",
    "books.restored",
    "books.unlocked",
    "building.archived",
    "building.created",
    "building.deleted",
    "building.reactivated",
    "building.updated",
    "building_unit.archived",
    "building_unit.created",
    "building_unit.deleted",
    "building_unit.reactivated",
    "building_unit.updated",
    "company.created",
    "company.currency_settings_updated",
    "company.updated",
    "company_dunning_settings.updated",
    "company_invoice_settings.created",
    "company_invoice_settings.updated",
    "contact.archived",
    "contact.created",
    "contact.reactivated",
    "contact.updated",
    "contact_person.archived",
    "contact_person.created",
    "contact_person.updated",
    "credit_note.created",
    "dunning_level.created",
    "dunning_level.deleted",
    "dunning_level.updated",
    "email_template.restored_default",
    "email_template.updated",
    "exchange_rate.created",
    "exchange_rate.reset",
    "exchange_rate.updated",
    "exchange_rates.corrections_acknowledged",
    "exchange_rates.fetched",
    "exports.global",
    "fiscal_year.closed",
    "fiscal_year.created",
    "fiscal_year.rate_kinds_updated",
    "fiscal_year.reopened",
    "fiscal_year.updated",
    "fx_revaluation.posted",
    "imported_supplier_invoice.attached",
    "imported_supplier_invoice.completed",
    "imported_supplier_invoice.created",
    "imported_supplier_invoice.detached",
    "imported_supplier_invoice.discarded",
    "imported_supplier_invoice.reactivated",
    "installation.demo_seeded",
    "installation.repaired",
    "installation.reset",
    "installation.step_completed",
    "installation.ui_mode_changed",
    "invoice.cancelled",
    "invoice.created",
    "invoice.deleted",
    "invoice.dunning_paused",
    "invoice.dunning_resumed",
    "invoice.emailed",
    "invoice.original_pdf_attached",
    "invoice.paid",
    "invoice.partially_settled",
    "invoice.pdf_frozen",
    "invoice.pdf_refrozen",
    "invoice.project_reassigned",
    "invoice.reminder_cancelled",
    "invoice.reminder_sent",
    "invoice.settlement_cancelled",
    "invoice.unvalidated",
    "invoice.updated",
    "invoice.validated",
    "invoice.written_off",
    "journal_entry.created",
    "journal_entry.deleted",
    // Story 41-4a (#235) — les pièces jointes à une écriture.
    "journal_entry.document_added",
    "journal_entry.document_attached",
    "journal_entry.document_deleted",
    "journal_entry.duplicate_confirmed",
    // Story 82-2a — le geste « attributs de ligne ».
    "journal_entry.line_attributes_changed",
    // Story 110-3 — une trace par écriture modifiée par un changement de compte analytique.
    "journal_entry.project_reassigned",
    "journal_entry.reversed",
    "journal_entry.updated",
    "lease.archived",
    "lease.created",
    "lease.reactivated",
    "lease.updated",
    "lettering.created",
    "lettering.removed",
    "mcp.prompt_served",
    "mcp.tool_called",
    "mcp_key.created",
    "mcp_key.revoked",
    "mcp_key.send_validation_changed",
    "mcp_prompt.created",
    "mcp_prompt.standard_restored",
    "mcp_prompt.version_approved",
    "mcp_prompt.version_created",
    "mcp_prompt.version_refused",
    "mcp_send.approved",
    "mcp_send.refused",
    "mcp_server_settings.updated",
    "payment_batch.cancelled",
    "payment_batch.confirmed",
    "payment_batch.generated",
    // Story 89-1 (#1873, #1913) — la libération d'une facture d'un lot, et chaque
    // téléchargement du fichier (`details.first` au premier, qui le fige).
    "payment_batch.item_released",
    "payment_batch.pain001_downloaded",
    // Story 38-12a — le téléchargement par l'API PayPal (une entrée par
    // téléchargement, en plus de `bank_import.created` par devise).
    "paypal_download.created",
    // Story 38-11b — l'import du CSV PayPal d'un compte PayPal (une entrée par
    // import, en plus de `bank_import.created` par devise).
    "paypal_import.created",
    "product.archived",
    "product.created",
    // Stories 70-1a et 70-1b-4 (#1832) — l'ajout, le retrait et le remplacement d'un
    // prix daté d'un article.
    "product.price_added",
    "product.price_removed",
    "product.price_replaced",
    "product.updated",
    "project.archived",
    "project.created",
    "project.unarchived",
    "project.updated",
    // Story 38-11c2 — une proposition de la revue d'un compte de prestataire
    // acceptée (PayPal ; Wise et Stripe l'émettent telle quelle).
    "provider.proposal_accepted",
    "reconciliation.accepted",
    "reconciliation.cancelled",
    "reconciliation.entry_linked",
    "reconciliation.linked",
    "reconciliation.manual_matched",
    "reconciliation.rejected",
    "reconciliation.split_applied",
    "reconciliation.unrejected",
    "reconciliation_rule.applied",
    "reconciliation_rule.created",
    "reconciliation_rule.deleted",
    "reconciliation_rule.updated",
    "report.exported",
    "report.generated",
    // Story 40-8b — le téléchargement par l'API Stripe (une entrée par
    // téléchargement, en plus de `bank_import.created` par devise).
    "stripe_download.created",
    // Story 40-7b — l'import du rapport Stripe d'un compte Stripe (une entrée
    // par import, en plus de `bank_import.created` par devise).
    "stripe_import.created",
    "supplier_invoice.cancelled",
    "supplier_invoice.created",
    "supplier_invoice.deleted",
    "supplier_invoice.duplicate_confirmed",
    "supplier_invoice.paid",
    "supplier_invoice.settlement_cancelled",
    "supplier_invoice.unvalidated",
    "supplier_invoice.updated",
    "supplier_invoice.validated",
    "user.created",
    "user.disabled",
    "user.password_reset",
    "user.role_changed",
    "user.updated",
    // Story 86-1b — les activités TVA.
    "vat_activity.created",
    "vat_activity.deleted",
    "vat_activity.updated",
    // Story tva1-1a (#394) — les codes TVA et l'installation du jeu suisse.
    "vat_code.created",
    "vat_code.deleted",
    "vat_code.swiss_set_installed",
    "vat_code.updated",
    // Story 87-5a — les acomptes du décompte annuel : saisie, modification,
    // suppression, paiement rapproché et annulation de ce rapprochement.
    "vat_instalment.created",
    "vat_instalment.deleted",
    "vat_instalment.paid",
    "vat_instalment.payment_cancelled",
    "vat_instalment.updated",
    // Story 86-1b — les taux nets des activités.
    "vat_net_rate.deleted",
    "vat_net_rate.set",
    "vat_rate.created",
    "vat_rate.deactivated",
    "vat_rate.updated",
    // Story 84-3a — le brouillon d'un décompte de TVA, son dépôt et sa suppression.
    "vat_return.created",
    // Story 84-6a — une pièce jointe à un décompte déposé (XML envoyé, PDF du
    // portail, autre pièce).
    "vat_return.document_added",
    "vat_return.draft_deleted",
    "vat_return.filed",
    // Story tva4b-4 — le paiement d'un décompte rapproché d'une transaction
    // bancaire, et l'annulation de ce rapprochement.
    "vat_return.paid",
    "vat_return.payment_cancelled",
    // Story tva4b-3 — la référence RF et le montant à payer confirmés.
    "vat_return.payment_set",
    // Story 84-4a — la réouverture d'un décompte déposé (motif aux `details`).
    "vat_return.reopened",
    // Story tva4b-1 — la comptabilisation d'un décompte déposé (écriture de
    // décompte) et son annulation par contre-passation.
    "vat_return.settled",
    "vat_return.settlement_cancelled",
    // Story tva1-3 — toute mutation d'un réglage TVA (inscription ou année).
    "vat_settings.changed",
    // Story 87-3a — la transition convenu ↔ reçu confirmée (art. 106 OTVA).
    "vat_transition.posted",
    // Story 39-11b — l'import des relevés CSV d'un compte Wise (une entrée par
    // import, en plus de `bank_import.created` par fichier).
    "wise_import.created",
];

/// Préfixe de clé des types d'entité.
pub const PREFIX_ENTITY: &str = "entity";
/// Préfixe de clé des actions.
pub const PREFIX_ACTION: &str = "action";
/// Préfixe de clé des types d'auteur.
pub const PREFIX_ACTOR_TYPE: &str = "actor-type";

/// Dérive la clé i18n d'un code : `invoice.reminder_sent` →
/// `audit-log-action-invoice-reminder-sent`.
///
/// ⛔ **Une seule dérivation dans tout le dépôt.** La garde de
/// `tests/audit_label_registry.rs` appelle cette fonction ; si elle recopiait la
/// règle, une mutation de la vraie ne la ferait plus rougir.
pub fn message_key(prefix: &str, code: &str) -> String {
    format!("audit-log-{prefix}-{}", code.replace(['.', '_'], "-"))
}

/// Traduit un code, ou **rend le code** s'il est inconnu.
///
/// ⛔ **Le test d'appartenance n'est pas décoratif.** `I18nBundle::format` replie
/// sur le français puis rend **la clé brute** : appelé sur un code hors liste, il
/// afficherait `audit-log-action-foo-bar` à l'écran et dans le CSV.
///
/// Motif du repli sur le code : le journal conserve les codes des versions
/// antérieures, et un code futur ne doit rien casser. *(`journal_entry.updated`,
/// que la 24-4b avait cessé d'écrire, est de nouveau écrit depuis la Story 15-8a
/// et figure dans la liste.)*
fn label(i18n: &I18nBundle, locale: &Locale, prefix: &str, connus: &[&str], code: &str) -> String {
    if connus.contains(&code) {
        i18n.format(locale, &message_key(prefix, code), None)
    } else {
        code.to_string()
    }
}

/// Libellé d'un type d'entité, dans la langue de l'interface.
pub fn entity_type_label(i18n: &I18nBundle, locale: &Locale, code: &str) -> String {
    label(i18n, locale, PREFIX_ENTITY, ENTITY_TYPES, code)
}

/// Libellé d'une action, dans la langue de l'interface.
pub fn action_label(i18n: &I18nBundle, locale: &Locale, code: &str) -> String {
    label(i18n, locale, PREFIX_ACTION, ACTIONS, code)
}

/// Libellé d'un type d'auteur — `user` ou `api_key`, les deux seules valeurs
/// que la colonne `actor_type` peut porter.
pub fn actor_type_label(i18n: &I18nBundle, locale: &Locale, code: &str) -> String {
    label(i18n, locale, PREFIX_ACTOR_TYPE, ACTOR_TYPES, code)
}

/// Les deux valeurs de la colonne `actor_type`.
pub const ACTOR_TYPES: &[&str] = &["api_key", "user"];

#[cfg(test)]
mod tests {
    use super::*;

    /// Le bundle réel du dépôt — pas un double : ce qu'on veut savoir, c'est si
    /// les vrais catalogues répondent.
    fn bundle() -> I18nBundle {
        I18nBundle::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .expect("crates/kesh-api a un parent")
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("charger les catalogues du dépôt")
    }

    #[test]
    fn les_trois_listes_sont_triees_et_sans_doublon() {
        // Le tri n'est pas cosmétique : il rend le diff d'un ajout lisible, et
        // c'est ce qui permet de relire la liste contre la sortie de la garde.
        for (nom, liste) in [
            ("ENTITY_TYPES", ENTITY_TYPES),
            ("ACTIONS", ACTIONS),
            ("ACTOR_TYPES", ACTOR_TYPES),
        ] {
            let mut trie = liste.to_vec();
            trie.sort_unstable();
            assert_eq!(trie, liste.to_vec(), "{nom} n'est pas trié");
            trie.dedup();
            assert_eq!(trie.len(), liste.len(), "{nom} contient un doublon");
        }
    }

    #[test]
    fn la_cle_derive_du_code_en_remplacant_points_et_soulignes() {
        assert_eq!(
            message_key(PREFIX_ACTION, "invoice.reminder_sent"),
            "audit-log-action-invoice-reminder-sent"
        );
        // Sans point : le code le plus atypique du lot.
        assert_eq!(
            message_key(PREFIX_ACTION, "admin_break_glass_reset"),
            "audit-log-action-admin-break-glass-reset"
        );
        assert_eq!(
            message_key(PREFIX_ENTITY, "imported_supplier_invoice"),
            "audit-log-entity-imported-supplier-invoice"
        );
    }

    #[test]
    fn deux_codes_distincts_ne_produisent_jamais_la_meme_cle() {
        // ⛔ `.` et `_` deviennent TOUS DEUX `-` : `a.b` et `a_b` rendraient la
        // même clé, donc le même libellé pour deux codes différents — et le
        // journal afficherait « Facture payée » sur une autre action, sans que
        // rien ne rougisse. La dérivation n'est pas injective par construction ;
        // ce test atteste qu'elle l'est sur les codes réellement présents.
        for (prefixe, liste) in [
            (PREFIX_ENTITY, ENTITY_TYPES),
            (PREFIX_ACTION, ACTIONS),
            (PREFIX_ACTOR_TYPE, ACTOR_TYPES),
        ] {
            let mut vues: std::collections::HashMap<String, &str> =
                std::collections::HashMap::new();
            for &code in liste {
                let cle = message_key(prefixe, code);
                if let Some(autre) = vues.insert(cle.clone(), code) {
                    panic!("« {autre} » et « {code} » produisent la même clé « {cle} »");
                }
            }
        }
    }

    #[test]
    fn un_code_inconnu_rend_le_code_et_jamais_la_cle() {
        // ⛔ Le cœur du module. Sans le test d'appartenance, `format` rendrait
        // `audit-log-action-parti-en-vacances` — affiché tel quel à l'écran et
        // dans le CSV. Le journal porte des codes de versions antérieures, donc
        // ce chemin est emprunté pour de vrai, pas seulement en théorie.
        let b = bundle();
        for rendu in [
            action_label(&b, &Locale::FrCh, "parti.en_vacances"),
            entity_type_label(&b, &Locale::DeCh, "licorne"),
            actor_type_label(&b, &Locale::ItCh, "robot"),
        ] {
            assert!(
                !rendu.starts_with("audit-log-"),
                "le repli a laissé fuir une clé brute : {rendu}"
            );
        }
        assert_eq!(
            action_label(&b, &Locale::FrCh, "parti.en_vacances"),
            "parti.en_vacances"
        );
    }

    #[test]
    fn chaque_code_connu_se_traduit_dans_les_quatre_locales() {
        // ⚠️ Ce test ne remplace PAS la garde `tests/audit_label_registry.rs`.
        // `I18nBundle::format` replie sur le français : une clé présente en
        // `fr-CH` et absente en `de-CH` rendrait ici le texte français et
        // passerait. Seule la garde, qui lit les quatre `.ftl` directement, voit
        // une locale en retard.
        let b = bundle();
        for locale in Locale::ALL {
            for (prefixe, liste, traduire) in [
                (
                    PREFIX_ENTITY,
                    ENTITY_TYPES,
                    entity_type_label as fn(&I18nBundle, &Locale, &str) -> String,
                ),
                (PREFIX_ACTION, ACTIONS, action_label),
                (PREFIX_ACTOR_TYPE, ACTOR_TYPES, actor_type_label),
            ] {
                for &code in liste {
                    let rendu = traduire(&b, &locale, code);
                    assert_ne!(
                        rendu,
                        message_key(prefixe, code),
                        "aucune traduction pour {code} en {locale}"
                    );
                    assert!(!rendu.is_empty(), "libellé vide pour {code} en {locale}");
                }
            }
        }
    }

    #[test]
    fn le_libelle_de_la_reimputation_par_ecriture_est_dit_dans_les_quatre_langues() {
        // Story 110-3 (#1450) : l'*Historique* d'une écriture réimputée montre ce
        // libellé, jamais le code ni la clé. Le texte exact, par le bundle réel.
        let b = bundle();
        for (locale, attendu) in [
            (Locale::FrCh, "Compte analytique de l'écriture changé"),
            (Locale::DeCh, "Analytisches Konto der Buchung geändert"),
            (Locale::EnCh, "Journal entry analytical account changed"),
            (Locale::ItCh, "Conto analitico della registrazione cambiato"),
        ] {
            assert_eq!(
                action_label(&b, &locale, "journal_entry.project_reassigned"),
                attendu
            );
        }
    }
}
