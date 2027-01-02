//! Story 94-5 (#1760, D9) — sondes de l'outil lexical partagé `lexique` : la forme des
//! items `#[cfg(test)]` et les chaînes brutes d'octets (`br"…"`).
//!
//! Elles vivent **dans ce seul binaire** : `lexique/mod.rs` est inclus par `#[path]` dans
//! six binaires de test, et des sondes écrites dedans tourneraient autant de fois.
//!
//! Chaque sonde part de texte construit (un cas qui rougit si l'outil retombe dans son
//! défaut : un `#[cfg(test)] mod x;` masquait tout jusqu'à la `{` suivante), puis le test
//! des **items réels** range chaque `#[cfg(test)]` de `crates/*/src` dans une forme
//! connue : aucun ne reste « autre ».

#[path = "lexique/mod.rs"]
mod lexique;

use lexique::{FormeItem, blocs_de_test, decouper, item_de_test, racine_crates, sources};

/// La source dont les items `#[cfg(test)]` sont remplacés par des espaces (masque, comme
/// pour les gardes lexicales).
fn sans_tests(source: &str) -> String {
    let (_, masque) = decouper(source);
    let blocs = blocs_de_test(&masque);
    let mut m = masque.into_bytes();
    for (de, a) in blocs {
        for x in m.iter_mut().take(a + 1).skip(de) {
            if *x != b'\n' {
                *x = b' ';
            }
        }
    }
    String::from_utf8(m).unwrap()
}

/// Le code de production reste lu, l'item de test disparaît.
fn controle(source: &str, retire: &str, reste: &str) {
    let lu = sans_tests(source);
    assert!(
        !lu.contains(retire),
        "« {retire} » devait être retiré : {lu}"
    );
    assert!(lu.contains(reste), "« {reste} » devait rester lu : {lu}");
}

#[test]
fn un_item_sans_accolades_ne_masque_rien() {
    // Le défaut de #1760 : `mod x;` masquait jusqu'à la `{` suivante.
    controle(
        "#[cfg(test)]\nmod essai;\npub mod prod;\nfn code() { PROD_A(1); }\n",
        "mod essai",
        "PROD_A(1)",
    );
    controle(
        "#[cfg(test)]\n#[path = \"x_tests.rs\"]\nmod tests;\nfn code() { PROD_B(1); }\n",
        "x_tests",
        "PROD_B(1)",
    );
    controle(
        "#[cfg(test)]\npub(crate) mod synthetique;\nfn code() { PROD_C(1); }\n",
        "synthetique",
        "PROD_C(1)",
    );
    controle(
        "#[cfg(test)]\nuse a::{b, c};\nfn code() { PROD_D(1); }\n",
        "use a",
        "PROD_D(1)",
    );
    controle(
        "#[cfg(test)]\nconst X: [u8; 2] = [1, 2];\nfn code() { PROD_E(1); }\n",
        "const X",
        "PROD_E(1)",
    );
    controle(
        "#[cfg(test)]\npub(crate) const P: &[(u32, u32)] = &[\n    (1, 2),\n];\nfn code() { PROD_F(1); }\n",
        "(1, 2)",
        "PROD_F(1)",
    );
}

#[test]
fn un_item_a_accolades_est_retire_entier_et_la_suite_reste_lue() {
    controle(
        "#[cfg(test)]\npub(crate) mod test_helpers {\n    fn t() { TEST_A(1); }\n}\nfn code() { PROD_G(1); }\n",
        "TEST_A(1)",
        "PROD_G(1)",
    );
    controle(
        "#[cfg(test)]\nmod x { fn t() { TEST_B(1); } }\nfn code() { PROD_H(1); }\n",
        "TEST_B(1)",
        "PROD_H(1)",
    );
    controle(
        "#[cfg(test)]\nfn f() -> [u8; 3] { TEST_C(1); [0; 3] }\nfn code() { PROD_I(1); }\n",
        "TEST_C(1)",
        "PROD_I(1)",
    );
    controle(
        "struct S {\n    #[cfg(test)]\n    fn d(&self) { TEST_D(1); }\n    fn p(&self) { PROD_J(1); }\n}\n",
        "TEST_D(1)",
        "PROD_J(1)",
    );
}

#[test]
fn une_chaine_brute_d_octets_est_lue_comme_brute() {
    // `br"\"` : l'antislash final n'échappe rien ; la `{` qui suit n'est pas dans la chaîne.
    let (litteraux, masque) =
        decouper("fn f() { let _ = br\"\\\"; X(1) }\nfn g() { let _ = br#\"}\"#; X(2) }\n");
    assert_eq!(litteraux.len(), 2, "deux littéraux bruts attendus");
    assert!(
        masque.contains("X(1)") && masque.contains("X(2)"),
        "{masque}"
    );
    assert_eq!(
        masque.matches('{').count(),
        masque.matches('}').count(),
        "{masque}"
    );
    // Un identifiant qui finit par `b` n'ouvre pas une chaîne brute.
    let (litteraux, _) = decouper("fn f() { let ab = 1; let _ = ab; let r = 2; }\n");
    assert!(litteraux.is_empty());
}

/// La tête d'un item de test, sans numéro de ligne : après les attributs et la visibilité, le
/// texte jusqu'au premier `{`, `;`, `=` ou `:` (jusqu'au `(` d'une `fn`), blancs repliés
/// (`mod essai_groupes`, `fn literal_hazards`, `const X`).
fn tete_d_item(masque: &str, depuis: usize) -> String {
    let b = masque.as_bytes();
    let mut i = depuis;
    loop {
        while b.get(i).is_some_and(|c| c.is_ascii_whitespace()) {
            i += 1;
        }
        if masque[i..].starts_with("#[") {
            let mut prof = 0usize;
            while i < b.len() {
                match b[i] {
                    b'[' => prof += 1,
                    b']' => {
                        prof -= 1;
                        if prof == 0 {
                            i += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
        } else {
            break;
        }
    }
    let reste = &masque[i..];
    let reste = match reste.strip_prefix("pub") {
        Some(r) if r.starts_with(|c: char| c.is_whitespace() || c == '(') => {
            let r = r.trim_start();
            match r.strip_prefix('(') {
                Some(x) => x.split_once(')').map_or("", |(_, y)| y),
                None => r,
            }
        }
        _ => reste,
    };
    let fin = reste.find(['{', ';', '=', ':']).unwrap_or(reste.len());
    let mut tete = &reste[..fin];
    if tete.contains("fn ") {
        tete = &tete[..tete.find('(').unwrap_or(tete.len())];
    }
    tete.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Les `#[cfg(test)]` de `crates/*/src` (hors commentaires et chaînes), avec leur tête et leur forme.
fn items_reels() -> Vec<(String, String, FormeItem)> {
    let mut chemins = Vec::new();
    for c in std::fs::read_dir(racine_crates()).unwrap() {
        let c = c.unwrap().path();
        if c.is_dir() && c.join("src").is_dir() {
            sources(&c.join("src"), &mut chemins);
        }
    }
    chemins.sort();
    let mut out = Vec::new();
    for p in chemins {
        let source = std::fs::read_to_string(&p).unwrap();
        let (_, masque) = decouper(&source);
        let rel = p
            .strip_prefix(racine_crates())
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let mut depuis = 0;
        while let Some(n) = masque[depuis..].find("#[cfg(test)]") {
            let pos = depuis + n;
            depuis = pos + "#[cfg(test)]".len();
            let (forme, _) = item_de_test(&masque, depuis)
                .unwrap_or_else(|| panic!("{rel} : item de test sans fin"));
            out.push((rel.clone(), tete_d_item(&masque, depuis), forme));
        }
    }
    out
}

/// Preuve sur les items réels : chaque `#[cfg(test)]` de `crates/*/src` se range dans une
/// forme connue (aucun ne reste « autre »), et les formes qui avaient posé #1760 sont celles
/// que l'on croit.
#[test]
fn chaque_item_de_test_des_sources_se_range_dans_une_forme_connue() {
    let items = items_reels();
    assert!(items.len() > 200, "anti-muet : {} items lus", items.len());
    let inconnus: Vec<String> = items
        .iter()
        .filter(|(_, _, f)| *f == FormeItem::Inconnue)
        .map(|(f, t, _)| format!("{f} : {t}"))
        .collect();
    assert!(
        inconnus.is_empty(),
        "items de test d'une forme inconnue : {inconnus:#?}"
    );
    // L'ensemble clos des items qui ne sont pas un `mod tests { … }` ordinaire, repérés par
    // fichier, tête et forme, **sans numéro de ligne** (une ligne ajoutée plus haut dans un
    // fichier de production ne doit pas rougir ce test). Un item ajouté, retiré ou renommé
    // rougit : on le range alors ici, avec sa forme.
    // Une tranche, non un tableau de taille fixe : la taille n'est plus une copie du compte
    // (revue P2 de la fusion de la v0.26.0 dans la release des Epics 81 à 83).
    let attendus: &[(&str, &str, FormeItem)] = &[
        (
            "kesh-api/src/auth/bootstrap.rs",
            "mod installations_atteintes",
            FormeItem::ModSansCorps,
        ),
        ("kesh-api/src/auth/jwt.rs", "fn decode", FormeItem::Fonction),
        ("kesh-api/src/auth/jwt.rs", "fn encode", FormeItem::Fonction),
        (
            "kesh-api/src/config.rs",
            "mod cookie_secure_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/config.rs",
            "mod mot_de_passe_base_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/config.rs",
            "mod smtp_config_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/config.rs",
            "mod test_helpers",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/pre_upgrade_backup.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-api/src/qr_decode.rs",
            "mod synthetique",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-api/src/routes/bank_imports.rs",
            "mod file_hash_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/bank_imports.rs",
            "mod import_create_error_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/bank_imports.rs",
            "mod legacy_alias_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/bank_statements_manual.rs",
            "mod tests_arrondi_48_11",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/invoice_email.rs",
            "fn code",
            FormeItem::Fonction,
        ),
        (
            "kesh-api/src/routes/invoice_email.rs",
            "fn details",
            FormeItem::Fonction,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod batch_classification_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod candidate_order_tests",
            FormeItem::ModAvecCorps,
        ),
        // Story 108-1 : les aides communes des tests du constructeur `DATABASE_ERROR`
        // (`pub(crate)`, importées par les tests des autres fichiers de routes).
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod database_error_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod debit_settlement_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod fx_failed_proposal_tests",
            FormeItem::ModAvecCorps,
        ),
        // Story 110-6 : le libellé par défaut d'un rapprochement manuel (#935).
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod libelle_manuel_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod non_credit_settlement_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod period_lock_tests",
            FormeItem::ModAvecCorps,
        ),
        // Story 120-1 : la facture désignée par la référence QR (#2092).
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod rule_mask_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod row_review_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod unreject_classification_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/supplier_invoices.rs",
            "mod scan_qr_tests",
            FormeItem::ModAvecCorps,
        ),
        // 111-1 (#825) : la conversion du corps de création en facture fournisseur, avec ses
        // planchers contrôlés en tête de route.
        (
            "kesh-api/src/routes/supplier_invoices.rs",
            "mod to_new_supplier_invoice_tests",
            FormeItem::ModAvecCorps,
        ),
        ("kesh-api/src/util.rs", "fn code", FormeItem::Fonction),
        (
            "kesh-core/src/bank_imports/manual.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/exchange_rates/parse.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/buildings/mod.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/leases/mod.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-db/src/post_restore.rs",
            "fn literal_hazards",
            FormeItem::Fonction,
        ),
        (
            "kesh-db/src/post_restore.rs",
            "fn writes_data",
            FormeItem::Fonction,
        ),
        (
            "kesh-db/src/repositories/accounts.rs",
            "mod mirror_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-db/src/repositories/company_invoice_settings.rs",
            "mod designated_changes_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-db/src/repositories/installation_settings.rs",
            "async fn update_session_idle_minutes",
            FormeItem::Fonction,
        ),
        (
            "kesh-db/src/repositories/journal_entries.rs",
            "mod verdict_de_datation",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-payment/src/pain001/mod.rs",
            "mod golden",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-qrbill/src/pdf.rs",
            "fn lignes_adresse",
            FormeItem::Fonction,
        ),
        (
            "kesh-qrbill/src/pdf.rs",
            "mod pagination",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-qrbill/src/texte.rs",
            "const PLAGES_4_1_1",
            FormeItem::ConstOuStatic,
        ),
        (
            "kesh-qrbill/src/texte.rs",
            "fn caracteres_4_1_1",
            FormeItem::Fonction,
        ),
        // Story 116-6 : le compteur d'appels du test qui borne le coût des noms.
        (
            "kesh-reconciliation/src/matching.rs",
            "fn count_name_words_call",
            FormeItem::Fonction,
        ),
        (
            "kesh-report/src/lib.rs",
            "mod essai_groupes",
            FormeItem::ModSansCorps,
        ),
        // Release des Epics 81, 82, 83 et des gels de l'Epic 88, à la fusion de la v0.26.0 : les
        // modules de test de la TVA et des gels, hors `mod tests { }` ou nommés autrement.
        (
            "kesh-api/src/routes/contrepartie_tva.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-api/src/routes/vat.rs",
            "mod tests_message_requete",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/services/formulaire_tva.rs",
            "mod tests_83_2a",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/services/vat_xml.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_assistant.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 87-4 : les tests de l'échéancier, à côté (`vat_calendar_tests.rs`).
        (
            "kesh-core/src/accounting/vat_calendar.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 87-3a : les tests du bloc des comptes différés, à côté.
        (
            "kesh-core/src/accounting/vat_concordance.rs",
            "mod differes_tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_concordance.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 87-5a : les tests des acomptes, à côté (`vat_instalments_tests.rs`).
        (
            "kesh-core/src/accounting/vat_instalments.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_form.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 86-5a1 : les tests de la méthode simple, fichier à part.
        (
            "kesh-core/src/accounting/vat_form.rs",
            "mod tests_simple",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_lines.rs",
            "mod controles_tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_lines.rs",
            "mod plan_tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_recoding.rs",
            "mod appariement_tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_recoding.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_settings.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story tva4b-1 — les tests de l'écriture de décompte (`#[path]`).
        (
            "kesh-core/src/accounting/vat_settlement.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story tva4b-3 — les tests du paiement d'un décompte et de la
        // référence RF (`#[path]`).
        (
            "kesh-core/src/accounting/vat_payment.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 87-1a — les tests du mode reçu à la validation (`#[path]`).
        (
            "kesh-core/src/accounting/vat_received.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 87-2a — les tests du calcul du transfert (`#[path]`).
        (
            "kesh-core/src/accounting/vat_transfert.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/types/creditor_reference.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-db/src/repositories/journal_entries.rs",
            "mod conversion_des_gels",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-report/src/csv.rs",
            "mod tests_formulaire_tva",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-report/src/lib.rs",
            "mod vat_form_fixture",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-report/src/pdf/vat_form.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Epic 84, unis par la fusion de la v0.26.0 : les tests du service des dépôts (84-3a),
        // de la concordance annuelle (84-5), du modèle des décomptes (84-1) et des taux figés
        // (84-2).
        (
            "kesh-api/src/services/depots_tva.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_annual.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 86-1a : les tests des règles des activités et des taux nets, dans
        // `vat_activities_tests.rs`.
        (
            "kesh-core/src/accounting/vat_activities.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 86-3 : les tests du calcul des parts, dans `vat_activity_shares_tests.rs`.
        (
            "kesh-core/src/accounting/vat_activity_shares.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 85-3 : les tests du pied, dans `pied_tests.rs`.
        (
            "kesh-core/src/accounting/pied.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 85-4a : les tests des documents de vente codés, à part.
        (
            "kesh-core/src/accounting/vat_lines_documents.rs",
            "mod refus_vente_tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_lines_documents.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 87-3a : les tests de la transition convenu ↔ reçu, à côté.
        (
            "kesh-core/src/accounting/vat_mode_transition.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_returns.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-db/src/repositories/vat_rates.rs",
            "mod taux_figes",
            FormeItem::ModAvecCorps,
        ),
        // #2378 : les comptes de contrepartie d'une proposition d'`/accept`.
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod accept_proposal_tests",
            FormeItem::ModAvecCorps,
        ),
    ];
    // Les `mod tests { … }` ordinaires sont hors du tableau : ce test tient la forme des autres
    // items, non la présence de tests dans un fichier.
    let mut vus: Vec<String> = items
        .iter()
        .filter(|(_, t, f)| !(t == "mod tests" && *f == FormeItem::ModAvecCorps))
        .map(|(f, t, forme)| format!("{f} | {t} | {forme:?}"))
        .collect();
    vus.sort();
    let mut voulus: Vec<String> = attendus
        .iter()
        .map(|(f, t, forme)| format!("{f} | {t} | {forme:?}"))
        .collect();
    voulus.sort();
    assert_eq!(
        vus, voulus,
        "ensemble clos des items de test hors `mod tests {{ }}`"
    );
    assert!(
        items
            .iter()
            .any(|(f, _, forme)| f == "kesh-qrbill/src/pdf.rs" && *forme == FormeItem::Fonction),
        "kesh-qrbill/src/pdf.rs : `fn lignes_adresse` sous #[cfg(test)]"
    );
}
