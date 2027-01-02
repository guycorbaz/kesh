//! Tests d'intégration — Story 10-2 AC #15.
//!
//! Vérifie le upgrade path : une DB partiellement migrée préserve les
//! données quand `MIGRATOR.run()` applique les migrations restantes.
//! Vérifie aussi la downgrade protection (un binaire ancien refuse de
//! boot sur une DB avec `kesh_version_min_required` supérieur).
//!
//! ⚠️ Le test `upgrade_path_preserves_data` utilise
//! `#[sqlx::test(migrations = false)]` — pas `#[sqlx::test]` par défaut,
//! qui appliquerait `./migrations` automatiquement (`MigrationsOpt::
//! InferredPath`, cf. `sqlx-macros-core-0.9.1/src/test_attr.rs:151`).
//! Avec `migrations = false` (mapped à `MigrationsOpt::Disabled`, cf.
//! `MigrationsOpt`), la DB éphémère reste vide pour que le test
//! contrôle l'application progressive des migrations.

// `#[allow(dead_code)]` : ce fichier garde sa propre `apply_migrations_up_to`
// (qui porte la garde de frontière) et n'emprunte à `common` que
// `migrations_before`, par appel qualifié (Story 26-1, C-26-1-26).
#[allow(dead_code)]
mod common;

/// Story 35-5a0 — la date du jour de l'horloge de test.
#[allow(dead_code)]
#[path = "support/jour.rs"]
mod jour;

use kesh_db::entities::Acteur;
use kesh_db::version::{
    DowngradeCheckOutcome, VersionError, check_downgrade_protection, record_boot_version,
};
use sqlx::MySqlPool;
use sqlx::migrate::Migrator;
use std::borrow::Cow;

/// Story 85-3 — le TTC scalaire d'une facture **d'avant la règle par pièce** (forme
/// de la livraison de 85-2, figée ici) : sur un schéma d'avant la migration
/// `20261216000001_vat_documents`, la colonne `invoices.vat_rounding` qu'emploient
/// les formes courantes n'existe pas. Le « avant » d'une montée se mesure par
/// cette forme, le « après » par les formes courantes, sur des pièces que la
/// migration pose en `per_line` : leur égalité est la garantie que la règle ne
/// change aucun montant d'une pièce existante.
const TTC_AVANT_85_3: &str = "((SELECT COALESCE(SUM(l.line_total + ROUND(l.line_total * l.vat_rate / 100, 2)), 0) \
     FROM invoice_lines l WHERE l.invoice_id = i.id) + i.rounding_amount)";
/// L'avoir émis d'une facture, même forme figée (85-2).
const AVOIR_AVANT_85_3: &str = "((SELECT COALESCE(SUM(cl.line_total + ROUND(cl.line_total * cl.vat_rate / 100, 2)), 0) \
     FROM credit_note_lines cl INNER JOIN credit_notes cn ON cn.id = cl.credit_note_id \
     WHERE cn.invoice_id = i.id AND cn.status = 'issued') \
     + (SELECT COALESCE(SUM(cn.rounding_amount), 0) FROM credit_notes cn \
     WHERE cn.invoice_id = i.id AND cn.status = 'issued'))";

/// `(TTC, reste dû)` d'une facture par les formes d'avant la règle par pièce.
async fn ttc_et_reste_avant_85_3(
    pool: &MySqlPool,
    invoice_id: i64,
) -> (rust_decimal::Decimal, rust_decimal::Decimal) {
    use kesh_db::repositories::invoice_settlements::INVOICE_SETTLED_SUBQUERY_SQL;
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {TTC_AVANT_85_3}, ({TTC_AVANT_85_3} - {AVOIR_AVANT_85_3} - \
         {INVOICE_SETTLED_SUBQUERY_SQL}) FROM invoices i WHERE i.id = ?"
    )))
    .bind(invoice_id)
    .fetch_one(pool)
    .await
    .expect("TTC et reste dû d'avant 85-3")
}

/// Helper : applique les `n` premières migrations historiques via
/// sub-Migrator. Le champ `Migrator::migrations` est `pub Cow<'static,
/// [Migration]>` en sqlx 0.9.1 (`migrate/migrator.rs`, `#[doc(hidden)]`
/// + commentaire « semver-exempt »).
///
/// Préserve les checksums SHA-384 réels → `MIGRATOR.run()` final ne
/// déclenche pas `MigrateError::VersionMismatch`.
async fn apply_migrations_up_to(
    pool: &MySqlPool,
    n: usize,
) -> Result<(), sqlx::migrate::MigrateError> {
    let all = &kesh_db::MIGRATOR.migrations;
    assert!(
        n <= all.len(),
        "apply_migrations_up_to: n={} > total={} — vérifier que le calcul \
         `total - 90` (fenêtre d'upgrade, FRONTIÈRE figée à 34) reste \
         cohérent avec l'ajout de migrations futures. Si une migration a été ajoutée à \
         la branche, l'assertion `total == 124` du test upgrade_path_preserves_data \
         doit également échouer, c'est son rôle : elle signale qu'il faut décider \
         explicitement si la fenêtre s'élargit (bumper `total` seul) ou si la \
         frontière doit rester à 34 (bumper `total` ET la fenêtre). Cf. garde-fou \
         P6 de CLAUDE.md.",
        n,
        all.len()
    );
    let sub = Migrator {
        migrations: Cow::Borrowed(&all[..n]),
        ignore_missing: kesh_db::MIGRATOR.ignore_missing,
        locking: kesh_db::MIGRATOR.locking,
        no_tx: kesh_db::MIGRATOR.no_tx,
        ..Migrator::DEFAULT
    };
    sub.run(pool).await
}

/// AC #15a — cas générique upgrade path : `total - 90` migrations appliquées
/// (**34** à ce jour) + seed + `MIGRATOR.run()` final, qui applique les **90**
/// dernières. Assertion : seed préservé à travers la fenêtre d'upgrade.
///
/// ⚠️ Les nombres ci-dessus se recomptent, ils ne se relisent pas — cf. le
/// commentaire de la frontière dans le corps de la fonction, qui explique
/// pourquoi la fenêtre ne couvre **pas** la Story 10-2 malgré ce que ce
/// doc-comment a longtemps affirmé (il annonçait « 23 appliquées » et « les 5
/// dernières », trois nombres faux depuis plusieurs Epics ; corrigés ici en
/// revue de code 16-1a passe 5, la passe 2 n'ayant amendé que le commentaire
/// inline, 47 lignes plus bas, en laissant celui-ci le contredire).
#[sqlx::test(migrations = false)]
async fn upgrade_path_preserves_data(pool: MySqlPool) {
    // Total migrations attendues : 26 historiques + _kesh_version (Story 10-2)
    // + companies_is_stub (Story v011-2) + bank_accounts_archived (Story v014-1)
    // + api_keys & audit_log_actor (Story 17-2a)
    // + users_email & password_reset_tokens (Story 17-4a)
    // + vat_rates_crud (Story 11-1) + vat_accounts_config (Story 18-1a)
    // + credit_notes (Story 12-1) + supplier_invoices (Story 12-2) + payment_batches (Story 12-3)
    // + imported_supplier_invoices (Story 12-5b) + projects_analytics (Story 19-1) + supplier_invoices_project (Story 19-3)
    // + invoices_project (Story 19-4) + reconciliation_rules_default_project (Story 19-5) = 43
    // + structured_addresses + person_names + contact_persons (#213) = 46
    // + email_templates (Story 20-1, #224) = 47
    // + contacts_language_salutation + invoices_emailed + companies_email (Story 20-3b1) = 50
    // + contacts_default_payment_terms_days (Story 21-1, #245) = 51.
    // + dunning_config + email_templates_reminder (Story 21-3, #231) = 53.
    // + invoice_reminders (Story 21-5a, #231) = 54.
    // + accounts_role_postable (Story 14-3a, #269) = 55.
    // + invoice_lines_revenue_account (Story 16-1a, #152) = 56.
    // + invoice_lines_revenue_account_backfill (Story 16-1a-bis, #152) = 57.
    // + products_default_revenue_account (Story 16-2a, #144) = 58.
    // + companies_phone_website (Story 16-3a, #151) = 59.
    // + contacts_client_number (Story 16-3b, #151) = 60.
    // + contacts_client_number_canonical (Story 22-1, #294/#295) = 61.
    // + invoice_settlements (Story 24-2, #371) = 62.
    // + invoice_settlements_type (Story 24-3, #372) = 63.
    // + journal_entries_reversal (Story 24-4a, #380) = 64,
    // + companies_books_lock (Story 24-4c, #380) = 65,
    // + closing_accounts_not_postable (Story 24-5, #375) = 66,
    // + audit_log_actor_label (Story 25-1a, #376) = 67,
    // + audit_log_company_id (Story 25-1c-zero, refs #378) = 68,
    // + journal_entry_number_sequences (Story 25-2-c, refs #381) = 69,
    // + invoice_settings_rounding_account (Story 25-4-c3-a1, refs #476) = 70,
    // + invoice_rounding_5_centimes (Story 25-4-c4-a, refs #494) = 71,
    // + invoice_minimum_amount (Story 25-4-e, refs #495) = 72,
    // + invoice_settings_write_off_accounts (Story 25-4-d1, refs #384) = 73,
    // + invoice_settlements_write_off (Story 25-4-d2a, refs #384) = 74,
    // + invoices_frozen_pdf (Story 25-6-b, refs #387) = 75,
    // + journal_entry_lines_lettering (Story 15-1a-i, refs #518) = 76,
    // + lettering_documents_backfill + lettering_reversal_pairs_backfill
    //   (Story 15-1a2-ii, refs #518) = 78,
    // + bank_profiles_debit_sign (Story 26-1, refs #620 #621) = 79,
    // + bank_accounts_description (Story 26-2a, refs #622) = 80,
    // + bank_accounts_closed_on (Story 28-4a, refs #642) = 81,
    // + imported_documents_without_qr (Story 30-2a, refs #685) = 82,
    // + backup_schedule (Story 31-1c, refs #503) = 83.
    // + mcp_keys_and_server_settings (Story 32-5, refs #723) = 84.
    // + mcp_sends (Story 32-8a, refs #723) = 85.
    // + mcp_prompts (Story 32-10a-i, refs #723) = 86.
    // + bank_imports_manual_source (Story v016-2a, refs #816) = 87.
    // + supplier_invoices_draft (Story v017-4a, refs #849) = 88.
    // + installation_settings (Story v0172-session, refs #876, refs #891) = 89.
    // + supplier_invoice_internal_number (Story 33-1a, refs #926) = 90.
    // + bank_accounts_without_iban (Story 34-11a1, refs #972) = 91.
    // + multi_currency_settings (Story 37-1) = 92.
    // + exchange_rates (Story 37-2) = 93.
    // + journal_lines_foreign_currency (Story 37-3a) = 94.
    // + grouped_settlements (Story 43-1a, refs #823) = 95.
    // + invoice_line_types (Story 49-1a, refs #1242) = 96.
    // + paypal_import (Story 38-11b, Epic 38) = 97 (reprise de `main`, 2026-11-24).
    // + stripe_import (Story 40-7b, Epic 40) = 98 (reprise de `main` à 1e23edb55, 2026-11-25).
    // + account_mirror (Story 47-1, Epic 47) = 99 (sur `main` à 0c44f7d1a, 2026-11-28).
    // + dunning_fee_collection (Story 67-1a, refs #401) = 100 (fusion de l'Epic 67 dans
    //   release/2026-12-05, 2026-12-04 : les deux côtés gardés).
    // + vat_codes (Story 81-1a, Epic 81) = 101 (reprise de `main` à a3edf190c, 2026-12-05).
    // + vat_settings (Story 81-3, Epic 81) = 102.
    // + journal_lines_vat (Story 81-4a, Epic 81) = 103 (reprise de l'epic après
    //   la fusion de la 81-3, 2026-12-05 : les deux côtés gardés).
    // + vat_jurisdiction (Story 81-1c, Epic 81) = 104 (sur la branche de l'Epic 81).
    // + account_freezes (Story 88-1a, Epic 88) = 105 (fusion de l'Epic 88 puis de la
    //   81-1c dans epic/82-saisie-recodage, 2026-12-05 : les deux côtés gardés ; 101
    //   sur la branche de l'Epic 88).
    // + payment_batch_pain001_download (Story 89-1, refs #1873) = 106 (101 sur `main`,
    //   v0.25.0 ; fusion de `main` dans epic/82-saisie-recodage, 2026-12-07 : les deux
    //   côtés gardés, et vat_jurisdiction renumérotée 20261205000002, la version
    //   20261205000001 étant déjà publiée par la 89-1).
    // + remember_device (Story 2067a, refs #2067) = 107 (102 sur `main` ; fusion de la
    //   PR #1997 dans release/2026-12-18, 2026-12-17 : les deux côtés gardés).
    // + vat_returns (Story 84-1, Epic 84) = 108 (107 sur la branche de l'Epic 84 ;
    //   fusion de la PR #2157 dans release/2026-12-18, 2026-12-17 : les deux côtés gardés).
    // + vat_return_payment (Story tva4b-1, Epic TVA-4b) = 109 (108 sur la branche de
    //   l'Epic 104 ; fusion de la PR #2158 dans release/2026-12-18, 2026-12-17 : les deux
    //   côtés gardés).
    // + difference_rounding_threshold (Story 101-9a, refs #2050) = 110 (103 sur la branche
    //   de l'Epic 101 ; fusion de l'Epic 101 dans release/2026-12-18, 2026-12-17 : les deux
    //   côtés gardés).
    // + vat_documents (Story 85-2, Epic 85) = 108 et + invoice_reverse_charge (Story 85-6b1,
    //   Epic 85) = 109 sur la branche de l'Epic 85 ; reprise de main (v0.27.0) dans
    //   epic/tva-5-documents, 2026-12-18 : les deux côtés gardés = 112.
    // Reprise de l'Epic 85 dans epic/tva-7-recu (après l'Epic 104) : les trois gardées = 110.
    // (Ligne rétablie par la Story 87-6b, effacée par la reprise de l'Epic 85 finale.)
    // + vat_instalments (Story 87-5a, Epic 87) = 111 sur la branche de l'Epic 87 ;
    //   reprise de l'Epic 85 finale (32c3fe515) dans epic/tva-7-recu : les deux côtés
    //   gardés = 113.
    // + vat_activities (Story 86-1a, Epic 86) = 110 sur la branche de l'Epic 86 ; reprise
    //   de l'Epic 85 repris (v0.27.0) dans epic/tva-6-tdfn : les deux côtés gardés = 113.
    // + journal_line_vat_activity (Story 86-3b, Epic 86) = 114.
    // Jonction des Epics 86 et 87 (epic/tva-tdfn-et-recu) : les deux côtés gardés = 115.
    // + journal_entry_documents (Story 41-3, Epic 41, refs #235) = 113 sur la branche de
    //   l'Epic 41 ; base commune des Epics 86, 87 et 41 : les deux côtés gardés = 116.
    // + invoice_external (Story 115-1, Epic 115, refs #1609) = 117.
    // + invoice_external_fields (Story 115-3b, Epic 115, refs #1609) = 118.
    // + leases (Story 80-1a, refs #223), invoice_lease_link (80-5a), company_manages_leases
    //   (80-6) et lease_parties (116-3) = 116 sur la branche des loyers ; réunion avec la
    //   v0.32.0 : les deux côtés gardés = 122.
    // + rent_early_settlement (Story 116-1, refs #223) = 123.
    // + product_prices (Story 70-1a, refs #1832), datée 20261224000001 = 124.
    let total = kesh_db::MIGRATOR.migrations.len();
    assert_eq!(
        total, 124,
        "124 migrations attendues (110 de la v0.27.0 + Story 85-2 : vat_documents \
         + Story 85-6b1 : invoice_reverse_charge + Story 86-1a : vat_activities \
         + Story 86-3b : journal_line_vat_activity + Story 87-5a : vat_instalments \
         + Story 41-3 : journal_entry_documents + Story 115-1 : invoice_external \
         + Story 115-3b : invoice_external_fields + Story 80-1a : leases \
         + Story 80-5a : invoice_lease_link + Story 80-6 : company_manages_leases \
         + Story 116-3 : lease_parties + Story 116-1 : rent_early_settlement \
         + Story 70-1a : product_prices)"
    );

    // Étape 1 : applique toutes les migrations sauf les 90 dernières. La
    // fenêtre d'upgrade démarre donc à la 35ᵉ, `20260614000001_vat_accounts_config`
    // (Story 18-1a), et court jusqu'à la dernière du dépôt. Ne pas ré-énumérer
    // ici les migrations de la fenêtre : une liste nominative se périme à chaque
    // ajout sans que rien ne le signale — c'est précisément la dérive constatée
    // plus bas. Le seul nombre qui fait foi est celui du `total - N` ci-dessous.
    //
    // Note `total - N` : expression relative à la longueur totale, tandis que
    // l'assertion `total == 124` ci-dessus est INTENTIONNELLEMENT codée en dur
    // pour fail-loud sur toute évolution non revue. À chaque migration ajoutée,
    // le mainteneur doit (1) bumper ce compte (2) incrémenter `N` du même pas,
    // de sorte que `total - N` — la frontière — reste **constant**.
    //
    // Frontière actuelle : **34**. Le test applique donc les 34 premières
    // migrations (jusqu'à `20260613000001_vat_rates_crud` incluse), seede des
    // données, puis joue les 90 restantes comme « fenêtre d’upgrade ».
    //
    // ⚠️ `N` DOIT être incrémenté en même temps que `total`. Le laisser à 89
    // avec `total = 124` porterait la frontière à 35 : le test continuerait de
    // passer en testant une fenêtre plus étroite d'une migration.
    // Story 16-1a : 21 → 22, frontière inchangée (56 - 22 = 55 - 21 = 34).
    // Story 16-1a-bis : 22 → 23, frontière inchangée (57 - 23 = 34).
    // Story 16-2a : 23 → 24, frontière inchangée (58 - 24 = 34).
    // Story 16-3a : 24 → 25, frontière inchangée (59 - 25 = 34).
    // Story 16-3b : 25 → 26, frontière inchangée (60 - 26 = 34).
    // Story 22-1  : 26 → 27, frontière inchangée (61 - 27 = 34).
    // Story 24-2  : 27 → 28, frontière inchangée (62 - 28 = 34).
    // Story 24-3  : 28 → 29, frontière inchangée (63 - 29 = 34).
    // Story 24-4a : 29 → 30, frontière inchangée (64 - 30 = 34).
    // Story 24-4c : 30 → 31, frontière inchangée (65 - 31 = 34).
    // Story 24-5  : 31 → 32, frontière inchangée (66 - 32 = 34).
    // Story 25-1a : 32 → 33, frontière inchangée (67 - 33 = 34).
    // Story 25-1c-zero : 33 → 34, frontière inchangée (68 - 34 = 34).
    //
    // ⚠️ DÉRIVE DOCUMENTAIRE CONSTATÉE (revue de code 16-1a). Ce commentaire
    // affirmait simuler « l'état pré-Story-10-2 » et parlait d'une « frontière
    // de 23 migrations historiques », avec une assertion citée à `total == 39`.
    // Ces trois nombres sont faux et le sont
    // depuis plusieurs Epics : la migration de la Story 10-2
    // (`20260522000001_kesh_version`) est la **27ᵉ**, or la frontière est à 34
    // — la fenêtre d'upgrade ne couvre donc PAS la Story 10-2, elle démarre à
    // `20260614000001_vat_accounts_config` (Story 18-1a). Le test reste valide
    // (il exerce bien un upgrade sur 23 migrations avec préservation des
    // données), mais il n'exerce pas la fenêtre que son commentaire décrivait.
    // Restaurer l'intention d'origine supposerait de ramener la frontière à 26
    // — décision de périmètre, hors revue de la 16-1a.
    //
    // Chronologie des correctifs, parce que la dérive a survécu à ses propres
    // corrections : passe 2 rend CE commentaire factuel ; passe 5 corrige le
    // doc-comment de la fonction, resté 47 lignes plus haut à « 23 appliquées /
    // 5 dernières » ; passe 6 corrige le message d'assertion de
    // `apply_migrations_up_to`, resté à `total - 8` / `total == 39`. Trois sites
    // du même symptôme dans le même fichier, découverts un par passe. Ce qui
    // reste ouvert n'est plus documentaire, c'est la décision de périmètre
    // ci-dessus.
    // ⚠️ `- 34` et non `- 33` depuis la Story 25-1c-zero (même geste qu'en 24-2,
    // 24-3, 24-4a, 24-4c, 24-5 et 25-1a) : c'est la FRONTIÈRE (34) qui
    // est l'invariant voulu, pas la taille de la fenêtre. Garder `- 33` aurait
    // déplacé le point de départ à la 35ᵉ migration et changé le chemin
    // d'upgrade réellement testé — sans que rien ne le signale. La fenêtre
    // s'élargit donc d'un cran à chaque migration ajoutée, ce qui est le sens
    // voulu : « depuis un socle figé, jusqu'à la dernière du dépôt ».
    // Story 25-2-c : 34 → 35, frontière inchangée (69 - 35 = 34).
    // Story 25-4-c3-a1 : 35 → 36, frontière inchangée (70 - 36 = 34).
    // Story 25-4-c4-a : 36 → 37, frontière inchangée (71 - 37 = 34).
    // Story 25-4-e : 37 → 38, frontière inchangée (72 - 38 = 34).
    // Story 25-4-d1 : 38 → 39, frontière inchangée (73 - 39 = 34).
    // Story 25-4-d2a : 39 → 40, frontière inchangée (74 - 40 = 34).
    // Story 25-6-b (fusion avec la chaîne 25-4) : → 41, frontière inchangée (75 - 41 = 34).
    // Story 15-1a-i : 41 → 42, frontière inchangée (76 - 42 = 34).
    // Story 15-1a2-ii : 42 → 44, frontière inchangée (78 - 44 = 34).
    // Story 26-1 : 44 → 45, frontière inchangée (79 - 45 = 34).
    // Story 26-2a : 45 → 46, frontière inchangée (80 - 46 = 34).
    // Story 28-4a : 46 → 47, frontière inchangée (81 - 47 = 34).
    // Story 30-2a : 47 → 48, frontière inchangée (82 - 48 = 34).
    // Story 31-1c : 48 → 49, frontière inchangée (83 - 49 = 34).
    // Story 32-5 : 49 → 50, frontière inchangée (84 - 50 = 34).
    // Story 32-8a : 50 → 51, frontière inchangée (85 - 51 = 34).
    // Story 32-10a-i : 51 → 52, frontière inchangée (86 - 52 = 34).
    // Story v016-2a : 52 → 53, frontière inchangée (87 - 53 = 34).
    // Story v017-4a : 53 → 54, frontière inchangée (88 - 54 = 34).
    // Story v0172-session : 54 → 55, frontière inchangée (89 - 55 = 34).
    // Story 33-1a : 55 → 56, frontière inchangée (90 - 56 = 34).
    // Story 34-11a1 : 56 → 57, frontière inchangée (91 - 57 = 34).
    // Story 37-1 : 57 → 58, frontière inchangée (92 - 58 = 34).
    // Story 37-2 : 58 → 59, frontière inchangée (93 - 59 = 34).
    // Story 37-3a : 59 → 60, frontière inchangée (94 - 60 = 34).
    // Story 43-1a : 60 → 61, frontière inchangée (95 - 61 = 34) — reprise de
    // `main` après l'Epic 37 (sur sa branche, la 43-1a avait posé 57 → 58).
    // Story 49-1a : 61 → 62, frontière inchangée (96 - 62 = 34).
    // Story 38-11b : 62 → 63, frontière inchangée (97 - 63 = 34).
    // Story 40-7b : 63 → 64, frontière inchangée (98 - 64 = 34).
    // Story 47-1 : 64 → 65, frontière inchangée (99 - 65 = 34).
    // Story 67-1a : 65 → 66, frontière inchangée (100 - 66 = 34).
    // Story 81-1a : 66 → 67, frontière inchangée (101 - 67 = 34).
    // Story 81-3 : 67 → 68, frontière inchangée (102 - 68 = 34).
    // Story 81-4a : 68 → 69, frontière inchangée (103 - 69 = 34).
    // Story 88-1a, fusion de l'Epic 88 : 69 → 70, frontière inchangée (104 - 70 = 34).
    // Story 81-1c (sur la branche de l'Epic 81) : 69 → 70, frontière inchangée (104 - 70 = 34).
    // Fusion de la 81-1c dans epic/82-saisie-recodage, deux migrations ajoutées des deux
    // côtés : 70 → 71, frontière inchangée (105 - 71 = 34).
    // Story 89-1 (sur `main`) : 66 → 67, frontière inchangée (101 - 67 = 34).
    // Fusion de `main` (v0.25.0) dans epic/82-saisie-recodage : 71 → 72, frontière
    // inchangée (106 - 72 = 34).
    // Story 2067a (sur `main`) : 67 → 68, frontière inchangée (102 - 68 = 34).
    // Fusion de la PR #1997 dans release/2026-12-18 : 72 → 73, frontière inchangée
    // (107 - 73 = 34).
    // Story 84-1 (sur la branche de l'Epic 84) : 72 → 73, frontière inchangée (107 - 73 = 34).
    // Fusion de la PR #2157 dans release/2026-12-18 : 73 → 74, frontière inchangée
    // (108 - 74 = 34).
    // Story tva4b-1 (sur la branche de l'Epic 104) : 73 → 74, frontière inchangée (108 - 74 = 34).
    // Fusion de la PR #2158 dans release/2026-12-18 : 74 → 75, frontière inchangée
    // (109 - 75 = 34).
    // Story 101-9a (sur la branche de l'Epic 101) : 68 → 69, frontière inchangée (103 - 69 = 34).
    // Fusion de l'Epic 101 dans release/2026-12-18 : 75 → 76, frontière inchangée
    // (110 - 76 = 34).
    // Story 85-2 (sur la branche de l'Epic 85) : 73 → 74, frontière inchangée (108 - 74 = 34).
    // Story 85-6b1 (sur la branche de l'Epic 85) : 74 → 75, frontière inchangée (109 - 75 = 34).
    // Reprise de l'Epic 85 dans epic/tva-7-recu (après l'Epic 104), les trois
    // migrations gardées : 75 → 76, frontière inchangée (110 - 76 = 34).
    // (Deux lignes rétablies par la Story 87-6b, effacées par la reprise de l'Epic 85 finale.)
    // Reprise de main (v0.27.0) dans epic/tva-5-documents : 76 → 78, frontière inchangée
    // (112 - 78 = 34).
    // Story 87-5a (sur la branche de l'Epic 87, après une première reprise de
    // l'Epic 85) : 76 → 77, frontière inchangée (111 - 77 = 34).
    // Reprise de l'Epic 85 finale (32c3fe515) dans epic/tva-7-recu : 78 → 79,
    // frontière inchangée (113 - 79 = 34).
    // Story 86-1a (sur la branche de l'Epic 86) : 75 → 76, frontière inchangée (110 - 76 = 34).
    // Reprise de l'Epic 85 repris (v0.27.0) dans epic/tva-6-tdfn : 78 → 79, frontière
    // inchangée (113 - 79 = 34).
    // Story 86-3b (sur la branche de l'Epic 86) : 79 → 80, frontière inchangée (114 - 80 = 34).
    // Jonction des Epics 86 et 87 : 81, frontière inchangée (115 - 81 = 34).
    // Story 41-3 (sur la branche de l'Epic 41) : 78 → 79, frontière inchangée (113 - 79 = 34).
    // Base commune des Epics 86, 87 et 41 : 82, frontière inchangée (116 - 82 = 34).
    // Story 115-1 : 82 → 83, frontière inchangée (117 - 83 = 34).
    // Story 115-3b : 83 → 84, frontière inchangée (118 - 84 = 34).
    // Loyers (80-1a, 80-5a, 80-6 et 116-3 : quatre migrations) réunis à la v0.32.0 :
    // 84 → 88, frontière inchangée (122 - 88 = 34).
    // Story 116-1 : 88 → 89, frontière inchangée (123 - 89 = 34).
    // Prix datés (70-1a) réunis aux loyers : 89 → 90, frontière inchangée (124 - 90 = 34).
    //
    // ⚠️ J'ai d'abord porté `total` à 69 SANS toucher à ce soustracteur : le socle
    // est alors passé de 34 à 35 migrations, la fenêtre a glissé d'un cran, et le
    // test a rougi non plus sur son compteur mais sur `COUNT(accounts) : expected
    // 4, got 2` — un échec qui ne ressemble en rien à sa cause. *Les deux nombres
    // se bougent du même pas, et le commentaire ci-dessus le disait.*
    let n_before_upgrade_window = total - 90;
    apply_migrations_up_to(&pool, n_before_upgrade_window)
        .await
        .expect("apply_migrations_up_to(total - 90) failed");

    // Étape 2 : seed 1 company + 1 user + 2 accounts + 1 invoice + 1 contact.
    let company_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) VALUES (?, ?, ?, ?, ?) RETURNING id",
    )
    .bind("Upgrade Path SA")
    .bind("Rue de l'Upgrade 1, 1000 Lausanne")
    .bind("Pme")
    .bind("FR")
    .bind("FR")
    .fetch_one(&pool)
    .await
    .expect("INSERT company failed");

    let user_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (username, password_hash, role, company_id) VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind("upgrade_admin")
    .bind("$argon2id$v=19$m=19456,t=2,p=1$mock_salt$mock_hash_for_schema_test_only")
    .bind("Admin")
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .expect("INSERT user failed");

    let account_caisse_id: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind("1000")
    .bind("Caisse")
    .bind("Asset")
    .fetch_one(&pool)
    .await
    .expect("INSERT account 1000 failed");

    let account_ventes_id: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind("3000")
    .bind("Ventes")
    .bind("Revenue")
    .fetch_one(&pool)
    .await
    .expect("INSERT account 3000 failed");

    let contact_id: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client) VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind("Personne")
    .bind("Client Upgrade")
    .bind(true)
    .fetch_one(&pool)
    .await
    .expect("INSERT contact failed");

    let invoice_id: i64 = sqlx::query_scalar(
        "INSERT INTO invoices (company_id, contact_id, date) VALUES (?, ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(contact_id)
    .bind(chrono::NaiveDate::from_ymd_opt(2026, 5, 22).unwrap())
    .fetch_one(&pool)
    .await
    .expect("INSERT invoice failed");

    // Story 70-1a (AC-3) — deux articles d'avant l'historique des prix, à
    // `created_at` EXPLICITE et ancien : l'un près de minuit (#669), l'autre
    // modifié (version 2). Avec un `created_at` par défaut, une reprise datée de
    // `CURDATE()` (mutation M6) rendrait le même jour et ne rougirait pas.
    let product_minuit: i64 = sqlx::query_scalar(
        "INSERT INTO products (company_id, name, unit_price, vat_rate, version, created_at) \
         VALUES (?, 'Loyer reprise', 1200.0000, 0.00, 1, '2026-03-15 23:59:30') RETURNING id",
    )
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .expect("INSERT product (minuit) failed");
    let product_modifie: i64 = sqlx::query_scalar(
        "INSERT INTO products (company_id, name, unit_price, vat_rate, version, created_at) \
         VALUES (?, 'Service reprise', 90.5000, 8.10, 2, '2026-05-02 10:00:00') RETURNING id",
    )
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .expect("INSERT product (modifié) failed");

    // Étape 3 : appliquer les migrations restantes via MIGRATOR.run().
    kesh_db::MIGRATOR
        .run(&pool)
        .await
        .expect("MIGRATOR.run() final failed — upgrade path broken");

    // Étape 4 : assertions COUNT(*) sur les 5 tables seedées inchangé.
    let counts: Vec<(String, i64)> = vec![
        (
            "companies".into(),
            sqlx::query_scalar("SELECT COUNT(*) FROM companies")
                .fetch_one(&pool)
                .await
                .expect("SELECT COUNT(*) FROM companies failed"),
        ),
        (
            "users".into(),
            sqlx::query_scalar("SELECT COUNT(*) FROM users")
                .fetch_one(&pool)
                .await
                .expect("SELECT COUNT(*) FROM users failed"),
        ),
        (
            "accounts".into(),
            sqlx::query_scalar("SELECT COUNT(*) FROM accounts")
                .fetch_one(&pool)
                .await
                .expect("SELECT COUNT(*) FROM accounts failed"),
        ),
        (
            "contacts".into(),
            sqlx::query_scalar("SELECT COUNT(*) FROM contacts")
                .fetch_one(&pool)
                .await
                .expect("SELECT COUNT(*) FROM contacts failed"),
        ),
        (
            "invoices".into(),
            sqlx::query_scalar("SELECT COUNT(*) FROM invoices")
                .fetch_one(&pool)
                .await
                .expect("SELECT COUNT(*) FROM invoices failed"),
        ),
    ];
    let expected = [
        ("companies", 1),
        ("users", 1),
        // Story 18-1a : la migration vat_accounts_config ajoute 2 comptes TVA
        // (1171 Impôt préalable + 2206 Décompte TVA) par company existante.
        // Le seed de 2 comptes (1000 Caisse + 3000 Ventes) reste préservé → 2 + 2 = 4.
        // (parent 10/20 absent de ce fixture minimal → comptes créés orphelins, toléré.)
        ("accounts", 4),
        ("contacts", 1),
        ("invoices", 1),
    ];
    for ((table, actual), (_, exp)) in counts.iter().zip(expected.iter()) {
        assert_eq!(
            *actual, *exp,
            "COUNT({}) après upgrade : expected {}, got {}",
            table, exp, actual
        );
    }

    // Étape 5 : assertion seed rows préservées (colonnes scalaires).
    let c_name: String = sqlx::query_scalar("SELECT name FROM companies WHERE id = ?")
        .bind(company_id)
        .fetch_one(&pool)
        .await
        .expect("SELECT name FROM companies failed");
    assert_eq!(c_name, "Upgrade Path SA");

    let u_username: String = sqlx::query_scalar("SELECT username FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .expect("SELECT username FROM users failed");
    assert_eq!(u_username, "upgrade_admin");

    let a_caisse_number: String = sqlx::query_scalar("SELECT number FROM accounts WHERE id = ?")
        .bind(account_caisse_id)
        .fetch_one(&pool)
        .await
        .expect("SELECT number FROM accounts (caisse) failed");
    assert_eq!(a_caisse_number, "1000");

    let a_ventes_number: String = sqlx::query_scalar("SELECT number FROM accounts WHERE id = ?")
        .bind(account_ventes_id)
        .fetch_one(&pool)
        .await
        .expect("SELECT number FROM accounts (ventes) failed");
    assert_eq!(a_ventes_number, "3000");

    let i_status: String = sqlx::query_scalar("SELECT status FROM invoices WHERE id = ?")
        .bind(invoice_id)
        .fetch_one(&pool)
        .await
        .expect("SELECT status FROM invoices failed");
    assert_eq!(i_status, "draft");

    // Story 70-1a (AC-3, F3, F7) — chaque article repris prend le type `other`
    // et reçoit UNE entrée d'historique, à son prix courant, datée de
    // `DATE(created_at)` (mutation M6 : `CURDATE()`).
    for (product_id, prix, jour) in [
        (product_minuit, "1200.0000", "2026-03-15"),
        (product_modifie, "90.5000", "2026-05-02"),
    ] {
        let product_type: String =
            sqlx::query_scalar("SELECT product_type FROM products WHERE id = ?")
                .bind(product_id)
                .fetch_one(&pool)
                .await
                .expect("SELECT product_type failed");
        assert_eq!(product_type, "other", "article {product_id} : type repris");
        let entrees: Vec<(String, String)> = sqlx::query_as(
            "SELECT DATE_FORMAT(valid_from, '%Y-%m-%d'), CAST(unit_price AS CHAR) \
             FROM product_prices WHERE product_id = ? ORDER BY valid_from",
        )
        .bind(product_id)
        .fetch_all(&pool)
        .await
        .expect("SELECT product_prices failed");
        assert_eq!(
            entrees,
            vec![(jour.to_string(), prix.to_string())],
            "article {product_id} : une entrée, au prix courant, datée de DATE(created_at)"
        );
    }

    // Étape 5-bis (AC-G Story 14-3a) : le backfill de rôle a tourné sur les
    // comptes INSÉRÉS par une migration antérieure (1171 Impôt préalable et 2206
    // Décompte TVA, posés par 20260614000001_vat_accounts_config), pas seulement
    // sur ceux du seed manuel du fixture. C'est le seul cas que le test dédié
    // `accounts_role_backfill.rs` (montage sur charts JSON) ne couvre pas.
    let role_1171: Option<String> =
        sqlx::query_scalar("SELECT role FROM accounts WHERE company_id = ? AND number = '1171'")
            .bind(company_id)
            .fetch_one(&pool)
            .await
            .expect("compte 1171 introuvable après upgrade");
    assert_eq!(
        role_1171.as_deref(),
        Some("VatRecoverable"),
        "le backfill 14-3a doit taguer 1171 (inséré par vat_accounts_config)"
    );
    let role_2206: Option<String> =
        sqlx::query_scalar("SELECT role FROM accounts WHERE company_id = ? AND number = '2206'")
            .bind(company_id)
            .fetch_one(&pool)
            .await
            .expect("compte 2206 introuvable après upgrade");
    assert_eq!(
        role_2206.as_deref(),
        Some("VatSettlement"),
        "le backfill 14-3a doit taguer 2206 (inséré par vat_accounts_config)"
    );

    // Étape 6 : assertion `_kesh_version` créée + row initiale, last_boot_at NULL.
    let (last_applied, last_boot_at): (String, Option<chrono::NaiveDateTime>) = sqlx::query_as(
        "SELECT kesh_version_last_applied, last_boot_at FROM _kesh_version WHERE id = 1",
    )
    .fetch_one(&pool)
    .await
    .expect("SELECT _kesh_version failed après upgrade");
    assert_eq!(last_applied, "0.1.0");
    assert!(
        last_boot_at.is_none(),
        "last_boot_at NULL avant record_boot_version() — le test n'invoque pas la boot integration"
    );
}

/// Couvre explicitement le bras `FreshInstall` de `check_downgrade_protection`
/// — ER_NO_SUCH_TABLE 1146 → `Ok(FreshInstall)`. Sans ce test, le pattern
/// `try_downcast_ref::<MySqlDatabaseError>().is_some_and(|e| e.number() == 1146)`
/// n'est exercé runtime par aucun autre test (tous les autres utilisent
/// `#[sqlx::test(migrator = ...)]` qui crée la table avant le corps du test).
/// Un futur bump sqlx qui modifierait le downcast passerait silencieusement
/// jusqu'à un premier déploiement sur DB vierge.
#[sqlx::test(migrations = false)]
async fn check_downgrade_protection_fresh_install_on_empty_db(pool: MySqlPool) {
    // DB éphémère sans aucune migration appliquée → table `_kesh_version` absente.
    let result = check_downgrade_protection(&pool, "0.1.0").await;
    assert_eq!(
        result.expect("check_downgrade_protection on empty DB should succeed"),
        DowngradeCheckOutcome::FreshInstall,
        "DB vierge sans _kesh_version → FreshInstall via ER_NO_SUCH_TABLE 1146"
    );
}

/// Couvre explicitement le bras `VersionError::RowMissing` de
/// `check_downgrade_protection` — table `_kesh_version` présente mais
/// row id=1 absente (TRUNCATE accidentel ou restore partiel). Ce variant
/// existe comme défense contre une corruption silencieuse, sans test
/// runtime il serait dead code (un bump sqlx 0.9+ modifiant le mapping
/// de `fetch_one` sur empty result casserait la branche silencieusement).
#[sqlx::test(migrator = "kesh_db::MIGRATOR")]
async fn check_downgrade_protection_row_missing_after_truncate(pool: MySqlPool) {
    // Pre-state : MIGRATOR appliqué → _kesh_version existe + row id=1 présente.
    // On simule un TRUNCATE / DELETE manuel qui vide la table sans la dropper.
    sqlx::query("DELETE FROM _kesh_version WHERE id = 1")
        .execute(&pool)
        .await
        .expect("DELETE _kesh_version row failed");

    let result = check_downgrade_protection(&pool, "0.1.0").await;
    match result {
        Err(VersionError::RowMissing) => {
            // OK — la table existe (pas FreshInstall) mais la row est
            // absente → diagnostic explicite pour l'opérateur.
        }
        other => panic!(
            "Expected Err(RowMissing) après DELETE row id=1, got {:?}",
            other
        ),
    }
}

/// Couvre le bras `VersionError::InvalidSemver { origin: "base de données", .. }`
/// — la colonne `kesh_version_min_required` contient une string non-SemVer
/// (corruption manuelle, downgrade depuis un binaire qui aurait écrit
/// n'importe quoi). Ce variant inclut la valeur fautive (tronquée 64
/// chars) pour aider l'opérateur à diagnostiquer.
#[sqlx::test(migrator = "kesh_db::MIGRATOR")]
async fn check_downgrade_protection_invalid_db_semver(pool: MySqlPool) {
    // Injecte une string non-SemVer dans la colonne.
    sqlx::query("UPDATE _kesh_version SET kesh_version_min_required = 'not-a-semver' WHERE id = 1")
        .execute(&pool)
        .await
        .expect("UPDATE _kesh_version with invalid semver failed");

    let result = check_downgrade_protection(&pool, "0.1.0").await;
    match result {
        Err(VersionError::InvalidSemver {
            origin,
            value,
            error: _,
        }) => {
            assert_eq!(origin, "base de données");
            assert_eq!(value, "not-a-semver");
        }
        other => panic!(
            "Expected Err(InvalidSemver {{ origin: \"base de données\", value: \"not-a-semver\", .. }}), got {:?}",
            other
        ),
    }
}

/// AC #15b — cas downgrade détecté : DB migrée full, on simule un futur
/// binaire qui aurait bumped `kesh_version_min_required` à `0.99.0`, puis
/// on appelle `check_downgrade_protection` avec un binaire `0.1.0` →
/// assertion `Err(VersionError::DowngradeRefused)`.
///
/// Utilise `#[sqlx::test(migrator = "kesh_db::MIGRATOR")]` (full migrator
/// avant le test — comportement souhaité ici contrairement à AC #15a) :
/// la table `_kesh_version` doit exister pour l'UPDATE.
#[sqlx::test(migrator = "kesh_db::MIGRATOR")]
async fn downgrade_protection_rejects_old_binary(pool: MySqlPool) {
    // Simule un binaire futur qui aurait bumped min_required.
    sqlx::query("UPDATE _kesh_version SET kesh_version_min_required = '0.99.0' WHERE id = 1")
        .execute(&pool)
        .await
        .expect("UPDATE _kesh_version failed");

    // Tente le boot avec binaire 0.1.0 (plus ancien que 0.99.0) → refus.
    let result = check_downgrade_protection(&pool, "0.1.0").await;

    match result {
        Err(VersionError::DowngradeRefused { db_min, binary }) => {
            assert_eq!(db_min.to_string(), "0.99.0");
            assert_eq!(binary.to_string(), "0.1.0");
        }
        other => panic!(
            "Expected Err(DowngradeRefused {{ db_min: 0.99.0, binary: 0.1.0 }}), got {:?}",
            other
        ),
    }
}

/// Test additionnel : `check_downgrade_protection` retourne `Aligned`
/// quand binary == db_min (cas nominal upgrade-then-boot).
#[sqlx::test(migrator = "kesh_db::MIGRATOR")]
async fn downgrade_protection_aligned_when_binary_equals_min(pool: MySqlPool) {
    // min_required = '0.17.0' depuis le bump breaking de la Story v016-2a
    // (bank_imports_manual_source.sql — 6e bump du repo, après '0.7.0' en
    // 21-3, '0.10.0' en 22-1, '0.13.0' en 15-1a-i, '0.13.1' en 26-1 et
    // '0.14.0' en 30-2a). Binary == db_min → Aligned.
    // Story 34-11a1 (#972) : 7e bump, '0.17.6' (compte sans IBAN).
    let result = check_downgrade_protection(&pool, "0.17.6").await;
    assert_eq!(
        result.unwrap(),
        DowngradeCheckOutcome::Aligned,
        "binary 0.17.6 == db_min 0.17.6 → Aligned"
    );
}

/// Story 34-11a1 (#972, AC-12) : un binaire 0.17.5 est **refusé** — il lit
/// `bank_accounts.iban` en `String`, et un seul compte sans IBAN ferait échouer
/// toute liste de comptes ; il ignorerait `account_kind` à l'import.
#[sqlx::test(migrator = "kesh_db::MIGRATOR")]
async fn downgrade_protection_refuses_0_17_5(pool: MySqlPool) {
    match check_downgrade_protection(&pool, "0.17.5").await {
        Err(VersionError::DowngradeRefused { db_min, binary }) => {
            assert_eq!(db_min.to_string(), "0.17.6");
            assert_eq!(binary.to_string(), "0.17.5");
        }
        other => panic!("Expected DowngradeRefused for 0.17.5, got {other:?}"),
    }
}

/// Story v016-2a (#816, AC-2) : un binaire 0.16.1 — la candidate
/// `v0.16.1-rc1` en porte la version Cargo, et c'est la dernière version
/// antérieure — est **refusé** : il ne décode pas `source_format = 'MANUAL'`
/// d'un relevé saisi à la main (`BankImportSourceFormat::from_str`).
#[sqlx::test(migrator = "kesh_db::MIGRATOR")]
async fn downgrade_protection_refuses_0_16_1(pool: MySqlPool) {
    match check_downgrade_protection(&pool, "0.16.1").await {
        Err(VersionError::DowngradeRefused { db_min, binary }) => {
            // Story 34-11a1 : le seuil est passé à 0.17.6 ; 0.16.1 reste refusé.
            assert_eq!(db_min.to_string(), "0.17.6");
            assert_eq!(binary.to_string(), "0.16.1");
        }
        other => panic!("Expected DowngradeRefused for 0.16.1, got {other:?}"),
    }
}

/// Story 30-2a (#685) : un binaire 0.13.4 est désormais **refusé** — il lit
/// les sept colonnes QR de `imported_supplier_invoices` dans des types non
/// optionnels, et une seule ligne sans QR ferait échouer la liste « à
/// compléter » et l'export CSV.
#[sqlx::test(migrator = "kesh_db::MIGRATOR")]
async fn downgrade_protection_refuses_0_13_4(pool: MySqlPool) {
    match check_downgrade_protection(&pool, "0.13.4").await {
        Err(VersionError::DowngradeRefused { db_min, binary }) => {
            // Story v016-2a : le seuil est passé à 0.17.0 ; 0.13.4 reste refusé.
            // Story 34-11a1 : puis à 0.17.6.
            assert_eq!(db_min.to_string(), "0.17.6");
            assert_eq!(binary.to_string(), "0.13.4");
        }
        other => panic!("Expected DowngradeRefused for 0.13.4, got {other:?}"),
    }
}

/// Test additionnel : `check_downgrade_protection` retourne `BinaryAhead`
/// quand binary > db_min (upgrade legitime).
#[sqlx::test(migrator = "kesh_db::MIGRATOR")]
async fn downgrade_protection_binary_ahead_when_binary_greater(pool: MySqlPool) {
    // min_required = '0.17.0' depuis le bump breaking de la Story v016-2a,
    // binary 0.18.0 > 0.17.0 → BinaryAhead (upgrade légitime). *(Le binaire
    // était 0.15.0 jusqu'à la v016-2a : sous le seuil 0.17.0, il serait
    // devenu un refus — le binaire passe au-delà du seuil, la sémantique du
    // test reste « binaire en avance ».)*
    let result = check_downgrade_protection(&pool, "0.18.0").await;
    match result.unwrap() {
        DowngradeCheckOutcome::BinaryAhead { db_min, binary } => {
            // Story 34-11a1 : seuil 0.17.6, 0.18.0 reste en avance.
            assert_eq!(db_min.to_string(), "0.17.6");
            assert_eq!(binary.to_string(), "0.18.0");
        }
        other => panic!("Expected BinaryAhead, got {:?}", other),
    }
}

/// Story 26-1, AC9 — **le profil d'avant reste ce qu'il était**. Un profil
/// en mode débit/crédit séparés inséré AVANT la migration
/// `20261011000001_bank_profiles_debit_sign` prend `debit_sign = 'positive'`
/// (son comportement d'avant : débits sans signe, inversés par Kesh) et garde
/// son `header_row_count` et son `column_mapping`.
///
/// Index résolu **par version** (`common::migrations_before`, P6) ;
/// assertion de montage : la colonne n'existe pas avant (sans elle, le test
/// passerait à vide — précédent 16-1a).
#[sqlx::test(migrations = false)]
async fn bank_profiles_debit_sign_defaults_existing_profiles(pool: MySqlPool) {
    apply_migrations_up_to(
        &pool,
        common::migrations_before(20261011000001, "bank_profiles_debit_sign"),
    )
    .await
    .expect("apply_migrations_up_to(avant bank_profiles_debit_sign) failed");

    let before: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'bank_profiles' \
         AND COLUMN_NAME = 'debit_sign'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        before, 0,
        "montage : debit_sign ne doit pas exister avant la migration"
    );

    let company_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Société AC9', 'Rue 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .expect("INSERT company failed");
    let mapping = r#"{"date":0,"debit_credit_split":[1,2],"reference":3}"#;
    sqlx::query(
        "INSERT INTO bank_profiles (company_id, bank_name, column_mapping, date_format, \
         decimal_separator, field_separator, header_row_count) \
         VALUES (?, 'Banque AC9', ?, '%d.%m.%Y', '.', ';', 5)",
    )
    .bind(company_id)
    .bind(mapping)
    .execute(&pool)
    .await
    .expect("INSERT bank_profile failed");

    kesh_db::MIGRATOR
        .run(&pool)
        .await
        .expect("MIGRATOR.run() final failed");

    let (debit_sign, header_rows, column_mapping): (String, u8, String) = sqlx::query_as(
        "SELECT debit_sign, header_row_count, CAST(column_mapping AS CHAR) FROM bank_profiles \
         WHERE company_id = ?",
    )
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(debit_sign, "positive");
    assert_eq!(header_rows, 5);
    let got: serde_json::Value = serde_json::from_str(&column_mapping).unwrap();
    let want: serde_json::Value = serde_json::from_str(mapping).unwrap();
    assert_eq!(got, want, "column_mapping intact");

    let min_required: String =
        sqlx::query_scalar("SELECT kesh_version_min_required FROM _kesh_version WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    // Toutes les migrations ont tourné : la valeur est celle du DERNIER bump
    // (Story v016-2a), non plus celui de cette migration-ci (0.13.1) — puis
    // celui de la Story 34-11a1 (0.17.6).
    assert_eq!(min_required, "0.17.6");
}

/// Story 30-2a (#685, AC4) — la migration `imported_documents_without_qr`
/// passe sur une base **peuplée** : une ligne `completed` liée à sa facture, une
/// `to_complete` et une `discarded` sont conservées telles quelles, le lien est
/// intact, et l'index de la clé étrangère est remplacé par l'unicité sans
/// erreur 1553 (le squash de test ne voit pas ce défaut, d'où ce test sur le
/// vrai `MIGRATOR`).
///
/// Index résolu **par version** (P6) ; assertion de montage : `creditor_iban`
/// est `NOT NULL` avant la migration (sans elle, le test passerait à vide).
#[sqlx::test(migrations = false)]
async fn imported_documents_without_qr_preserves_existing_rows(pool: MySqlPool) {
    apply_migrations_up_to(
        &pool,
        common::migrations_before(20261015000001, "imported_documents_without_qr"),
    )
    .await
    .expect("apply_migrations_up_to(avant imported_documents_without_qr) failed");

    let nullable_before: String = sqlx::query_scalar(
        "SELECT IS_NULLABLE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() \
         AND TABLE_NAME = 'imported_supplier_invoices' AND COLUMN_NAME = 'creditor_iban'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        nullable_before, "NO",
        "montage : creditor_iban doit être NOT NULL avant la migration"
    );

    let company_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Société 30-2a', 'Rue 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .expect("INSERT company failed");
    // Connexion dédiée : la facture 4242 n'existe pas, la clé étrangère est
    // levée le temps des INSERT — c'est la conservation du lien qui est sous test.
    let mut conn = pool.acquire().await.unwrap();
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .unwrap();
    for (status, link, hash) in [
        ("completed", Some(4242_i64), "h-completed"),
        ("to_complete", None, "h-to-complete"),
        ("discarded", None, "h-discarded"),
    ] {
        sqlx::query(
            "INSERT INTO imported_supplier_invoices (company_id, status, supplier_invoice_id, \
             file_hash, storage_path, original_filename, mime_type, byte_size, creditor_iban, \
             is_qr_iban, creditor_address_type, creditor_name, creditor_country, reference_type, \
             amount, currency) VALUES (?, ?, ?, ?, 'x.png', 'x.png', 'image/png', 10, \
             'CH9300762011623852957', 0, 'K', 'Fournisseur SA', 'CH', 'NON', 12.5, 'CHF')",
        )
        .bind(company_id)
        .bind(status)
        .bind(link)
        .bind(hash)
        .execute(&mut *conn)
        .await
        .expect("INSERT staging failed");
    }
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .unwrap();
    drop(conn);

    kesh_db::MIGRATOR
        .run(&pool)
        .await
        .expect("MIGRATOR.run() final failed — la migration doit passer sur une base peuplée");

    let rows: Vec<(String, Option<i64>, Option<String>)> = sqlx::query_as(
        "SELECT status, supplier_invoice_id, creditor_iban FROM imported_supplier_invoices \
         WHERE company_id = ? ORDER BY id",
    )
    .bind(company_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        rows,
        vec![
            (
                "completed".to_string(),
                Some(4242),
                Some("CH9300762011623852957".to_string())
            ),
            (
                "to_complete".to_string(),
                None,
                Some("CH9300762011623852957".to_string())
            ),
            (
                "discarded".to_string(),
                None,
                Some("CH9300762011623852957".to_string())
            ),
        ]
    );
    let indexes: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT INDEX_NAME FROM information_schema.STATISTICS \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'imported_supplier_invoices' \
         AND COLUMN_NAME = 'supplier_invoice_id'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(indexes, vec!["uq_imported_supplier_invoice".to_string()]);
}

/// Test additionnel : `record_boot_version` met à jour `last_boot_at` à
/// non-NULL et `kesh_version_last_applied` à la version passée.
///
/// AC #17 autorise explicitement une assertion `IS NOT NULL` plutôt qu'une
/// fenêtre temporelle. On préfère cette forme : la comparaison
/// `chrono::Utc::now().naive_utc()` (côté Rust UTC) vs `NOW()` (côté
/// MariaDB, dépend de `time_zone`) introduit une flakiness sur les
/// installations locales où MariaDB n'est pas configuré en UTC (typique
/// NAS Synology Europe/Zurich). L'objectif du test est de prouver que
/// l'UPDATE met bien le champ à une valeur — l'exactitude horloge relève
/// d'un test d'horloge, pas d'un test de migration.
#[sqlx::test(migrator = "kesh_db::MIGRATOR")]
async fn record_boot_version_updates_row(pool: MySqlPool) {
    // Pre-state : last_boot_at NULL (set par la migration).
    let pre_last_boot: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT last_boot_at FROM _kesh_version WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("SELECT last_boot_at pre-record failed");
    assert!(pre_last_boot.is_none());

    // Utilise une valeur DIFFÉRENTE du pré-state ('0.1.0' figé par la migration
    // initiale) pour prouver que l'UPDATE écrit bien kesh_version_last_applied
    // — sinon assertion `'0.1.0' == '0.1.0'` serait toujours vraie et ne
    // détecterait pas une régression où la fonction oublierait d'écrire la
    // colonne (Pass 3 BH3-2 catch).
    record_boot_version(&pool, "9.9.9")
        .await
        .expect("record_boot_version failed");

    let (last_applied, last_boot_at): (String, Option<chrono::NaiveDateTime>) = sqlx::query_as(
        "SELECT kesh_version_last_applied, last_boot_at FROM _kesh_version WHERE id = 1",
    )
    .fetch_one(&pool)
    .await
    .expect("SELECT _kesh_version post-record failed");

    assert_eq!(
        last_applied, "9.9.9",
        "record_boot_version doit écrire kesh_version_last_applied (pré-state '0.1.0' devait être remplacé par '9.9.9')"
    );
    assert!(
        last_boot_at.is_some(),
        "last_boot_at devrait être non-NULL après record_boot_version()"
    );
}

// ---------------------------------------------------------------------------
// Story v016-2a (#816) — la montée depuis une base 0.16.x peuplée (AC-2-bis),
// l'inventaire des instructions de la migration (AC-2-bis) et celui des
// tables (AC-3-bis). Contrainte du Project Lead du 2026-10-30 (C-v016-2-16) :
// les données de l'installation `v0.16.1-rc1` se gardent.
// ---------------------------------------------------------------------------

const MANUAL_SOURCE_VERSION: i64 = 20261030000001;
const MANUAL_SOURCE_LABEL: &str = "bank_imports_manual_source";

async fn application_tables(pool: &MySqlPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT TABLE_NAME FROM information_schema.TABLES \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_TYPE = 'BASE TABLE' \
           AND TABLE_NAME <> '_sqlx_migrations' ORDER BY TABLE_NAME",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// AC-2-bis — une base à l'état 0.16.x, **peuplée** d'un import CAMT à soldes
/// et à `statement_id`, d'un import CSV sans solde, et de leurs transactions
/// (une `pending`, une `reconciled` liée à une écriture, une rejetée), monte en
/// 0.17.0 sans qu'aucune ligne ne change, et se relit par le code applicatif.
///
/// Index résolu **par version** (`common::migrations_before`, P6) ; assertion
/// de montage : `min_required` vaut `0.14.0` avant la migration et la base
/// porte bien les lignes semées (sans elles, le test passerait à vide).
#[sqlx::test(migrations = false)]
async fn bank_imports_manual_source_preserves_existing_rows(pool: MySqlPool) {
    apply_migrations_up_to(
        &pool,
        common::migrations_before(MANUAL_SOURCE_VERSION, MANUAL_SOURCE_LABEL),
    )
    .await
    .expect("apply_migrations_up_to(avant bank_imports_manual_source) failed");

    let (min_before, last_applied_before): (String, String) = sqlx::query_as(
        "SELECT kesh_version_min_required, kesh_version_last_applied FROM _kesh_version WHERE id = 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(min_before, "0.14.0", "montage : état 0.16.x");

    // --- Semis, en SQL brut (le schéma de la 0.16.x) ---
    let company_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Société v016-2a', 'Rue 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let user_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (username, password_hash, role, company_id) \
         VALUES ('v0162a', ?, 'Comptable', ?) RETURNING id",
    )
    .bind("$argon2id$v=19$m=19456,t=2,p=1$dGVzdHNhbHQ$dGVzdGhhc2h0ZXN0aGFzaHRlc3RoYXNo")
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let bank_id: i64 = sqlx::query_scalar(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary) \
         VALUES (?, 'Banque Exemple', 'CH9300762011623852957', TRUE) RETURNING id",
    )
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let fy_id: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date) \
         VALUES (?, 'Exercice 2026', '2026-01-01', '2026-12-31') RETURNING id",
    )
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut account_ids = Vec::new();
    for (number, name, kind) in [("1020", "Banque", "Asset"), ("3200", "Ventes", "Revenue")] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO accounts (company_id, number, name, account_type) \
             VALUES (?, ?, ?, ?) RETURNING id",
        )
        .bind(company_id)
        .bind(number)
        .bind(name)
        .bind(kind)
        .fetch_one(&pool)
        .await
        .unwrap();
        account_ids.push(id);
    }
    let entry_id: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 1, '2026-09-15', 'Banque', 'Encaissement') \
         RETURNING id",
    )
    .bind(company_id)
    .bind(fy_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    for (order, account, debit, credit) in [
        (1, account_ids[0], "50.00", "0"),
        (2, account_ids[1], "0", "50.00"),
    ] {
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(entry_id)
        .bind(account)
        .bind(order)
        .bind(debit)
        .bind(credit)
        .execute(&pool)
        .await
        .unwrap();
    }
    let camt_id: i64 = sqlx::query_scalar(
        "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, \
         source_format, statement_id, period_from, period_to, opening_balance, closing_balance, \
         transaction_count, imported_by_user_id) VALUES (?, ?, 'releve-09.xml', ?, \
         'CAMT053_V04', 'STMT-2026-09', '2026-09-01', '2026-09-30', 1000.00, 729.75, 3, ?) \
         RETURNING id",
    )
    .bind(company_id)
    .bind(bank_id)
    .bind("a".repeat(64))
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let csv_id: i64 = sqlx::query_scalar(
        "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, \
         source_format, period_from, period_to, transaction_count, imported_by_user_id) \
         VALUES (?, ?, 'releve-10.csv', ?, 'CSV', '2026-10-01', '2026-10-31', 1, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(bank_id)
    .bind("b".repeat(64))
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    // CAMT : une pending (avec date de valeur, référence, contrepartie), une
    // reconciled liée à l'écriture, une rejetée ; CSV : une pending.
    sqlx::query(
        "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, booking_date, \
         value_date, amount, currency, reference, details, end_to_end_id, transaction_id, \
         counterparty_iban, counterparty_name, status, matched_entry_id, auto_match_rejected_at) \
         VALUES \
         (?, ?, ?, '2026-09-03', '2026-09-04', -320.25, 'CHF', 'RF18539007547034', \
          'Prélèvement assurance', 'E2E-1', 'TX-1', 'CH9300762011623852957', 'Assurance Exemple SA', \
          'pending', NULL, NULL), \
         (?, ?, ?, '2026-09-15', NULL, 50.00, 'CHF', 'F-2026-0042', 'Virement reçu', NULL, NULL, \
          NULL, NULL, 'reconciled', ?, NULL), \
         (?, ?, ?, '2026-09-20', NULL, -4.80, 'CHF', NULL, 'Frais', NULL, NULL, NULL, NULL, \
          'pending', NULL, '2026-10-01 08:00:00'), \
         (?, ?, ?, '2026-10-05', NULL, 12.50, 'CHF', NULL, 'Intérêts', NULL, NULL, NULL, NULL, \
          'pending', NULL, NULL)",
    )
    .bind(company_id)
    .bind(camt_id)
    .bind(bank_id)
    .bind(company_id)
    .bind(camt_id)
    .bind(bank_id)
    .bind(entry_id)
    .bind(company_id)
    .bind(camt_id)
    .bind(bank_id)
    .bind(company_id)
    .bind(csv_id)
    .bind(bank_id)
    .execute(&pool)
    .await
    .expect("INSERT bank_transactions failed");

    let watched = [
        "bank_imports",
        "bank_transactions",
        "journal_entries",
        "journal_entry_lines",
    ];
    // Story 37-3a : les colonnes se fixent AVANT la montée — une migration
    // postérieure qui ajoute des colonnes (`journal_entry_lines.amount_currency`…,
    // `20261114000003`) n'entre pas dans la comparaison.
    let mut before = Vec::new();
    for t in watched {
        let cols = columns_of(&pool, t).await;
        let snap = table_snapshot_on(&pool, t, &cols).await;
        before.push((cols, snap));
    }
    assert_eq!(before[0].1.len(), 2, "montage : deux imports semés");
    assert_eq!(before[1].1.len(), 4, "montage : quatre transactions semées");

    // --- La montée ---
    kesh_db::MIGRATOR
        .run(&pool)
        .await
        .expect("MIGRATOR.run() final failed — la montée doit passer sur une base peuplée");

    // 1. et 3. — chaque ligne se relit colonne par colonne à l'identique,
    // écriture liée et ses lignes comprises.
    for (t, (cols, b)) in watched.iter().zip(&before) {
        assert_eq!(
            &table_snapshot_on(&pool, t, cols).await,
            b,
            "table {t} modifiée"
        );
    }

    // 2. — relecture par le code applicatif (décodage `from_str` compris).
    use kesh_db::entities::BankImportSourceFormat;
    use kesh_db::repositories::{bank_imports, bank_transactions};
    let camt = bank_imports::find_by_id_for_company(&pool, company_id, camt_id)
        .await
        .expect("relecture CAMT")
        .expect("import CAMT présent");
    assert_eq!(camt.source_format, BankImportSourceFormat::Camt053V04);
    assert_eq!(camt.statement_id.as_deref(), Some("STMT-2026-09"));
    assert_eq!(
        camt.closing_balance.map(|d| d.to_string()),
        Some("729.75".into())
    );
    let csv = bank_imports::find_by_id_for_company(&pool, company_id, csv_id)
        .await
        .expect("relecture CSV")
        .expect("import CSV présent");
    assert_eq!(csv.source_format, BankImportSourceFormat::Csv);
    assert_eq!(csv.closing_balance, None);
    let camt_txs = bank_transactions::list_by_import(&pool, company_id, camt_id)
        .await
        .expect("relecture des transactions CAMT");
    assert_eq!(camt_txs.len(), 3);
    assert_eq!(camt_txs[0].status.as_str(), "pending");
    assert_eq!(
        camt_txs[0].counterparty_name.as_deref(),
        Some("Assurance Exemple SA")
    );
    assert_eq!(camt_txs[1].status.as_str(), "reconciled");
    assert_eq!(camt_txs[1].matched_entry_id, Some(entry_id));
    assert!(camt_txs[2].auto_match_rejected_at.is_some());
    let csv_txs = bank_transactions::list_by_import(&pool, company_id, csv_id)
        .await
        .expect("relecture des transactions CSV");
    assert_eq!(csv_txs.len(), 1);

    // 4. — le seuil relevé, la version du dernier démarrage inchangée.
    let (min_after, last_applied_after): (String, String) = sqlx::query_as(
        "SELECT kesh_version_min_required, kesh_version_last_applied FROM _kesh_version WHERE id = 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    // Toutes les migrations ont tourné : le dernier bump (Story 34-11a1).
    assert_eq!(min_after, "0.17.6");
    assert_eq!(last_applied_after, last_applied_before);
}

/// AC-2-bis — inventaire décidable : la migration ne porte **qu'une**
/// instruction, le relèvement de `_kesh_version`. Le fichier est lu,
/// décommenté (`--` en fin de ligne et `/* … */`), découpé aux `;`.
#[test]
fn bank_imports_manual_source_only_raises_min_required() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("migrations/20261030000001_bank_imports_manual_source.sql");
    let raw = std::fs::read_to_string(&path).expect("migration lisible");
    let mut uncommented = String::new();
    let mut rest = raw.as_str();
    while let Some(i) = rest.find("/*") {
        uncommented.push_str(&rest[..i]);
        rest = rest[i..].split_once("*/").map(|(_, r)| r).unwrap_or("");
    }
    uncommented.push_str(rest);
    let code: String = uncommented
        .lines()
        .map(|l| l.split("--").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n");
    let statements: Vec<String> = code
        .split(';')
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|s| !s.is_empty())
        .collect();
    assert_eq!(
        statements,
        vec![
            "UPDATE _kesh_version SET kesh_version_min_required = '0.17.0' WHERE id = 1"
                .to_string()
        ],
        "la migration ne doit porter que le relèvement de _kesh_version"
    );
}

/// AC-3-bis — la 0.17.0 n'ajoute **aucune table** : l'inventaire des tables
/// après le `MIGRATOR` complet égale celui de l'état d'avant la migration.
/// Une sauvegarde `.keshbackup` de la 0.16.x a donc le même inventaire que
/// la 0.17.0 (condition de `parse_and_verify`).
#[sqlx::test(migrations = false)]
async fn bank_imports_manual_source_adds_no_table(pool: MySqlPool) {
    apply_migrations_up_to(
        &pool,
        common::migrations_before(MANUAL_SOURCE_VERSION, MANUAL_SOURCE_LABEL),
    )
    .await
    .unwrap();
    let before = application_tables(&pool).await;
    assert!(
        before.iter().any(|t| t == "bank_imports"),
        "montage : la base 0.16.x porte bank_imports"
    );
    // Story v0172-session : jusqu'à cette migration incluse, et non plus le
    // `MIGRATOR` complet — la 0.17.3 ajoute une table SYSTÈME
    // (`_kesh_installation_settings`), contrôlée par son propre test
    // (`installation_settings_adds_only_its_system_table`).
    apply_migrations_up_to(
        &pool,
        common::migrations_before(MANUAL_SOURCE_VERSION, MANUAL_SOURCE_LABEL) + 1,
    )
    .await
    .unwrap();
    assert_eq!(application_tables(&pool).await, before);
}

// ---------------------------------------------------------------------------
// Story v017-4a (#849, AC-2) — `20261031000001_supplier_invoices_draft` : la
// montée sans perte d'une base peuplée, depuis la 0.16.x et depuis la rc1.
// ---------------------------------------------------------------------------

const DRAFT_VERSION: i64 = 20261031000001;
const DRAFT_LABEL: &str = "supplier_invoices_draft";

/// Les colonnes d'une table, dans l'ordre du schéma.
async fn columns_of(pool: &MySqlPool, table: &str) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT COLUMN_NAME FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? ORDER BY ORDINAL_POSITION",
    )
    .bind(table)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Chaque ligne d'une table, colonne par colonne (`NULL` rendu `∅`), triée par
/// `id`, sur une liste de colonnes **fixée avant la montée** : une
/// colonne ajoutée par la migration (`link_origin`) n'entre pas dans la
/// comparaison, toutes les autres, si.
async fn table_snapshot_on(pool: &MySqlPool, table: &str, columns: &[String]) -> Vec<String> {
    let parts: Vec<String> = columns
        .iter()
        .map(|c| format!("'{c}=', IFNULL(CAST(`{c}` AS CHAR), '∅')"))
        .collect();
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT CONCAT_WS('|', {}) FROM `{table}` ORDER BY id",
        parts.join(", ")
    )))
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Le décor d'une base de la 0.16.x ou de la rc1, semé par le SQL et par les
/// fonctions du dépôt dont le chemin ne touche aucune colonne neuve (paiement,
/// annulation, lots) — comme les a écrits le binaire de ces versions.
struct DecorMontee {
    company_id: i64,
    user_id: i64,
    fy_id: i64,
    expense: i64,
    open_id: i64,
    open_vat_id: i64,
    paid_id: i64,
    cancelled_id: i64,
    paid_cancelled_id: i64,
    completed_id: i64,
    attached_id: i64,
    batch_id: i64,
    completed_doc: i64,
    attached_doc: i64,
}

/// Story 36-7a (#1125) — N, l'année du jour du test : la base peuplée en tire ses
/// années au lieu de figer 2026 (D1 de la fiche). Son exercice couvre N-1..N, ses
/// pièces se datent en N-1, et l'annulation du semis comme les gestes d'après la
/// montée, datés au jour (`aujourd_hui_test()`), y tombent.
fn annee_montee() -> i32 {
    use chrono::Datelike;
    crate::jour::aujourd_hui_test().year()
}

/// Une date de pièce de la base peuplée, en N-1.
fn piece_montee(m: u32, j: u32) -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(annee_montee() - 1, m, j).unwrap()
}

/// Une facture **ouverte** telle que la créait la rc1 : son écriture d'achat
/// (journal Achats), puis la ligne `open`, en une transaction.
#[allow(clippy::too_many_arguments)]
async fn facture_ouverte_rc1(
    pool: &MySqlPool,
    d: &DecorMontee,
    contact: i64,
    payable: i64,
    vat_account: i64,
    numero: &str,
    ht: rust_decimal::Decimal,
    taux: rust_decimal::Decimal,
) -> i64 {
    use kesh_db::entities::{Journal, NewJournalEntry, NewJournalEntryLine};
    use rust_decimal::Decimal;
    let tva = kesh_core::accounting::line_vat_amount(ht, taux);
    let ttc = ht + tva;
    let mut lines = vec![NewJournalEntryLine {
        account_id: d.expense,
        debit: ht,
        credit: Decimal::ZERO,
        project_id: None,
        foreign: None,
        vat: None,
    }];
    if tva > Decimal::ZERO {
        lines.push(NewJournalEntryLine {
            account_id: vat_account,
            debit: tva,
            credit: Decimal::ZERO,
            project_id: None,
            foreign: None,
            vat: None,
        });
    }
    lines.push(NewJournalEntryLine {
        account_id: payable,
        debit: Decimal::ZERO,
        credit: ttc,
        project_id: None,
        foreign: None,
        vat: None,
    });
    let mut tx = pool.begin().await.unwrap();
    let je = kesh_db::repositories::journal_entries::create_in_tx(
        &mut tx,
        d.fy_id,
        kesh_db::entities::Acteur::utilisateur(d.user_id),
        NewJournalEntry {
            company_id: d.company_id,
            entry_date: piece_montee(6, 15),
            journal: Journal::Achats,
            description: format!("Facture fournisseur {numero} - Fournisseur montée SA"),
            project_id: None,
            lines,
        },
        false,
    )
    .await
    .expect("écriture d'achat de la rc1");
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO supplier_invoices (company_id, contact_id, supplier_invoice_number, status, \
         invoice_date, due_date, total_amount, creditor_iban, purchase_journal_entry_id) \
         VALUES (?, ?, ?, 'open', ?, ?, ?, 'CH5604835012345678009', ?) \
         RETURNING id",
    )
    .bind(d.company_id)
    .bind(contact)
    .bind(numero)
    .bind(piece_montee(6, 15))
    .bind(piece_montee(7, 15))
    .bind(ttc)
    .bind(je.entry.id)
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO supplier_invoice_lines (supplier_invoice_id, position, description, \
         quantity, unit_price, vat_rate, line_total, expense_account_id) \
         VALUES (?, 0, 'Fourniture', 1, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(ht)
    .bind(taux)
    .bind(ht)
    .bind(d.expense)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    id
}

/// Monte le schéma jusqu'avant `frontiere`, sème le décor, applique le reste, et
/// vérifie les cinq points de l'AC-2.
async fn draft_migration_preserves_a_populated_base(pool: MySqlPool, frontiere: (i64, &str)) {
    use kesh_db::entities::{NewPaymentBatch, SettlementChoice};
    use kesh_db::repositories::{payment_batches, supplier_invoices};
    use rust_decimal_macros::dec;

    apply_migrations_up_to(&pool, common::migrations_before(frontiere.0, frontiere.1))
        .await
        .expect("montage du schéma d'avant");
    // Story 33-1a : le paiement, l'annulation et les lots du semis, passés par le dépôt
    // courant, lisent deux colonnes de la migration 33-1a. Elles sont posées le temps du
    // semis, et retirées avant la montée : `MIGRATOR.run()` les ajoute lui-même.
    sqlx::query("ALTER TABLE supplier_invoices ADD COLUMN internal_number VARCHAR(64) NULL")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "ALTER TABLE company_invoice_settings ADD COLUMN supplier_internal_number_format \
         VARCHAR(64) NOT NULL DEFAULT 'FF-{YEAR}-{SEQ:03}'",
    )
    .execute(&pool)
    .await
    .unwrap();
    // Story 37-1 : de même, les colonnes multi-devises que lit le dépôt courant.
    poser_colonnes_multi_devises(&pool).await;
    // Story 43-1a (#823) : de même, les trois colonnes de `20261118000001` que lit
    // le dépôt courant (facture fournisseur, règlement client, réglages).
    for sql in [
        "ALTER TABLE supplier_invoices ADD COLUMN settlement_journal_entry_line_id BIGINT NULL",
        "ALTER TABLE invoice_settlements ADD COLUMN journal_entry_line_id BIGINT NULL",
        "ALTER TABLE company_invoice_settings ADD COLUMN group_settlement_max_difference \
         DECIMAL(19,4) NOT NULL DEFAULT 5.0000",
        // Story 101-9a (#2050) : la colonne du seuil (`20261212000002`), que lisent
        // les réglages de facturation du dépôt courant ; retirée avant la montée.
        "ALTER TABLE company_invoice_settings ADD COLUMN difference_rounding_threshold \
         DECIMAL(19,4) NOT NULL DEFAULT 0.0500",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .execute(&pool)
            .await
            .unwrap();
    }
    let entry_nullable: String = sqlx::query_scalar(
        "SELECT IS_NULLABLE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() \
         AND TABLE_NAME = 'supplier_invoices' AND COLUMN_NAME = 'purchase_journal_entry_id'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        entry_nullable, "NO",
        "montage : schéma d'avant la migration"
    );

    // --- Semis (SQL, fixtures synthétiques) ---
    let company_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Société v017-4a', 'Rue 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let user_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (username, password_hash, role, company_id) \
         VALUES ('v0174a', ?, 'Comptable', ?) RETURNING id",
    )
    .bind("$argon2id$v=19$m=19456,t=2,p=1$dGVzdHNhbHQ$dGVzdGhhc2h0ZXN0aGFzaHRlc3RoYXNo")
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let fy_id: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date) \
         VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(format!(
        "Exercice {}-{}",
        annee_montee() - 1,
        annee_montee()
    ))
    .bind(piece_montee(1, 1))
    .bind(chrono::NaiveDate::from_ymd_opt(annee_montee(), 12, 31).unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut acc = std::collections::HashMap::new();
    for (number, name, kind) in [
        ("1020", "Banque", "Asset"),
        ("1170", "TVA récupérable", "Asset"),
        ("2000", "Créanciers", "Liability"),
        ("4000", "Achats", "Expense"),
    ] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO accounts (company_id, number, name, account_type) \
             VALUES (?, ?, ?, ?) RETURNING id",
        )
        .bind(company_id)
        .bind(number)
        .bind(name)
        .bind(kind)
        .fetch_one(&pool)
        .await
        .unwrap();
        acc.insert(number, id);
    }
    sqlx::query(
        "INSERT INTO company_invoice_settings (company_id, default_payable_account_id, \
         default_vat_recoverable_account_id) VALUES (?, ?, ?)",
    )
    .bind(company_id)
    .bind(acc["2000"])
    .bind(acc["1170"])
    .execute(&pool)
    .await
    .unwrap();
    let contact: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_supplier) \
         VALUES (?, 'Entreprise', 'Fournisseur montée SA', TRUE) RETURNING id",
    )
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let bank_id: i64 = sqlx::query_scalar(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
         VALUES (?, 'Banque Exemple', 'CH9300762011623852957', TRUE, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(acc["1020"])
    .fetch_one(&pool)
    .await
    .unwrap();

    let mut d = DecorMontee {
        company_id,
        user_id,
        fy_id,
        expense: acc["4000"],
        open_id: 0,
        open_vat_id: 0,
        paid_id: 0,
        cancelled_id: 0,
        paid_cancelled_id: 0,
        completed_id: 0,
        attached_id: 0,
        batch_id: 0,
        completed_doc: 0,
        attached_doc: 0,
    };
    let (p, v) = (acc["2000"], acc["1170"]);
    d.open_id = facture_ouverte_rc1(&pool, &d, contact, p, v, "FF-O", dec!(100), dec!(0)).await;
    d.open_vat_id =
        facture_ouverte_rc1(&pool, &d, contact, p, v, "FF-T", dec!(1000), dec!(8.1)).await;
    d.paid_id = facture_ouverte_rc1(&pool, &d, contact, p, v, "FF-P", dec!(200), dec!(0)).await;
    d.cancelled_id =
        facture_ouverte_rc1(&pool, &d, contact, p, v, "FF-A", dec!(300), dec!(0)).await;
    d.paid_cancelled_id =
        facture_ouverte_rc1(&pool, &d, contact, p, v, "FF-PA", dec!(400), dec!(0)).await;
    d.completed_id =
        facture_ouverte_rc1(&pool, &d, contact, p, v, "FF-C", dec!(150), dec!(0)).await;
    d.attached_id = facture_ouverte_rc1(&pool, &d, contact, p, v, "FF-J", dec!(250), dec!(0)).await;
    let batched = facture_ouverte_rc1(&pool, &d, contact, p, v, "FF-L", dec!(500), dec!(0)).await;
    let day = piece_montee(6, 20);
    let virement = SettlementChoice::BankTransfer {
        bank_account_id: bank_id,
    };
    // Story 34-8 (#938) : le semis passe par les formes `_in_tx`. Les enveloppes
    // `pay` et `cancel` lisent désormais la vue de la facture avant leur commit, dont
    // le `SELECT *` sur `imported_supplier_invoices` : préparé ici, sur le schéma
    // d'avant la montée, il resterait en cache sur la connexion du pool, sans les
    // colonnes que la montée ajoute (`link_origin`), et les gestes d'après la montée
    // rendraient `ColumnNotFound`. Les formes `_in_tx` écrivent ce qu'écrivaient
    // les enveloppes de la 0.16, sans rien lire de plus.
    // Story 38-11b — `pay_in_tx` lit `bank_accounts.provider` (refus d'un compte
    // PayPal), colonne d'une migration postérieure à ce socle : elle est PRÊTÉE au
    // semis, vide, puis retirée avant la montée, qui la pose pour de bon. Le
    // paiement écrit ce qu'écrivait la 0.16 ; seul le contrôle lit la colonne.
    sqlx::query("ALTER TABLE bank_accounts ADD COLUMN provider VARCHAR(16) NULL")
        .execute(&pool)
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    supplier_invoices::pay_in_tx(
        &mut tx,
        company_id,
        d.paid_id,
        virement,
        day,
        Acteur::utilisateur(user_id),
    )
    .await
    .expect("payée (lettrage de pièce)");
    supplier_invoices::cancel_in_tx(
        &mut tx,
        company_id,
        d.cancelled_id,
        Acteur::utilisateur(user_id),
    )
    .await
    .expect("annulée (contre-passation)");
    supplier_invoices::pay_in_tx(
        &mut tx,
        company_id,
        d.paid_cancelled_id,
        virement,
        day,
        Acteur::utilisateur(user_id),
    )
    .await
    .expect("payée");
    supplier_invoices::cancel_in_tx(
        &mut tx,
        company_id,
        d.paid_cancelled_id,
        Acteur::utilisateur(user_id),
    )
    .await
    .expect("payée puis annulée (règlement détaché)");
    tx.commit().await.unwrap();
    for (hash, invoice) in [("h-c", d.completed_id), ("h-j", d.attached_id)] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO imported_supplier_invoices (company_id, file_hash, storage_path, \
             original_filename, mime_type, byte_size, status, supplier_invoice_id) \
             VALUES (?, ?, ?, ?, 'application/pdf', 10, 'completed', ?) RETURNING id",
        )
        .bind(company_id)
        .bind(hash)
        .bind(format!("{hash}.pdf"))
        .bind(format!("{hash}.pdf"))
        .bind(invoice)
        .fetch_one(&pool)
        .await
        .unwrap();
        if hash == "h-c" {
            d.completed_doc = id;
        } else {
            d.attached_doc = id;
        }
    }
    let outcome = payment_batches::create_batch(
        &pool,
        NewPaymentBatch {
            company_id,
            bank_account_id: bank_id,
            requested_execution_date: day,
            supplier_invoice_ids: vec![batched],
        },
        Acteur::utilisateur(user_id),
    )
    .await
    .expect("lot");
    d.batch_id = outcome.batch.expect("lot créé").batch.id;
    payment_batches::confirm_batch(
        &pool,
        company_id,
        d.batch_id,
        day,
        Acteur::utilisateur(user_id),
    )
    .await
    .expect("lot confirmé");

    sqlx::query("ALTER TABLE supplier_invoices DROP COLUMN internal_number")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("ALTER TABLE company_invoice_settings DROP COLUMN supplier_internal_number_format")
        .execute(&pool)
        .await
        .unwrap();
    retirer_colonnes_multi_devises(&pool).await;
    for sql in [
        "ALTER TABLE supplier_invoices DROP COLUMN settlement_journal_entry_line_id",
        "ALTER TABLE invoice_settlements DROP COLUMN journal_entry_line_id",
        "ALTER TABLE company_invoice_settings DROP COLUMN group_settlement_max_difference",
        // Story 101-9a — la colonne du seuil, prêtée au semis.
        "ALTER TABLE company_invoice_settings DROP COLUMN difference_rounding_threshold",
        // Story 38-11b — la colonne prêtée au semis (paiements, lot confirmé).
        "ALTER TABLE bank_accounts DROP COLUMN provider",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .execute(&pool)
            .await
            .unwrap();
    }

    let watched = [
        "supplier_invoices",
        "supplier_invoice_lines",
        "imported_supplier_invoices",
        "payment_batches",
        "payment_batch_items",
        "journal_entries",
        "journal_entry_lines",
        "audit_log",
    ];
    let mut before = Vec::new();
    for t in watched {
        let cols = columns_of(&pool, t).await;
        before.push((t, cols.clone(), table_snapshot_on(&pool, t, &cols).await));
    }
    let statuses: Vec<String> =
        sqlx::query_scalar("SELECT status FROM supplier_invoices ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        statuses,
        [
            "open",
            "open",
            "paid",
            "cancelled",
            "cancelled",
            "open",
            "open",
            "paid"
        ],
        "montage : les quatre statuts semés"
    );

    // --- La montée ---
    kesh_db::MIGRATOR
        .run(&pool)
        .await
        .expect("la montée doit passer sur une base peuplée");

    // 1. — colonne par colonne, à l'identique (`version`, `updated_at` compris).
    for (t, cols, b) in &before {
        assert_eq!(
            &table_snapshot_on(&pool, t, cols).await,
            b,
            "table {t} modifiée par la montée"
        );
    }

    // 2. — relue par le code : get, list, vue de règlement.
    let (items, total) = supplier_invoices::list(&pool, company_id, &[], 50, 0)
        .await
        .expect("liste");
    assert_eq!(total, 8);
    assert_eq!(items.len(), 8);
    for (id, status) in [
        (d.open_id, "open"),
        (d.paid_id, "paid"),
        (d.cancelled_id, "cancelled"),
        (d.paid_cancelled_id, "cancelled"),
        (batched, "paid"),
    ] {
        let (inv, _) = supplier_invoices::get(&pool, company_id, id)
            .await
            .expect("relecture")
            .expect("présente");
        assert_eq!(inv.status, status);
        assert!(inv.purchase_journal_entry_id.is_some());
        let view = supplier_invoices::get_settlement_view(&pool, company_id, id)
            .await
            .expect("vue")
            .expect("présente");
        assert_eq!(view.invoice.status, status);
    }

    // 4. — le seuil et l'origine des liens.
    let min: String =
        sqlx::query_scalar("SELECT kesh_version_min_required FROM _kesh_version WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    // Toutes les migrations ont tourné : le dernier bump (Story 34-11a1).
    assert_eq!(min, "0.17.6");
    let origins: Vec<Option<String>> =
        sqlx::query_scalar("SELECT link_origin FROM imported_supplier_invoices ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        origins,
        vec![None, None],
        "lien antérieur à la 0.17.0 : nul"
    );

    // Story 85-7a (#396 a) : depuis la TVA-5.5, le taux d'une facture
    // fournisseur se contrôle à sa date, à l'enregistrement et à la validation —
    // la base montée n'en déclare aucun ; le taux 0 de la saisie l'est ici.
    kesh_db::test_fixtures::ensure_custom_vat_rate(&pool, company_id, dec!(0))
        .await
        .expect("taux 0");
    // 3. et 5. — le cas de Guy : la facture ouverte, puis celle à document joint,
    // se dévalident, se modifient, se revalident.
    for (id, numero) in [(d.open_id, "FF-O"), (d.attached_id, "FF-J")] {
        let (inv, _) = supplier_invoices::get(&pool, company_id, id)
            .await
            .unwrap()
            .unwrap();
        let u = supplier_invoices::unvalidate(
            &pool,
            company_id,
            id,
            inv.version,
            kesh_db::entities::Acteur::utilisateur(user_id),
        )
        .await
        .expect("dévalidée");
        assert_eq!(u.invoice.status, "draft");
        assert_eq!(u.invoice.purchase_journal_entry_id, None);
        let m = supplier_invoices::update_draft(
            &pool,
            company_id,
            id,
            u.invoice.version,
            kesh_db::entities::NewSupplierInvoice {
                prices_include_vat: false,
                company_id,
                contact_id: contact,
                supplier_invoice_number: Some(numero.into()),
                invoice_date: piece_montee(6, 15),
                due_date: None,
                creditor_iban: Some("CH9300762011623852957".into()),
                creditor_qr_iban: None,
                payment_reference: None,
                expected_payment_amount: None,
                project_id: None,
                lines: vec![kesh_db::entities::NewSupplierInvoiceLine {
                    vat_code_id: None,
                    vat_amount: None,
                    declared_base_amount: None,
                    description: "Total corrigé".into(),
                    quantity: dec!(1),
                    unit_price: dec!(99.95),
                    vat_rate: dec!(0),
                    expense_account_id: d.expense,
                }],
            },
            Acteur::utilisateur(user_id),
        )
        .await
        .expect("modifiée");
        assert_eq!(m.invoice.total_amount, dec!(99.95));
        let r = supplier_invoices::validate(
            &pool,
            company_id,
            id,
            m.invoice.version,
            Acteur::utilisateur(user_id),
        )
        .await
        .expect("revalidée");
        assert_eq!(r.invoice.status, "open");
        assert!(r.invoice.purchase_journal_entry_id.is_some());
    }
    let _ = (
        d.open_vat_id,
        d.completed_doc,
        d.attached_doc,
        d.completed_id,
    );
}

/// AC-2 (a) — depuis l'état 0.16.x (avant `20261030000001`).
#[sqlx::test(migrations = false)]
async fn draft_migration_preserves_a_populated_016_base(pool: MySqlPool) {
    draft_migration_preserves_a_populated_base(pool, (MANUAL_SOURCE_VERSION, MANUAL_SOURCE_LABEL))
        .await;
}

/// AC-2 (b) — depuis l'état de la rc1 (avant `20261031000001`).
#[sqlx::test(migrations = false)]
async fn draft_migration_preserves_a_populated_rc1_base(pool: MySqlPool) {
    draft_migration_preserves_a_populated_base(pool, (DRAFT_VERSION, DRAFT_LABEL)).await;
}

/// AC-3 (c) — la migration n'ajoute aucune table.
#[sqlx::test(migrations = false)]
async fn draft_migration_adds_no_table(pool: MySqlPool) {
    apply_migrations_up_to(&pool, common::migrations_before(DRAFT_VERSION, DRAFT_LABEL))
        .await
        .unwrap();
    let before = application_tables(&pool).await;
    // Story v0172-session : jusqu'à cette migration incluse (cf.
    // `bank_imports_manual_source_adds_no_table`).
    apply_migrations_up_to(
        &pool,
        common::migrations_before(DRAFT_VERSION, DRAFT_LABEL) + 1,
    )
    .await
    .unwrap();
    assert_eq!(application_tables(&pool).await, before);
}

// ---------------------------------------------------------------------------
// Story v0172-session (0.17.3, #876, CR #891) — `20261104000001_installation_settings`
// ---------------------------------------------------------------------------

const INSTALLATION_SETTINGS_VERSION: i64 = 20261104000001;
const INSTALLATION_SETTINGS_LABEL: &str = "installation_settings";

/// La migration de la 0.17.3 n'ajoute qu'une table **système**,
/// `_kesh_installation_settings`, vide (les défauts vivent dans le code), et
/// laisse intactes les lignes existantes — dont `refresh_tokens`, dont
/// l'échéance change de sens sans être réécrite. L'inventaire des tables
/// applicatives (celui d'une sauvegarde `.keshbackup`) ne change pas : une
/// sauvegarde 0.17.2 reste importable.
#[sqlx::test(migrations = false)]
async fn installation_settings_adds_only_its_system_table(pool: MySqlPool) {
    apply_migrations_up_to(
        &pool,
        common::migrations_before(INSTALLATION_SETTINGS_VERSION, INSTALLATION_SETTINGS_LABEL),
    )
    .await
    .unwrap();
    let company_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Session SA', 'Rue 1, 1000 Lausanne', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let user_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (username, password_hash, role, company_id) VALUES (?, ?, 'Admin', ?) \
         RETURNING id",
    )
    .bind("session_admin")
    .bind("$argon2id$v=19$m=19456,t=2,p=1$mock_salt$mock_hash_for_schema_test_only")
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO refresh_tokens (user_id, token, expires_at) \
         VALUES (?, '00000000-0000-4000-8000-000000000001', '2026-11-04 10:00:00.123')",
    )
    .bind(user_id)
    .execute(&pool)
    .await
    .unwrap();
    let before = application_tables(&pool).await;
    let row_before: (i64, String, chrono::NaiveDateTime) =
        sqlx::query_as("SELECT user_id, token, expires_at FROM refresh_tokens")
            .fetch_one(&pool)
            .await
            .unwrap();

    // Story 37-2 : la montée s'arrête à CETTE migration (`n + 1`) et non à la
    // dernière du dépôt — une migration postérieure qui crée ses propres
    // tables (`20261114000002_exchange_rates`) ferait sinon rougir
    // l'assertion « une seule table neuve » sans rapport avec ce qu'elle garde.
    apply_migrations_up_to(
        &pool,
        common::migrations_before(INSTALLATION_SETTINGS_VERSION, INSTALLATION_SETTINGS_LABEL) + 1,
    )
    .await
    .unwrap();

    let mut expected = before.clone();
    expected.push("_kesh_installation_settings".to_string());
    expected.sort();
    let mut after = application_tables(&pool).await;
    after.sort();
    assert_eq!(after, expected, "une seule table neuve, système");
    assert!(
        !kesh_db::backup::TABLES_TO_TRUNCATE.contains(&"_kesh_installation_settings"),
        "table système : hors de l'inventaire d'une sauvegarde"
    );
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _kesh_installation_settings")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        rows, 0,
        "aucune ligne posée : les défauts vivent dans le code"
    );
    let row_after: (i64, String, chrono::NaiveDateTime) =
        sqlx::query_as("SELECT user_id, token, expires_at FROM refresh_tokens")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(row_after, row_before, "ligne refresh_tokens intacte");
    // Pas de ligne : les défauts du code (`get` lirait les colonnes des migrations
    // suivantes, absentes de cette base montée à mi-chemin — story 2067a).
    let defauts = kesh_db::repositories::installation_settings::InstallationSettings::DEFAULTS;
    assert_eq!(defauts.session_idle_minutes, 60);
    assert_eq!(defauts.version, 0);
}

// ---------------------------------------------------------------------------
// Story 33-1a (#926) — `20261106000001_supplier_invoice_internal_number`
// ---------------------------------------------------------------------------

const NUMERO_INTERNE_VERSION: i64 = 20261106000001;
const NUMERO_INTERNE_LABEL: &str = "supplier_invoice_internal_number";
/// Date passée épinglée sur les `updated_at` du décor : sans elle, une migration
/// qui les toucherait survivrait à l'AC4 si elle tombait dans la même
/// milliseconde que l'insertion (`DATETIME(3)`).
const EPINGLE: &str = "2020-02-02 02:02:02.000";

/// Le décor d'une société à l'état 0.17.4, en SQL brut : le dépôt lit désormais
/// une colonne absente de la base partielle.
struct SocieteAvantNumero {
    company_id: i64,
    user_id: i64,
    expense: i64,
    payable: i64,
    bank: i64,
    fournisseur_a: i64,
    fournisseur_b: i64,
}

async fn societe_avant_numero(pool: &MySqlPool, nom: &str) -> SocieteAvantNumero {
    let company_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES (?, 'Rue 1, 1000 Lausanne', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .bind(nom)
    .fetch_one(pool)
    .await
    .unwrap();
    let user_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (username, password_hash, role, company_id) \
         VALUES (?, ?, 'Comptable', ?) RETURNING id",
    )
    .bind(format!("u_{company_id}"))
    .bind("$argon2id$v=19$m=19456,t=2,p=1$dGVzdHNhbHQ$dGVzdGhhc2h0ZXN0aGFzaHRlc3RoYXNo")
    .bind(company_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let mut comptes = Vec::new();
    for (numero, libelle, genre) in [
        ("4000", "Charges", "Expense"),
        ("2000", "Créanciers", "Liability"),
        ("1020", "Banque", "Asset"),
    ] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO accounts (company_id, number, name, account_type) \
             VALUES (?, ?, ?, ?) RETURNING id",
        )
        .bind(company_id)
        .bind(numero)
        .bind(libelle)
        .bind(genre)
        .fetch_one(pool)
        .await
        .unwrap();
        comptes.push(id);
    }
    let mut fournisseurs = Vec::new();
    for nom_f in ["Fournisseur A SA", "Fournisseur B SA"] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO contacts (company_id, contact_type, name, is_supplier) \
             VALUES (?, 'Entreprise', ?, TRUE) RETURNING id",
        )
        .bind(company_id)
        .bind(nom_f)
        .fetch_one(pool)
        .await
        .unwrap();
        fournisseurs.push(id);
    }
    SocieteAvantNumero {
        company_id,
        user_id,
        expense: comptes[0],
        payable: comptes[1],
        bank: comptes[2],
        fournisseur_a: fournisseurs[0],
        fournisseur_b: fournisseurs[1],
    }
}

async fn exercice_avant_numero(
    pool: &MySqlPool,
    s: &SocieteAvantNumero,
    nom: &str,
    debut: &str,
    fin: &str,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status, updated_at) \
         VALUES (?, ?, ?, ?, 'Open', ?) RETURNING id",
    )
    .bind(s.company_id)
    .bind(nom)
    .bind(debut)
    .bind(fin)
    .bind(EPINGLE)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une facture telle que l'écrivait la 0.17.4 : son écriture d'achat dans
/// l'exercice `fy` (sauf brouillon), puis la ligne, `updated_at` épinglé.
/// `date_ecriture` et `date_facture` peuvent différer : c'est l'écriture qui donne
/// l'exercice (C-e331-6).
#[allow(clippy::too_many_arguments)]
async fn facture_avant_numero(
    pool: &MySqlPool,
    s: &SocieteAvantNumero,
    fy: i64,
    contact: i64,
    statut: &str,
    date_facture: &str,
    date_ecriture: &str,
    numero: Option<&str>,
) -> i64 {
    use kesh_db::entities::{Journal, NewJournalEntry, NewJournalEntryLine};
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;
    let mut tx = pool.begin().await.unwrap();
    let achat = if statut == "draft" {
        None
    } else {
        let je = kesh_db::repositories::journal_entries::create_in_tx(
            &mut tx,
            fy,
            kesh_db::entities::Acteur::utilisateur(s.user_id),
            NewJournalEntry {
                company_id: s.company_id,
                entry_date: date_ecriture.parse().unwrap(),
                journal: Journal::Achats,
                description: format!(
                    "Facture fournisseur {} - libellé figé",
                    numero.unwrap_or("")
                ),
                project_id: None,
                lines: vec![
                    NewJournalEntryLine {
                        account_id: s.expense,
                        debit: dec!(100),
                        credit: Decimal::ZERO,
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                    NewJournalEntryLine {
                        account_id: s.payable,
                        debit: Decimal::ZERO,
                        credit: dec!(100),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                ],
            },
            false,
        )
        .await
        .expect("écriture d'achat de la 0.17.4");
        Some(je.entry.id)
    };
    let (reglement, payee_le) = if statut == "paid" {
        let je = kesh_db::repositories::journal_entries::create_in_tx(
            &mut tx,
            fy,
            kesh_db::entities::Acteur::utilisateur(s.user_id),
            NewJournalEntry {
                company_id: s.company_id,
                entry_date: date_ecriture.parse().unwrap(),
                journal: Journal::Banque,
                description: "Règlement fournisseur figé".into(),
                project_id: None,
                lines: vec![
                    NewJournalEntryLine {
                        account_id: s.payable,
                        debit: dec!(100),
                        credit: Decimal::ZERO,
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                    NewJournalEntryLine {
                        account_id: s.bank,
                        debit: Decimal::ZERO,
                        credit: dec!(100),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                ],
            },
            false,
        )
        .await
        .expect("écriture de règlement de la 0.17.4");
        (Some(je.entry.id), Some(format!("{date_ecriture} 00:00:00")))
    } else {
        (None, None)
    };
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO supplier_invoices (company_id, contact_id, supplier_invoice_number, status, \
         invoice_date, total_amount, purchase_journal_entry_id, settlement_type, \
         settlement_account_id, settlement_journal_entry_id, paid_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, 100, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(s.company_id)
    .bind(contact)
    .bind(numero)
    .bind(statut)
    .bind(date_facture)
    .bind(achat)
    .bind(reglement.map(|_| "internal_account"))
    .bind(reglement.map(|_| s.bank))
    .bind(reglement)
    .bind(payee_le)
    .bind(EPINGLE)
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    id
}

/// `(numéro interne, version, updated_at)` d'une facture ; `updated_at` en texte.
async fn etat_facture(pool: &MySqlPool, id: i64) -> (Option<String>, i32, String) {
    sqlx::query_as(
        "SELECT internal_number, version, DATE_FORMAT(updated_at, '%Y-%m-%d %H:%i:%s.%f') \
         FROM supplier_invoices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn compteur_exercice(pool: &MySqlPool, fy: i64) -> i64 {
    sqlx::query_scalar("SELECT supplier_invoice_next_number FROM fiscal_years WHERE id = ?")
        .bind(fy)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Empreinte de toutes les écritures : description et `updated_at`, à l'octet.
async fn empreinte_ecritures(pool: &MySqlPool) -> Vec<(i64, String, String)> {
    sqlx::query_as(
        "SELECT id, description, DATE_FORMAT(updated_at, '%Y-%m-%d %H:%i:%s.%f') \
         FROM journal_entries ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// AC2 à AC5 — une base 0.17.4 peuplée monte : chaque facture non brouillon reçoit
/// son numéro, par société et année de début d'exercice, dans l'ordre
/// `fy.start_date, invoice_date, id` ; les compteurs suivent ; rien d'autre ne bouge.
#[sqlx::test(migrations = false)]
async fn internal_number_migration_numbers_a_populated_base(pool: MySqlPool) {
    apply_migrations_up_to(
        &pool,
        common::migrations_before(NUMERO_INTERNE_VERSION, NUMERO_INTERNE_LABEL),
    )
    .await
    .expect("montage du schéma d'avant");
    let colonne: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() \
         AND TABLE_NAME = 'supplier_invoices' AND COLUMN_NAME = 'internal_number'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(colonne, 0, "montage : la base partielle n'a pas la colonne");
    // Story 37-1 : `journal_entries::create_in_tx` lit les colonnes multi-devises.
    poser_colonnes_multi_devises(&pool).await;

    let a = societe_avant_numero(&pool, "Société A").await;
    let b = societe_avant_numero(&pool, "Société B").await;
    // Deux exercices commençant en 2025 (dont un « 2025/2026 » commencé le 1.7),
    // un en 2026 commencé tard, un en 2027 sans facture.
    let fy_s1 = exercice_avant_numero(&pool, &a, "2025-S1", "2025-01-01", "2025-06-30").await;
    let fy_cheval = exercice_avant_numero(&pool, &a, "2025/2026", "2025-07-01", "2026-06-30").await;
    let fy_2026 = exercice_avant_numero(&pool, &a, "2026-S2", "2026-07-01", "2026-12-31").await;
    let fy_vide = exercice_avant_numero(&pool, &a, "2027", "2027-01-01", "2027-12-31").await;
    let fy_b = exercice_avant_numero(&pool, &b, "2026", "2026-01-01", "2026-12-31").await;

    let (fa, fb) = (a.fournisseur_a, a.fournisseur_b);
    // Trois factures à la même date : ordre par `id`.
    let s1 = facture_avant_numero(
        &pool,
        &a,
        fy_s1,
        fa,
        "open",
        "2025-03-01",
        "2025-03-01",
        Some("X-1"),
    )
    .await;
    let s2 = facture_avant_numero(
        &pool,
        &a,
        fy_s1,
        fa,
        "paid",
        "2025-03-01",
        "2025-03-01",
        None,
    )
    .await;
    // Même numéro du fournisseur chez un autre fournisseur.
    let s3 = facture_avant_numero(
        &pool,
        &a,
        fy_s1,
        fb,
        "cancelled",
        "2025-03-01",
        "2025-03-01",
        Some("X-1"),
    )
    .await;
    // Date antérieure, insérée après : ordre par date.
    let s4 = facture_avant_numero(
        &pool,
        &a,
        fy_s1,
        fa,
        "open",
        "2025-02-01",
        "2025-02-01",
        Some("X-4"),
    )
    .await;
    let s5 = facture_avant_numero(
        &pool,
        &a,
        fy_cheval,
        fa,
        "open",
        "2025-08-01",
        "2025-08-01",
        Some("X-5"),
    )
    .await;
    // Sa date tomberait dans l'exercice 2026 : l'exercice est celui de l'écriture.
    let s8 = facture_avant_numero(
        &pool,
        &a,
        fy_cheval,
        fa,
        "open",
        "2026-08-01",
        "2026-03-01",
        Some("X-8"),
    )
    .await;
    let s6 = facture_avant_numero(
        &pool,
        &a,
        fy_2026,
        fa,
        "open",
        "2026-09-01",
        "2026-09-01",
        None,
    )
    .await;
    let s7 = facture_avant_numero(
        &pool,
        &a,
        fy_2026,
        fb,
        "paid",
        "2026-09-02",
        "2026-09-02",
        Some("X-7"),
    )
    .await;
    let brouillon = facture_avant_numero(
        &pool,
        &a,
        fy_2026,
        fa,
        "draft",
        "2026-10-01",
        "2026-10-01",
        Some("X-9"),
    )
    .await;
    let sb = facture_avant_numero(
        &pool,
        &b,
        fy_b,
        b.fournisseur_a,
        "open",
        "2026-05-01",
        "2026-05-01",
        Some("X-1"),
    )
    .await;

    let ecritures_avant = empreinte_ecritures(&pool).await;
    assert_eq!(
        ecritures_avant.len(),
        11,
        "montage : neuf achats, deux règlements"
    );
    retirer_colonnes_multi_devises(&pool).await;

    kesh_db::MIGRATOR
        .run(&pool)
        .await
        .expect("la migration passe");

    for (id, attendu) in [
        (s4, "FF-2025-001"),
        (s1, "FF-2025-002"),
        (s2, "FF-2025-003"),
        (s3, "FF-2025-004"),
        (s5, "FF-2025-005"),
        (s8, "FF-2025-006"),
        (s6, "FF-2026-001"),
        (s7, "FF-2026-002"),
        (sb, "FF-2026-001"),
    ] {
        let (numero, version, maj) = etat_facture(&pool, id).await;
        assert_eq!(numero.as_deref(), Some(attendu), "facture {id}");
        assert_eq!(version, 1, "AC4 : version intacte, facture {id}");
        assert_eq!(
            maj,
            format!("{EPINGLE}000"),
            "AC4 : updated_at intact, facture {id}"
        );
    }
    let (numero, version, maj) = etat_facture(&pool, brouillon).await;
    assert_eq!(numero, None, "un brouillon n'a pas de numéro");
    assert_eq!((version, maj), (1, format!("{EPINGLE}000")));

    for (fy, attendu) in [
        (fy_s1, 5),
        (fy_cheval, 7),
        (fy_2026, 3),
        (fy_vide, 1),
        (fy_b, 2),
    ] {
        assert_eq!(
            compteur_exercice(&pool, fy).await,
            attendu,
            "compteur de l'exercice {fy}"
        );
        let maj: String = sqlx::query_scalar(
            "SELECT DATE_FORMAT(updated_at, '%Y-%m-%d %H:%i:%s.%f') FROM fiscal_years WHERE id = ?",
        )
        .bind(fy)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            maj,
            format!("{EPINGLE}000"),
            "AC4 : updated_at de l'exercice {fy}"
        );
    }

    assert_eq!(
        empreinte_ecritures(&pool).await,
        ecritures_avant,
        "AC4 : aucune écriture ne bouge"
    );
    let sans_numero: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM supplier_invoices WHERE status <> 'draft' AND internal_number IS NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(sans_numero, 0, "aucune facture non brouillon sans numéro");
    // Lu au schéma : le décor ne pose aucune ligne de réglages (revue P1, A-L6).
    let format: String = sqlx::query_scalar(
        "SELECT TRIM(BOTH '''' FROM COLUMN_DEFAULT) FROM information_schema.columns \
         WHERE table_schema = DATABASE() AND table_name = 'company_invoice_settings' \
         AND column_name = 'supplier_internal_number_format'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(format, "FF-{YEAR}-{SEQ:03}");
}

/// AC7 — la millième facture : `LPAD` seul tronquerait à `FF-2026-100` et l'`UNIQUE`
/// échouerait à la montée.
#[sqlx::test(migrations = false)]
async fn internal_number_migration_keeps_the_thousandth(pool: MySqlPool) {
    apply_migrations_up_to(
        &pool,
        common::migrations_before(NUMERO_INTERNE_VERSION, NUMERO_INTERNE_LABEL),
    )
    .await
    .unwrap();
    // Story 37-1 : `journal_entries::create_in_tx` lit les colonnes multi-devises.
    poser_colonnes_multi_devises(&pool).await;
    let s = societe_avant_numero(&pool, "Société mille").await;
    let fy = exercice_avant_numero(&pool, &s, "2026", "2026-01-01", "2026-12-31").await;
    // L'écriture d'achat peut être partagée : aucune unicité sur la colonne.
    let premiere = facture_avant_numero(
        &pool,
        &s,
        fy,
        s.fournisseur_a,
        "open",
        "2026-01-01",
        "2026-01-01",
        None,
    )
    .await;
    sqlx::query(
        "INSERT INTO supplier_invoices (company_id, contact_id, status, invoice_date, total_amount, \
         purchase_journal_entry_id) \
         SELECT company_id, contact_id, 'open', invoice_date, total_amount, purchase_journal_entry_id \
         FROM supplier_invoices, seq_1_to_1000 WHERE id = ?",
    )
    .bind(premiere)
    .execute(&pool)
    .await
    .unwrap();
    retirer_colonnes_multi_devises(&pool).await;

    kesh_db::MIGRATOR
        .run(&pool)
        .await
        .expect("la migration passe à 1 001 factures");

    let rangs: Vec<(String,)> = sqlx::query_as(
        "SELECT internal_number FROM supplier_invoices \
         WHERE internal_number IN ('FF-2026-999', 'FF-2026-1000', 'FF-2026-1001', 'FF-2026-100') \
         ORDER BY internal_number",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        rangs.into_iter().map(|r| r.0).collect::<Vec<_>>(),
        ["FF-2026-100", "FF-2026-1000", "FF-2026-1001", "FF-2026-999"]
    );
    assert_eq!(compteur_exercice(&pool, fy).await, 1002);
}

/// AC1 — la migration n'ajoute aucune table : `TABLES_TO_TRUNCATE` inchangé, donc
/// les sauvegardes 0.17.4 restent importables.
#[sqlx::test(migrations = false)]
async fn internal_number_migration_adds_no_table(pool: MySqlPool) {
    let n = common::migrations_before(NUMERO_INTERNE_VERSION, NUMERO_INTERNE_LABEL);
    apply_migrations_up_to(&pool, n).await.unwrap();
    let before = application_tables(&pool).await;
    apply_migrations_up_to(&pool, n + 1).await.unwrap();
    assert_eq!(application_tables(&pool).await, before);
}

// ===========================================================================
// Story 34-11a1 (#972, AC-1, AC-12) — `20261110000001_bank_accounts_without_iban`
// ===========================================================================

const SANS_IBAN_VERSION: i64 = 20261110000001;
const SANS_IBAN_LABEL: &str = "bank_accounts_without_iban";

/// Les colonnes de `bank_accounts` d'avant la migration, lues ligne à ligne
/// (horodatages compris) : l'« empreinte » que la montée ne doit pas toucher.
async fn bank_accounts_avant_colonnes(pool: &MySqlPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT CONCAT_WS('|', id, company_id, bank_name, iban, COALESCE(qr_iban, '∅'), \
         COALESCE(journal_account_id, '∅'), is_primary, version, archived, \
         COALESCE(description, '∅'), COALESCE(closed_on, '∅'), created_at, updated_at) \
         FROM bank_accounts ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// AC-1 — une base 0.17.5 **peuplée** monte sans écart : chaque compte garde
/// ses colonnes d'avant à l'identique, devient `bank` sans quatre chiffres, et
/// les contraintes neuves sont actives après la montée. Montage **résolu par
/// version** (P6), assertion de montage sur la colonne `account_kind` absente.
#[sqlx::test(migrations = false)]
async fn sans_iban_la_montee_garde_chaque_compte_bancaire(pool: MySqlPool) {
    use kesh_db::entities::address::StructuredAddress;
    use kesh_db::entities::{Language, NewCompany, OrgType};

    apply_migrations_up_to(
        &pool,
        common::migrations_before(SANS_IBAN_VERSION, SANS_IBAN_LABEL),
    )
    .await
    .expect("apply_migrations_up_to(avant bank_accounts_without_iban) failed");
    let colonne: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() \
         AND TABLE_NAME = 'bank_accounts' AND COLUMN_NAME = 'account_kind'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        colonne, 0,
        "assertion de montage : la migration n'a pas tourné"
    );
    // Story 37-1 : `companies::create` lit les colonnes multi-devises.
    poser_colonnes_multi_devises(&pool).await;

    let company_id = kesh_db::repositories::companies::create(
        &pool,
        NewCompany {
            name: "Montée SA".into(),
            first_name: None,
            last_name: None,
            address_structured: StructuredAddress {
                street: "Rue Test".into(),
                building: "1".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: OrgType::Pme,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap()
    .id;
    // Trois comptes de forme 0.17.5 : principal avec QR-IBAN, secondaire avec
    // description, clos et archivé.
    for (iban, qr, primaire, description, clos, archive) in [
        (
            "CH9300762011623852957",
            Some("CH4431999123000889012"),
            true,
            None,
            None,
            false,
        ),
        (
            "CH5604835012345678009",
            None,
            false,
            Some("Épargne"),
            None,
            false,
        ),
        (
            "CH3908704016075473007",
            None,
            false,
            None,
            Some("2026-01-31"),
            true,
        ),
    ] {
        sqlx::query(
            "INSERT INTO bank_accounts (company_id, bank_name, iban, qr_iban, is_primary, \
             description, closed_on, archived) VALUES (?, 'Banque', ?, ?, ?, ?, ?, ?)",
        )
        .bind(company_id)
        .bind(iban)
        .bind(qr)
        .bind(primaire)
        .bind(description)
        .bind(clos)
        .bind(archive)
        .execute(&pool)
        .await
        .unwrap();
    }
    let avant = bank_accounts_avant_colonnes(&pool).await;
    assert_eq!(avant.len(), 3, "assertion de montage : trois comptes");
    retirer_colonnes_multi_devises(&pool).await;

    kesh_db::MIGRATOR
        .run(&pool)
        .await
        .expect("MIGRATOR.run() final failed — la montée doit passer sur une base peuplée");

    assert_eq!(
        bank_accounts_avant_colonnes(&pool).await,
        avant,
        "les colonnes d'avant sont intactes, IBAN compris"
    );
    let neuves: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT account_kind, card_last4 FROM bank_accounts ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(neuves, vec![("bank".to_string(), None); 3]);
    // L'entité relit chaque compte (décodage de l'IBAN `Option`, du type).
    let lus = kesh_db::repositories::bank_accounts::list_by_company(
        &pool,
        company_id,
        kesh_db::repositories::bank_accounts::BankAccountListFilter {
            include_archived: true,
            include_closed: true,
        },
    )
    .await
    .unwrap();
    assert_eq!(lus.len(), 3);
    assert!(lus.iter().all(|a| a.iban.is_some()
        && a.account_kind == kesh_db::entities::BankAccountKind::Bank));
    // Les contraintes neuves sont actives : un compte bancaire sans IBAN est
    // refusé, une carte sans IBAN est admise.
    // Revue P1 (E7) : le refus nomme sa contrainte — ce test est le seul à tourner
    // sur la base MIGRÉE et non sur le squash.
    let refus = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban) VALUES (?, 'X', NULL)",
    )
    .bind(company_id)
    .execute(&pool)
    .await
    .expect_err("un compte bancaire sans IBAN doit être refusé");
    assert!(
        refus
            .to_string()
            .contains("chk_bank_accounts_bank_has_iban"),
        "refus attendu par chk_bank_accounts_bank_has_iban : {refus}"
    );
    // Le domaine du type est fermé à l'octet sur la base migrée aussi (E1) — par la
    // migration elle-même, non par le squash : ce test rougit si `BINARY` disparaît du
    // fichier de migration (revue P2, B2 ; mutation M14). Casse, espace, tabulation,
    // NUL et accent : tous égaux à `bank` sous `utf8mb4_unicode_ci`.
    for mauvais in ["BANK", "bank ", "bank\t", "bank\0", "bänk"] {
        let refus = sqlx::query(
            "INSERT INTO bank_accounts (company_id, bank_name, account_kind, iban) \
             VALUES (?, 'X', ?, 'CH5604835012345678009')",
        )
        .bind(company_id)
        .bind(mauvais)
        .execute(&pool)
        .await
        .expect_err("type hors domaine refusé");
        assert!(
            refus.to_string().contains("chk_bank_accounts_account_kind"),
            "{mauvais:?} : refus attendu par chk_bank_accounts_account_kind : {refus}"
        );
    }
    // Les quatre chiffres non ASCII sont refusés sur la base migrée aussi (B1, E1).
    for mauvais in ["１２３４", "١٢٣٤"] {
        let refus = sqlx::query(
            "INSERT INTO bank_accounts (company_id, bank_name, account_kind, iban, card_last4) \
             VALUES (?, 'Visa', 'credit_card', NULL, ?)",
        )
        .bind(company_id)
        .bind(mauvais)
        .execute(&pool)
        .await
        .expect_err("chiffres non ASCII refusés");
        assert!(
            refus.to_string().contains("chk_bank_accounts_card_last4"),
            "{mauvais:?} : refus attendu par chk_bank_accounts_card_last4 : {refus}"
        );
    }
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, account_kind, iban, card_last4) \
         VALUES (?, 'Visa', 'credit_card', NULL, '1234')",
    )
    .bind(company_id)
    .execute(&pool)
    .await
    .expect("une carte sans IBAN est admise après la montée");
    let min: String =
        sqlx::query_scalar("SELECT kesh_version_min_required FROM _kesh_version WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(min, "0.17.6");
}

/// AC-12 — la migration n'ajoute aucune table : l'inventaire des tables d'une
/// sauvegarde 0.17.5 reste celui de la 0.17.6, qui l'importe donc.
#[sqlx::test(migrations = false)]
async fn sans_iban_la_migration_n_ajoute_aucune_table(pool: MySqlPool) {
    let n = common::migrations_before(SANS_IBAN_VERSION, SANS_IBAN_LABEL);
    apply_migrations_up_to(&pool, n).await.unwrap();
    let before = application_tables(&pool).await;
    apply_migrations_up_to(&pool, n + 1).await.unwrap();
    assert_eq!(application_tables(&pool).await, before);
}

// ===========================================================================
// Story 37-1 (AC-1) — `20261114000001_multi_currency_settings`
// ===========================================================================

const MULTI_DEVISES_VERSION: i64 = 20261114000001;
const MULTI_DEVISES_LABEL: &str = "multi_currency_settings";

/// Story 37-1 — sur une base d'**avant** la migration 37-1, un semis qui passe
/// par le dépôt courant (`companies::create`, `journal_entries::create_in_tx`…)
/// lit les colonnes neuves : elles sont posées le temps du semis
/// (`common::colonnes_multi_devises`), puis retirées par
/// [`retirer_colonnes_multi_devises`] avant la montée — `MIGRATOR.run()` les
/// ajoute lui-même. Précédent : les colonnes de la 33-1a, posées et retirées
/// par `draft_migration_preserves_a_populated_base`.
async fn poser_colonnes_multi_devises(pool: &MySqlPool) {
    common::colonnes_multi_devises(pool, true).await;
}

/// Retire les colonnes posées par [`poser_colonnes_multi_devises`].
async fn retirer_colonnes_multi_devises(pool: &MySqlPool) {
    common::colonnes_multi_devises(pool, false).await;
}

/// AC-1 — une base 0.17.6 **peuplée** (société, comptes, exercices) monte
/// sans écart : société mono-devise sans comptes de différence, exercices
/// mono-devise aux genres `day`, comptes sans devise ni comptes propres ; les
/// colonnes d'avant restent intactes, `kesh_version_min_required` ne bouge
/// pas (migration non breaking). Montage **résolu par version** (P6), et
/// assertion de montage : la colonne `accounts.currency` est absente avant.
///
/// ⚠️ Les lignes se posent en SQL brut : les dépôts lisent désormais les
/// colonnes neuves, absentes de la base d'avant la migration.
#[sqlx::test(migrations = false)]
async fn multi_devises_la_montee_pose_les_defauts(pool: MySqlPool) {
    apply_migrations_up_to(
        &pool,
        common::migrations_before(MULTI_DEVISES_VERSION, MULTI_DEVISES_LABEL),
    )
    .await
    .expect("apply_migrations_up_to(avant multi_currency_settings) failed");
    let colonne: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() \
         AND TABLE_NAME = 'accounts' AND COLUMN_NAME = 'currency'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        colonne, 0,
        "assertion de montage : la migration n'a pas tourné"
    );

    let company_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Montée SA', 'Rue 1, 1000 Lausanne', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    for (numero, nom, genre) in [
        ("1000", "Caisse", "Asset"),
        ("3200", "Ventes", "Revenue"),
        ("6900", "Frais", "Expense"),
    ] {
        sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, ?, ?, ?)",
        )
        .bind(company_id)
        .bind(numero)
        .bind(nom)
        .bind(genre)
        .execute(&pool)
        .await
        .unwrap();
    }
    for (nom, debut, fin, statut) in [
        ("Exercice 2025", "2025-01-01", "2025-12-31", "Closed"),
        ("Exercice 2026", "2026-01-01", "2026-12-31", "Open"),
    ] {
        sqlx::query(
            "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(company_id)
        .bind(nom)
        .bind(debut)
        .bind(fin)
        .bind(statut)
        .execute(&pool)
        .await
        .unwrap();
    }
    let empreinte = |pool: MySqlPool| async move {
        let comptes: Vec<String> = sqlx::query_scalar(
            "SELECT CONCAT_WS('|', id, company_id, number, name, account_type, active, \
             COALESCE(role, '∅'), postable, version, created_at, updated_at) \
             FROM accounts ORDER BY id",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        let exercices: Vec<String> = sqlx::query_scalar(
            "SELECT CONCAT_WS('|', id, company_id, name, start_date, end_date, status, \
             created_at, updated_at) FROM fiscal_years ORDER BY id",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        let societe: Vec<String> = sqlx::query_scalar(
            "SELECT CONCAT_WS('|', id, name, address, org_type, version, created_at, updated_at) \
             FROM companies ORDER BY id",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        (comptes, exercices, societe)
    };
    let avant = empreinte(pool.clone()).await;
    assert_eq!(avant.0.len(), 3, "assertion de montage : trois comptes");
    assert_eq!(avant.1.len(), 2, "assertion de montage : deux exercices");

    kesh_db::MIGRATOR
        .run(&pool)
        .await
        .expect("MIGRATOR.run() final failed — la montée doit passer sur une base peuplée");

    assert_eq!(
        empreinte(pool.clone()).await,
        avant,
        "colonnes d'avant intactes"
    );
    let societe: (bool, Option<i64>, Option<i64>, Option<i64>) = sqlx::query_as(
        "SELECT multi_currency_enabled, fx_gain_account_id, fx_loss_account_id, \
         fx_transit_account_id FROM companies WHERE id = ?",
    )
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(societe, (false, None, None, None));
    let exercices: Vec<(bool, String, String)> = sqlx::query_as(
        "SELECT multi_currency, opening_rate_kind, closing_rate_kind FROM fiscal_years ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        exercices,
        vec![(false, "day".to_string(), "day".to_string()); 2]
    );
    let comptes: Vec<(Option<String>, Option<i64>, Option<i64>)> = sqlx::query_as(
        "SELECT currency, fx_gain_account_id, fx_loss_account_id \
         FROM accounts ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(comptes, vec![(None, None, None); 3]);
    // Les entités relisent la base migrée (listes de colonnes écrites à la main).
    let lus = kesh_db::repositories::fiscal_years::list_by_company(&pool, company_id)
        .await
        .unwrap();
    assert!(lus.iter().all(|fy| !fy.multi_currency));
    let min: String =
        sqlx::query_scalar("SELECT kesh_version_min_required FROM _kesh_version WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        min, "0.17.6",
        "migration non breaking : min_required inchangé"
    );
}

/// AC-1 — chaque contrainte neuve refuse **par son nom** : `usd` (collation
/// binaire : la casse compte), `CHF` (la devise principale s'écrit `NULL`),
/// une paire de comptes propres dépareillée, des comptes propres sur un compte
/// CHF. Les formes admises passent.
#[sqlx::test(migrations = "./test-schema")]
async fn multi_devises_le_schema_refuse_par_chaque_contrainte(pool: MySqlPool) {
    let company_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Contraintes SA', 'Rue 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let inserer = |numero: &'static str,
                   devise: Option<&'static str>,
                   gain: Option<i64>,
                   perte: Option<i64>| {
        let pool = pool.clone();
        async move {
            sqlx::query(
                "INSERT INTO accounts (company_id, number, name, account_type, currency, \
                 fx_gain_account_id, fx_loss_account_id) VALUES (?, ?, 'Compte', 'Asset', ?, ?, ?)",
            )
            .bind(company_id)
            .bind(numero)
            .bind(devise)
            .bind(gain)
            .bind(perte)
            .execute(&pool)
            .await
        }
    };
    for (numero, devise, gain, perte, contrainte) in [
        (
            "1001",
            Some("usd"),
            None,
            None,
            "chk_accounts_currency_format",
        ),
        (
            "1002",
            Some("US1"),
            None,
            None,
            "chk_accounts_currency_format",
        ),
        (
            "1003",
            Some("CHF"),
            None,
            None,
            "chk_accounts_currency_not_base",
        ),
        (
            "1004",
            Some("USD"),
            Some(1),
            None,
            "chk_accounts_fx_own_pair",
        ),
        (
            "1005",
            Some("USD"),
            None,
            Some(1),
            "chk_accounts_fx_own_pair",
        ),
        (
            "1006",
            None,
            Some(1),
            Some(2),
            "chk_accounts_fx_own_foreign",
        ),
    ] {
        let refus = inserer(numero, devise, gain, perte)
            .await
            .expect_err("forme refusée par le schéma");
        assert!(
            refus.to_string().contains(contrainte),
            "{numero} : refus attendu par {contrainte} : {refus}"
        );
    }
    inserer("1100", None, None, None).await.expect("compte CHF");
    inserer("1101", Some("USD"), None, None)
        .await
        .expect("compte USD par défaut");
    inserer("1102", Some("EUR"), Some(7), Some(7))
        .await
        .expect("comptes propres, le même compte admis pour les deux");
}

/// AC-1 — la migration n'ajoute aucune table : la fenêtre d'import ne bouge
/// pas, une sauvegarde 0.17.6 reste importable.
#[sqlx::test(migrations = false)]
async fn multi_devises_la_migration_n_ajoute_aucune_table(pool: MySqlPool) {
    let n = common::migrations_before(MULTI_DEVISES_VERSION, MULTI_DEVISES_LABEL);
    apply_migrations_up_to(&pool, n).await.unwrap();
    let before = application_tables(&pool).await;
    apply_migrations_up_to(&pool, n + 1).await.unwrap();
    assert_eq!(application_tables(&pool).await, before);
}

// ===========================================================================
// Story 37-2 (AC-1) — `20261114000002_exchange_rates`
// ===========================================================================

const COURS_VERSION: i64 = 20261114000002;
const COURS_LABEL: &str = "exchange_rates";

/// AC-1 — la migration ajoute deux tables **système**, vides
/// (`_kesh_fetched_exchange_rates`, `_kesh_exchange_rate_fetch`), et
/// **exactement une** table applicative, `exchange_rates`, vide ; aucune ligne
/// existante n'est modifiée. Montage **résolu par version** (P6), et assertion
/// de montage : les trois tables sont absentes avant, la société semée est là.
/// La base est montée jusqu'à la migration de 37-2 incluse (`n + 1`), non
/// jusqu'à la dernière du dépôt : une migration future ne change pas ce que ce
/// test regarde.
#[sqlx::test(migrations = false)]
async fn exchange_rates_adds_two_system_tables_and_one_application_table(pool: MySqlPool) {
    let n = common::migrations_before(COURS_VERSION, COURS_LABEL);
    apply_migrations_up_to(&pool, n).await.unwrap();
    let company_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language, \
         multi_currency_enabled) VALUES ('Cours SA', 'Rue 1, 1000 Lausanne', 'Pme', 'FR', 'FR', TRUE) \
         RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let before = application_tables(&pool).await;
    for t in [
        "exchange_rates",
        "_kesh_fetched_exchange_rates",
        "_kesh_exchange_rate_fetch",
    ] {
        assert!(
            !before.contains(&t.to_string()),
            "assertion de montage : {t} absente avant"
        );
    }
    let company_before: (String, bool) =
        sqlx::query_as("SELECT name, multi_currency_enabled FROM companies WHERE id = ?")
            .bind(company_id)
            .fetch_one(&pool)
            .await
            .unwrap();

    apply_migrations_up_to(&pool, n + 1).await.unwrap();

    let mut expected = before.clone();
    expected.extend(
        [
            "_kesh_exchange_rate_fetch",
            "_kesh_fetched_exchange_rates",
            "exchange_rates",
        ]
        .map(String::from),
    );
    expected.sort();
    let mut after = application_tables(&pool).await;
    after.sort();
    assert_eq!(after, expected, "deux tables système et une applicative");
    let applicatives = kesh_db::backup::TABLES_TO_TRUNCATE;
    assert!(applicatives.contains(&"exchange_rates"));
    assert!(!applicatives.contains(&"_kesh_fetched_exchange_rates"));
    assert!(!applicatives.contains(&"_kesh_exchange_rate_fetch"));
    for t in [
        "exchange_rates",
        "_kesh_fetched_exchange_rates",
        "_kesh_exchange_rate_fetch",
    ] {
        let rows: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {t}")))
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(rows, 0, "{t} vide : la migration n'écrit aucune donnée");
    }
    let company_after: (String, bool) =
        sqlx::query_as("SELECT name, multi_currency_enabled FROM companies WHERE id = ?")
            .bind(company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(company_after, company_before, "ligne companies intacte");
    let min_required: String =
        sqlx::query_scalar("SELECT kesh_version_min_required FROM _kesh_version WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(min_required, "0.17.6", "migration non breaking");
}

// ===========================================================================
// Story 37-3a (AC-1) — `20261114000003_journal_lines_foreign_currency`
// ===========================================================================

const LIGNES_EN_DEVISE_VERSION: i64 = 20261114000003;
const LIGNES_EN_DEVISE_LABEL: &str = "journal_lines_foreign_currency";

/// AC-1 — la migration ajoute à `journal_entry_lines` **trois** colonnes
/// `NULL` (`amount_currency`, `exchange_rate`, `rate_source`) et **aucune**
/// colonne de devise (CR-4, T3) ; une ligne existante les reçoit à `NULL` et
/// garde toutes ses autres colonnes ; aucune table neuve ; non breaking.
/// Montage **résolu par version** (P6), assertion de montage : les colonnes
/// sont absentes avant, la ligne semée est là. Montée jusqu'à cette migration
/// incluse (`n + 1`).
#[sqlx::test(migrations = false)]
async fn journal_lines_foreign_currency_adds_three_nullable_columns(pool: MySqlPool) {
    let n = common::migrations_before(LIGNES_EN_DEVISE_VERSION, LIGNES_EN_DEVISE_LABEL);
    apply_migrations_up_to(&pool, n).await.unwrap();
    let company_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Lignes SA', 'Rue 1, 1000 Lausanne', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let fy_id: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, '2026', '2026-01-01', '2026-12-31', 'Open') RETURNING id",
    )
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut comptes = Vec::new();
    for (numero, genre) in [("1000", "Asset"), ("3000", "Revenue")] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO accounts (company_id, number, name, account_type) \
             VALUES (?, ?, ?, ?) RETURNING id",
        )
        .bind(company_id)
        .bind(numero)
        .bind(numero)
        .bind(genre)
        .fetch_one(&pool)
        .await
        .unwrap();
        comptes.push(id);
    }
    let entry_id: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 1, '2026-03-01', 'OD', 'Avant') RETURNING id",
    )
    .bind(company_id)
    .bind(fy_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    for (ordre, compte, debit, credit) in [(1, comptes[0], "10", "0"), (2, comptes[1], "0", "10")] {
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(entry_id)
        .bind(compte)
        .bind(ordre)
        .bind(debit)
        .bind(credit)
        .execute(&pool)
        .await
        .unwrap();
    }
    let avant_cols = columns_of(&pool, "journal_entry_lines").await;
    for c in ["amount_currency", "exchange_rate", "rate_source"] {
        assert!(
            !avant_cols.contains(&c.to_string()),
            "assertion de montage : {c} absente"
        );
    }
    let avant = table_snapshot_on(&pool, "journal_entry_lines", &avant_cols).await;
    assert_eq!(avant.len(), 2, "montage : deux lignes semées");
    let tables_avant = application_tables(&pool).await;

    apply_migrations_up_to(&pool, n + 1).await.unwrap();

    let apres_cols = columns_of(&pool, "journal_entry_lines").await;
    let neuves: Vec<String> = apres_cols
        .iter()
        .filter(|c| !avant_cols.contains(c))
        .cloned()
        .collect();
    assert_eq!(
        neuves,
        vec!["amount_currency", "exchange_rate", "rate_source"],
        "trois colonnes, aucune de devise"
    );
    assert!(
        !apres_cols
            .iter()
            .any(|c| c.contains("currency") && c != "amount_currency"),
        "aucune colonne de devise : {apres_cols:?}"
    );
    let nullable: Vec<String> = sqlx::query_scalar(
        "SELECT IS_NULLABLE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() \
         AND TABLE_NAME = 'journal_entry_lines' \
         AND COLUMN_NAME IN ('amount_currency', 'exchange_rate', 'rate_source')",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(nullable, vec!["YES"; 3]);
    assert_eq!(
        table_snapshot_on(&pool, "journal_entry_lines", &avant_cols).await,
        avant,
        "lignes existantes intactes"
    );
    let nulles: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines WHERE amount_currency IS NULL \
         AND exchange_rate IS NULL AND rate_source IS NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(nulles, 2, "les lignes existantes sont en CHF");
    assert_eq!(
        application_tables(&pool).await,
        tables_avant,
        "aucune table neuve"
    );
    let min_required: String =
        sqlx::query_scalar("SELECT kesh_version_min_required FROM _kesh_version WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(min_required, "0.17.6", "migration non breaking");
}

// ---------------------------------------------------------------------------
// Story 49-1a (#1242) — T1 : la migration des types de lignes ne change aucune
// facture ni aucun avoir existants (AC2, AC9 f).
// ---------------------------------------------------------------------------

const LINE_TYPES_VERSION: i64 = 20261118000002;
const LINE_TYPES_LABEL: &str = "invoice_line_types";

/// Les tables dont l'empreinte doit traverser la montée intacte.
const TABLES_EMPREINTE: [&str; 6] = [
    "invoices",
    "invoice_lines",
    "credit_notes",
    "credit_note_lines",
    "journal_entry_lines",
    "invoice_settlements",
];

/// Témoin chiffré (V5-4) : par table, (nombre de colonnes d'avant, nombre de
/// lignes rendues par l'empreinte). Une table vidée, une liste de colonnes
/// vide ou un peuplement amputé le font rougir.
const TEMOIN: [(&str, usize, usize); 6] = [
    ("invoices", 24, 6),
    ("invoice_lines", 10, 16),
    ("credit_notes", 13, 1),
    ("credit_note_lines", 10, 8),
    ("journal_entry_lines", 12, 25),
    ("invoice_settlements", 13, 3),
];

/// Les colonnes d'une table, dans l'ordre du schéma.
async fn colonnes_de(pool: &MySqlPool, table: &str) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT COLUMN_NAME FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? ORDER BY ORDINAL_POSITION",
    )
    .bind(table)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// L'empreinte d'une table sur une liste de colonnes : une chaîne par ligne,
/// toutes colonnes converties en texte (`NULL` distingué), dans l'ordre des `id`.
async fn empreinte(pool: &MySqlPool, table: &str, colonnes: &[String]) -> Vec<String> {
    let exprs: Vec<String> = colonnes
        .iter()
        .map(|c| format!("COALESCE(CAST(`{c}` AS CHAR), '<NULL>')"))
        .collect();
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT CONCAT_WS('|', {}) FROM {table} ORDER BY id",
        exprs.join(", ")
    )))
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Écriture brute : rend l'id de l'écriture et ceux de ses lignes.
async fn ecriture_brute(
    pool: &MySqlPool,
    s: &kesh_db::test_fixtures::SeededCompany,
    numero: i64,
    journal: &str,
    lignes: &[(i64, &str, &str)],
) -> (i64, Vec<i64>) {
    let entry_id = sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, ?, '2026-03-10', ?, ?)",
    )
    .bind(s.company_id)
    .bind(s.fiscal_year_id)
    .bind(numero)
    .bind(journal)
    .bind(format!("Pièce {numero}"))
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let mut ids = Vec::new();
    for (ordre, (account, debit, credit)) in lignes.iter().enumerate() {
        let id = sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(entry_id)
        .bind(account)
        .bind(ordre as i32 + 1)
        .bind(*debit)
        .bind(*credit)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        ids.push(id);
    }
    (entry_id, ids)
}

/// Une ligne de facture brute : (description, quantité, prix, taux, total).
type LigneBrute<'a> = (&'a str, &'a str, &'a str, &'a str, &'a str);

/// Facture brute de forme 0.19.0 (sans `line_type`) : rend son id. Compte de
/// produit 3000 sur chaque ligne.
#[allow(clippy::too_many_arguments)]
async fn facture_brute(
    pool: &MySqlPool,
    s: &kesh_db::test_fixtures::SeededCompany,
    contact: i64,
    numero: &str,
    status: &str,
    entry: i64,
    rounding: &str,
    lignes: &[LigneBrute<'_>],
) -> i64 {
    let total: rust_decimal::Decimal = lignes
        .iter()
        .map(|l| l.4.parse::<rust_decimal::Decimal>().unwrap())
        .sum();
    let id = sqlx::query(
        "INSERT INTO invoices (company_id, contact_id, invoice_number, status, date, due_date, \
         payment_terms, total_amount, rounding_amount, journal_entry_id, version) \
         VALUES (?, ?, ?, ?, '2026-03-10', '2026-04-09', '30 jours', ?, ?, ?, 3)",
    )
    .bind(s.company_id)
    .bind(contact)
    .bind(numero)
    .bind(status)
    .bind(total)
    .bind(rounding)
    .bind(entry)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    for (pos, (desc, q, p, v, t)) in lignes.iter().enumerate() {
        // La forme exacte de `invoices.rs` en 0.19.0 : pas de `line_type`.
        sqlx::query(
            "INSERT INTO invoice_lines (invoice_id, position, description, quantity, \
             unit_price, vat_rate, line_total, revenue_account_id) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(pos as i32)
        .bind(*desc)
        .bind(*q)
        .bind(*p)
        .bind(*v)
        .bind(*t)
        .bind(s.accounts["3000"])
        .execute(pool)
        .await
        .unwrap();
    }
    id
}

/// Règlement brut, `internal_account` sur la caisse (1000).
async fn reglement_brut(
    pool: &MySqlPool,
    s: &kesh_db::test_fixtures::SeededCompany,
    invoice: i64,
    entry: i64,
    entry_line: Option<i64>,
    amount: &str,
) {
    sqlx::query(
        "INSERT INTO invoice_settlements (company_id, invoice_id, journal_entry_id, amount, \
         settled_on, settlement_type, settlement_account_id, journal_entry_line_id) \
         VALUES (?, ?, ?, ?, '2026-03-20', 'internal_account', ?, ?)",
    )
    .bind(s.company_id)
    .bind(invoice)
    .bind(entry)
    .bind(amount)
    .bind(s.accounts["1000"])
    .bind(entry_line)
    .execute(pool)
    .await
    .unwrap();
}

/// Les `CHECK` de `t` (`invoice_lines` ou `credit_note_lines`) après la montée
/// jusqu'à la dernière migration, triées : celles d'origine, celles des documents
/// codés (Story 85-2) et, pour `invoice_lines` seule, celles de la nature d'une ligne
/// de bail (Story 80-5a).
fn contraintes_de_lignes(t: &str) -> Vec<String> {
    let mut noms = vec![
        "description_not_empty",
        "line_total_non_negative",
        "line_type",
        "price_type",
        "priced_quantity",
        "unit_price_non_negative",
        "unpriced_neutral",
        "unpriced_no_vat_code",
        "vat_rate_range",
    ];
    if t == "invoice_lines" {
        noms.extend(["lease_nature", "unpriced_no_lease_nature"]);
    }
    let mut noms: Vec<String> = noms.iter().map(|c| format!("chk_{t}_{c}")).collect();
    // L'ordre de `information_schema` : « _ » y suit les lettres.
    noms.sort_by_key(|n| n.to_ascii_uppercase());
    noms
}

/// T1 (AC2, AC9 f) — une base 0.19.0 peuplée **en SQL brut de forme 0.19.0**
/// (jamais par le dépôt, qui écrit `line_type`) : factures payée et au PDF
/// figé, impayée à deux taux et arrondie, annulée par un avoir à huit lignes,
/// réglées ensemble par un règlement groupé, et une dernière impayée ; la
/// migration appliquée, toutes les colonnes d'avant sont identiques, toutes les
/// lignes sont `priced`, TTC et reste dû inchangés, les contraintes d'avant
/// toujours là. Puis un avoir émis **après** la montée sur une facture
/// **d'avant** reprend ses lignes à l'identique, toutes `priced`.
#[sqlx::test(migrations = false)]
async fn line_types_migration_keeps_real_invoices(pool: MySqlPool) {
    use kesh_db::repositories::{credit_notes, invoice_settlements, invoices};
    use rust_decimal::Decimal;

    apply_migrations_up_to(
        &pool,
        common::migrations_before(LINE_TYPES_VERSION, LINE_TYPES_LABEL),
    )
    .await
    .expect("apply_migrations_up_to(avant invoice_line_types) failed");
    let colonne: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() \
         AND COLUMN_NAME = 'line_type'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        colonne, 0,
        "assertion de montage : la migration n'a pas tourné"
    );

    let s = kesh_db::test_fixtures::seed_accounting_company(&pool)
        .await
        .unwrap();
    let contact: i64 = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, address) \
         VALUES (?, 'Entreprise', 'Locataire SA', TRUE, 'Rue 1\n1000 Lausanne')",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let (c1000, c1100, c2000, c3000) = (
        s.accounts["1000"],
        s.accounts["1100"],
        s.accounts["2000"],
        s.accounts["3000"],
    );

    // F1 — payée, PDF figé, une ligne à 8.1 %.
    let (e1, _) = ecriture_brute(
        &pool,
        &s,
        1,
        "Ventes",
        &[
            (c1100, "1081.00", "0"),
            (c3000, "0", "1000.00"),
            (c2000, "0", "81.00"),
        ],
    )
    .await;
    let f1 = facture_brute(
        &pool,
        &s,
        contact,
        "F-2026-001",
        "validated",
        e1,
        "0",
        &[("Loyer de mars", "1", "1000.00", "8.10", "1000.00")],
    )
    .await;
    sqlx::query(
        "UPDATE invoices SET pdf_storage_path = 'invoices/1/F-2026-001.pdf', \
         pdf_sha256 = REPEAT('a', 64), pdf_frozen_at = '2026-03-11 08:00:00.123', \
         pdf_language = 'FR', paid_at = '2026-03-20 00:00:00' WHERE id = ?",
    )
    .bind(f1)
    .execute(&pool)
    .await
    .unwrap();
    let (r1, _) = ecriture_brute(
        &pool,
        &s,
        2,
        "Caisse",
        &[(c1000, "1081.00", "0"), (c1100, "0", "1081.00")],
    )
    .await;
    reglement_brut(&pool, &s, f1, r1, None, "1081.00").await;

    // F2 — impayée, non figée, trois lignes, deux taux, arrondi à 5 centimes.
    let (e2, _) = ecriture_brute(
        &pool,
        &s,
        3,
        "Ventes",
        &[
            (c1100, "189.95", "0"),
            (c3000, "0", "179.10"),
            (c2000, "0", "10.83"),
            (s.accounts["4000"], "0", "0.02"),
        ],
    )
    .await;
    let f2 = facture_brute(
        &pool,
        &s,
        contact,
        "F-2026-002",
        "validated",
        e2,
        "0.02",
        &[
            ("Charges", "1", "100.00", "8.10", "100.00"),
            ("Jardin", "2", "33.35", "2.60", "66.70"),
            ("Frais", "1", "12.40", "8.10", "12.40"),
        ],
    )
    .await;

    // F3 — annulée par un avoir, huit lignes.
    let huit: Vec<String> = (1..=8).map(|i| format!("Poste {i}")).collect();
    let huit_refs: Vec<LigneBrute<'_>> = huit
        .iter()
        .map(|d| (d.as_str(), "1", "10.00", "8.10", "10.00"))
        .collect();
    let (e3, _) = ecriture_brute(
        &pool,
        &s,
        4,
        "Ventes",
        &[
            (c1100, "86.48", "0"),
            (c3000, "0", "80.00"),
            (c2000, "0", "6.48"),
        ],
    )
    .await;
    let f3 = facture_brute(
        &pool,
        &s,
        contact,
        "F-2026-003",
        "cancelled",
        e3,
        "0",
        &huit_refs,
    )
    .await;
    let (a3, _) = ecriture_brute(
        &pool,
        &s,
        5,
        "Ventes",
        &[
            (c1100, "0", "86.48"),
            (c3000, "80.00", "0"),
            (c2000, "6.48", "0"),
        ],
    )
    .await;
    let avoir = sqlx::query(
        "INSERT INTO credit_notes (company_id, contact_id, invoice_id, credit_note_number, \
         status, date, total_amount, journal_entry_id) \
         VALUES (?, ?, ?, 'AV-2026-001', 'issued', '2026-03-15', 80.00, ?)",
    )
    .bind(s.company_id)
    .bind(contact)
    .bind(f3)
    .bind(a3)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    for (pos, (desc, q, p, v, t)) in huit_refs.iter().enumerate() {
        // La forme exacte de `credit_notes.rs` en 0.19.0 : pas de `line_type`.
        sqlx::query(
            "INSERT INTO credit_note_lines (credit_note_id, position, description, quantity, \
             unit_price, vat_rate, line_total, revenue_account_id) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(avoir)
        .bind(pos as i32)
        .bind(*desc)
        .bind(*q)
        .bind(*p)
        .bind(*v)
        .bind(*t)
        .bind(c3000)
        .execute(&pool)
        .await
        .unwrap();
    }

    // F4, F5 — réglées ensemble par un règlement groupé (une écriture, une
    // ligne de créance par facture).
    let mut groupees = Vec::new();
    for (n, numero) in [(6, "F-2026-004"), (7, "F-2026-005")] {
        let (e, _) = ecriture_brute(
            &pool,
            &s,
            n,
            "Ventes",
            &[(c1100, "200.00", "0"), (c3000, "0", "200.00")],
        )
        .await;
        groupees.push(
            facture_brute(
                &pool,
                &s,
                contact,
                numero,
                "validated",
                e,
                "0",
                &[("Place de parc", "1", "200.00", "0.00", "200.00")],
            )
            .await,
        );
    }
    let (rg, lignes_rg) = ecriture_brute(
        &pool,
        &s,
        8,
        "Caisse",
        &[
            (c1000, "400.00", "0"),
            (c1100, "0", "200.00"),
            (c1100, "0", "200.00"),
        ],
    )
    .await;
    for (i, f) in groupees.iter().enumerate() {
        reglement_brut(&pool, &s, *f, rg, Some(lignes_rg[i + 1]), "200.00").await;
        sqlx::query("UPDATE invoices SET paid_at = '2026-03-20 00:00:00' WHERE id = ?")
            .bind(f)
            .execute(&pool)
            .await
            .unwrap();
    }

    // F6 — impayée, deux lignes : l'avoir émis APRÈS la montée (AC9 f).
    let (e6, _) = ecriture_brute(
        &pool,
        &s,
        9,
        "Ventes",
        &[
            (c1100, "432.40", "0"),
            (c3000, "0", "400.00"),
            (c2000, "0", "32.40"),
        ],
    )
    .await;
    let f6 = facture_brute(
        &pool,
        &s,
        contact,
        "F-2026-006",
        "validated",
        e6,
        "0",
        &[
            ("Loyer d'avril", "1", "300.00", "8.10", "300.00"),
            ("Charges d'avril", "1", "100.00", "8.10", "100.00"),
        ],
    )
    .await;
    let factures = [f1, f2, f3, groupees[0], groupees[1], f6];

    // --- Empreinte d'avant -------------------------------------------------
    let mut colonnes_avant = Vec::new();
    let mut avant = Vec::new();
    for t in TABLES_EMPREINTE {
        let cols = colonnes_de(&pool, t).await;
        avant.push(empreinte(&pool, t, &cols).await);
        colonnes_avant.push(cols);
    }
    let mut montants_avant = Vec::new();
    for f in factures {
        // Story 85-3 : schéma d'avant la règle par pièce, formes d'avant.
        montants_avant.push(ttc_et_reste_avant_85_3(&pool, f).await);
    }
    let figees: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM invoices WHERE pdf_sha256 IS NOT NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(figees, 1, "témoin : une facture au PDF figé");

    // --- La montée -----------------------------------------------------------
    kesh_db::MIGRATOR.run(&pool).await.expect("MIGRATOR.run()");

    // --- Empreinte d'après, sur les colonnes d'avant -----------------------
    for (i, t) in TABLES_EMPREINTE.iter().enumerate() {
        let apres = empreinte(&pool, t, &colonnes_avant[i]).await;
        let (nom, nb_cols, nb_lignes) = TEMOIN[i];
        assert_eq!(nom, *t);
        assert_eq!(colonnes_avant[i].len(), nb_cols, "témoin : colonnes de {t}");
        assert_eq!(avant[i].len(), nb_lignes, "témoin : lignes de {t} avant");
        assert_eq!(apres.len(), nb_lignes, "témoin : lignes de {t} après");
        assert_eq!(apres, avant[i], "{t} : une colonne d'avant a changé");
    }
    for (f, attendu) in factures.iter().zip(&montants_avant) {
        let apres = (
            invoices::total_ttc(&pool, *f).await.unwrap(),
            invoice_settlements::amount_due(&pool, *f).await.unwrap(),
        );
        assert_eq!(&apres, attendu, "facture {f} : TTC ou reste dû changé");
    }
    for t in ["invoice_lines", "credit_note_lines"] {
        let autres: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM {t} WHERE line_type <> 'priced'"
        )))
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            autres, 0,
            "{t} : toutes les lignes existantes sont `priced`"
        );
    }

    // Les contraintes d'avant sont toujours là ; la seule retirée est la
    // quantité positive, remplacée par sa forme limitée aux lignes chiffrées.
    for t in ["invoice_lines", "credit_note_lines"] {
        let checks: Vec<String> = sqlx::query_scalar(
            "SELECT CONSTRAINT_NAME FROM information_schema.CHECK_CONSTRAINTS \
             WHERE CONSTRAINT_SCHEMA = DATABASE() AND TABLE_NAME = ? ORDER BY CONSTRAINT_NAME",
        )
        .bind(t)
        .fetch_all(&pool)
        .await
        .unwrap();
        let attendues = contraintes_de_lignes(t);
        assert_eq!(checks, attendues, "{t} : contraintes CHECK");
        let unique: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM information_schema.TABLE_CONSTRAINTS \
             WHERE CONSTRAINT_SCHEMA = DATABASE() AND TABLE_NAME = ? \
             AND CONSTRAINT_TYPE = 'UNIQUE' AND CONSTRAINT_NAME = ?",
        )
        .bind(t)
        .bind(format!("uq_{t}_position"))
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(unique, 1, "{t} : unicité de la position");
    }
    let min_required: String =
        sqlx::query_scalar("SELECT kesh_version_min_required FROM _kesh_version WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(min_required, "0.17.6", "migration non breaking");

    // --- AC9 f : l'avoir émis après la montée sur une facture d'avant --------
    let (_, lignes_facture) = invoices::find_by_id_with_lines(&pool, s.company_id, f6)
        .await
        .unwrap()
        .unwrap();
    let issued = credit_notes::create_credit_note(
        &pool,
        kesh_db::entities::NewCreditNote {
            company_id: s.company_id,
            invoice_id: f6,
            date: chrono::NaiveDate::from_ymd_opt(2026, 4, 2).unwrap(),
        },
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect("avoir sur une facture d'avant la montée");
    let attendues: Vec<_> = lignes_facture
        .iter()
        .map(|l| {
            (
                l.position,
                l.description.clone(),
                l.quantity,
                l.unit_price,
                l.vat_rate,
                l.line_total,
                l.revenue_account_id,
                l.line_type,
            )
        })
        .collect();
    let recopiees: Vec<_> = issued
        .lines
        .iter()
        .map(|l| {
            (
                l.position,
                l.description.clone(),
                l.quantity,
                l.unit_price,
                l.vat_rate,
                l.line_total,
                l.revenue_account_id,
                l.line_type,
            )
        })
        .collect();
    assert_eq!(
        recopiees, attendues,
        "l'avoir recopie les lignes à l'identique"
    );
    assert!(
        issued
            .lines
            .iter()
            .all(|l| l.line_type == kesh_db::entities::LineType::Priced)
    );
    // La contre-passation inverse exactement la vente : créance, produit, TVA.
    let mut contre: Vec<(i64, Decimal, Decimal)> = issued
        .journal_entry
        .lines
        .iter()
        .map(|l| (l.account_id, l.credit, l.debit))
        .collect();
    contre.sort();
    let mut vente: Vec<(i64, Decimal, Decimal)> = vec![
        (c1100, Decimal::new(43240, 2), Decimal::ZERO),
        (c3000, Decimal::ZERO, Decimal::new(40000, 2)),
        (c2000, Decimal::ZERO, Decimal::new(3240, 2)),
    ];
    vente.sort();
    assert_eq!(contre, vente, "l'écriture de l'avoir inverse la vente");
}

/// Story 49-1a, revue P1 (E1, B3, A5, E4) — **une migration interrompue entre
/// ses deux `ALTER`**, et la reprise que l'en-tête de la migration, l'audit
/// d'idempotence et le manuel d'administration décrivent.
///
/// sqlx-mysql 0.9.1 inscrit la migration **avant** de l'exécuter (`success =
/// FALSE`, `execution_time = -1`) ; le premier `ALTER` de MariaDB valide
/// implicitement cette ligne. L'état laissé par une coupure entre les deux
/// `ALTER` est donc : `invoice_lines` migrée, `credit_note_lines` intacte, une
/// ligne `success = 0`. Le test reconstitue exactement cet état (la ligne telle
/// que sqlx l'écrit, puis le seul premier `ALTER` du fichier), puis vérifie :
/// (1) `MIGRATOR.run()` refuse (`MigrateError::Dirty`) — Kesh ne démarre pas ;
/// (2) après `DELETE … AND success = 0`, `MIGRATOR.run()` passe : le rejeu est
/// sans effet sur `invoice_lines` et termine `credit_note_lines` ; (3) le schéma
/// final est celui d'une montée ordinaire, et la ligne de la migration est
/// `success = 1`.
#[sqlx::test(migrations = false)]
async fn line_types_migration_resumes_after_a_half_run(pool: MySqlPool) {
    apply_migrations_up_to(
        &pool,
        common::migrations_before(LINE_TYPES_VERSION, LINE_TYPES_LABEL),
    )
    .await
    .expect("apply_migrations_up_to(avant invoice_line_types) failed");
    let m = kesh_db::MIGRATOR
        .migrations
        .iter()
        .find(|m| m.version == LINE_TYPES_VERSION)
        .expect("migration présente");

    // La ligne que sqlx écrit avant le script (sqlx-mysql `migrate.rs`).
    sqlx::query(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time) \
         VALUES (?, ?, FALSE, ?, -1)",
    )
    .bind(m.version)
    .bind(m.description.as_ref())
    .bind(m.checksum.as_ref())
    .execute(&pool)
    .await
    .unwrap();
    // Le seul premier `ALTER` du fichier (en-tête compris), puis la « coupure ».
    let (premier, reste) = m
        .sql
        .as_str()
        .split_once("\nALTER TABLE credit_note_lines")
        .expect("le second ALTER porte sur credit_note_lines");
    assert!(premier.contains("ALTER TABLE invoice_lines") && !reste.is_empty());
    sqlx::raw_sql(sqlx::AssertSqlSafe(premier))
        .execute(&pool)
        .await
        .expect("premier ALTER");

    let colonne = |table: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() \
                 AND TABLE_NAME = ? AND COLUMN_NAME = 'line_type'",
            )
            .bind(table)
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };
    assert_eq!(
        (
            colonne("invoice_lines").await,
            colonne("credit_note_lines").await
        ),
        (1, 0),
        "état à mi-chemin : la première table seule"
    );

    // (1) Kesh refuse de démarrer.
    match kesh_db::MIGRATOR.run(&pool).await {
        Err(sqlx::migrate::MigrateError::Dirty(v)) => assert_eq!(v, LINE_TYPES_VERSION),
        autre => panic!("attendu Dirty({LINE_TYPES_VERSION}), reçu {autre:?}"),
    }

    // (2) La reprise documentée.
    let retirees =
        sqlx::query("DELETE FROM _sqlx_migrations WHERE version = 20261118000002 AND success = 0")
            .execute(&pool)
            .await
            .unwrap()
            .rows_affected();
    assert_eq!(retirees, 1, "la ligne success = 0 existait");
    kesh_db::MIGRATOR
        .run(&pool)
        .await
        .expect("le rejeu après le retrait de la ligne passe");

    // (3) Le schéma final.
    assert_eq!(
        (
            colonne("invoice_lines").await,
            colonne("credit_note_lines").await
        ),
        (1, 1)
    );
    for t in ["invoice_lines", "credit_note_lines"] {
        let checks: Vec<String> = sqlx::query_scalar(
            "SELECT CONSTRAINT_NAME FROM information_schema.CHECK_CONSTRAINTS \
             WHERE CONSTRAINT_SCHEMA = DATABASE() AND TABLE_NAME = ? ORDER BY CONSTRAINT_NAME",
        )
        .bind(t)
        .fetch_all(&pool)
        .await
        .unwrap();
        let attendues = contraintes_de_lignes(t);
        assert_eq!(checks, attendues, "{t} : contraintes après la reprise");
    }
    let succes: bool = sqlx::query_scalar("SELECT success FROM _sqlx_migrations WHERE version = ?")
        .bind(LINE_TYPES_VERSION)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(succes, "la migration est inscrite réussie");
}

/// Version de la migration de la Story 47-1.
const MIROIR_VERSION: i64 = 20261119000001;

/// Story 47-1 (AC-2) — une base d'**avant** la migration du compte miroir,
/// **peuplée** (société, comptes en CHF et en devise, archivé, à rôle), monte
/// sans écart : données d'avant intactes, `mirror_account_id` à `NULL` partout,
/// `kesh_version_min_required` inchangé (migration non breaking). Montage
/// **résolu par version** (P6), assertion de montage : la colonne est absente
/// avant. Semis en SQL brut (le dépôt lit la colonne neuve).
#[sqlx::test(migrations = false)]
async fn compte_miroir_la_montee_garde_les_comptes_et_pose_null(pool: MySqlPool) {
    apply_migrations_up_to(
        &pool,
        common::migrations_before(MIROIR_VERSION, "account_mirror"),
    )
    .await
    .expect("apply_migrations_up_to(avant account_mirror) failed");
    let colonne = || async {
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() \
             AND TABLE_NAME = 'accounts' AND COLUMN_NAME = 'mirror_account_id'",
        )
        .fetch_one(&pool)
        .await
        .unwrap()
    };
    assert_eq!(
        colonne().await,
        0,
        "assertion de montage : la migration n'a pas tourné"
    );

    let company_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Miroir SA', 'Rue 1, 1000 Lausanne', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, postable, active, role, currency) VALUES \
         (?, '1000', 'Caisse', 'Asset', TRUE, TRUE, NULL, NULL), \
         (?, '1179', 'Créances sociales', 'Asset', FALSE, TRUE, NULL, NULL), \
         (?, '1020', 'Banque EUR', 'Asset', TRUE, TRUE, NULL, 'EUR'), \
         (?, '2270', 'Dettes sociales', 'Liability', TRUE, FALSE, NULL, NULL), \
         (?, '2200', 'TVA due', 'Liability', TRUE, TRUE, 'VatPayable', NULL)",
    )
    .bind(company_id)
    .bind(company_id)
    .bind(company_id)
    .bind(company_id)
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap();
    type Ligne = (
        String,
        String,
        String,
        bool,
        bool,
        Option<String>,
        Option<String>,
        i32,
    );
    let lire = || async {
        sqlx::query_as::<_, Ligne>(
            "SELECT number, name, account_type, postable, active, role, currency, version \
             FROM accounts WHERE company_id = ? ORDER BY number",
        )
        .bind(company_id)
        .fetch_all(&pool)
        .await
        .unwrap()
    };
    let avant = lire().await;
    let min_avant: String =
        sqlx::query_scalar("SELECT kesh_version_min_required FROM _kesh_version WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();

    kesh_db::MIGRATOR.run(&pool).await.expect("montée");

    assert_eq!(colonne().await, 1);
    assert_eq!(lire().await, avant, "comptes d'avant intacts");
    let poses: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM accounts WHERE mirror_account_id IS NOT NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(poses, 0, "aucun miroir posé par la montée");
    let min_apres: String =
        sqlx::query_scalar("SELECT kesh_version_min_required FROM _kesh_version WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(min_apres, min_avant, "migration non breaking");
    assert_eq!(min_apres, "0.17.6");
}

/// Le compte miroir publié après la 0.20.0 — sa migration porte un numéro
/// (`20261119000001`) **antérieur** à ceux de la 0.20.0 (`20261120000001`,
/// `20261120000003`) : elle a été écrite avant elles, et son fichier ne se
/// renomme pas (une installation l'a déjà appliquée, P8). Une base en 0.20.0
/// porte donc toutes les migrations du dépôt **sauf** celle-ci, et la montée
/// doit l'appliquer quand même, hors de l'ordre des numéros. Montage résolu par
/// version (P6), assertions de montage : la migration Stripe appliquée, la
/// colonne du miroir absente.
#[sqlx::test(migrations = false)]
async fn compte_miroir_s_applique_sur_une_base_0_20_0(pool: MySqlPool) {
    let all = &kesh_db::MIGRATOR.migrations;
    let sans_miroir: Vec<_> = all
        .iter()
        .filter(|m| m.version != MIROIR_VERSION)
        .cloned()
        .collect();
    assert_eq!(
        sans_miroir.len() + 1,
        all.len(),
        "la migration du miroir est au dépôt"
    );
    assert!(
        all.iter().any(|m| m.version > MIROIR_VERSION),
        "assertion de montage : des migrations de numéro supérieur précèdent la montée"
    );
    let base_0_20_0 = Migrator {
        migrations: Cow::Owned(sans_miroir),
        ignore_missing: kesh_db::MIGRATOR.ignore_missing,
        locking: kesh_db::MIGRATOR.locking,
        no_tx: kesh_db::MIGRATOR.no_tx,
        ..Migrator::DEFAULT
    };
    base_0_20_0.run(&pool).await.expect("base 0.20.0");
    let colonne = || async {
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() \
             AND TABLE_NAME = 'accounts' AND COLUMN_NAME = 'mirror_account_id'",
        )
        .fetch_one(&pool)
        .await
        .unwrap()
    };
    assert_eq!(
        colonne().await,
        0,
        "assertion de montage : pas de colonne du miroir"
    );
    let stripe: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM _sqlx_migrations WHERE version = 20261120000003 AND success = 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        stripe, 1,
        "assertion de montage : la dernière migration de la 0.20.0 appliquée"
    );

    let company_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Miroir SA', 'Rue 1, 1000 Lausanne', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, postable) VALUES \
         (?, '1020', 'Banque', 'Asset', TRUE), (?, '2100.1', 'Découvert', 'Liability', FALSE)",
    )
    .bind(company_id)
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap();

    kesh_db::MIGRATOR
        .run(&pool)
        .await
        .expect("montée depuis la 0.20.0");

    assert_eq!(colonne().await, 1, "la migration du miroir a tourné");
    let inscrites: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        inscrites as usize,
        all.len(),
        "toutes les migrations inscrites"
    );
    let poses: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM accounts WHERE company_id = ? AND mirror_account_id IS NOT NULL",
    )
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(poses, 0, "aucun miroir posé par la montée");
    // Un second démarrage ne refait rien et ne refuse rien (checksums relus).
    kesh_db::MIGRATOR
        .run(&pool)
        .await
        .expect("second démarrage");
}

// ---------------------------------------------------------------------------
// Story 85-2 (AC-2, AC-11) — `20261216000001_vat_documents`, sur une base
// peuplée par les migrations précédentes.
// ---------------------------------------------------------------------------

/// Version de la migration des documents codés (Story 85-2).
const VAT_DOCUMENTS_VERSION: i64 = 20261216000001;
/// Son nom, pour le message d'un `MIGRATOR` qui ne la porterait plus.
const VAT_DOCUMENTS_LABEL: &str = "vat_documents";

/// Les neuf tables que la migration touche, avec leurs colonnes neuves et la
/// valeur que chaque ligne existante doit y prendre (défaut de la colonne).
const VAT_DOCUMENTS_NOUVELLES: &[(&str, &[(&str, &str)])] = &[
    (
        "products",
        &[("vat_code_id", "<NULL>"), ("price_type", "net")],
    ),
    (
        "invoice_lines",
        &[("vat_code_id", "<NULL>"), ("price_type", "net")],
    ),
    (
        "credit_note_lines",
        &[("vat_code_id", "<NULL>"), ("price_type", "net")],
    ),
    (
        "invoices",
        &[
            ("vat_rounding", "per_line"),
            ("supply_country", "<NULL>"),
            ("customer_vat_number", "<NULL>"),
        ],
    ),
    ("credit_notes", &[("vat_rounding", "per_line")]),
    ("supplier_invoices", &[("prices_include_vat", "0")]),
    (
        "supplier_invoice_lines",
        &[
            ("vat_code_id", "<NULL>"),
            ("vat_amount", "<NULL>"),
            ("declared_base_amount", "<NULL>"),
        ],
    ),
    ("contacts", &[("vat_number", "<NULL>")]),
    (
        "company_invoice_settings",
        &[
            ("default_product_price_type", "net"),
            ("price_display", "net"),
        ],
    ),
];

/// L'empreinte d'une table ordonnée par une clé donnée (la table des réglages
/// n'a pas de colonne `id`).
async fn empreinte_par(
    pool: &MySqlPool,
    table: &str,
    colonnes: &[String],
    cle: &str,
) -> Vec<String> {
    let exprs: Vec<String> = colonnes
        .iter()
        .map(|c| format!("COALESCE(CAST(`{c}` AS CHAR), '<NULL>')"))
        .collect();
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT CONCAT_WS('|', {}) FROM {table} ORDER BY {cle}",
        exprs.join(", ")
    )))
    .fetch_all(pool)
    .await
    .unwrap()
}

/// T (AC-2, AC-11 `migration_vat_documents_base_peuplee`) — une base peuplée
/// par les migrations précédentes (articles, factures validées et brouillon,
/// avoir, facture fournisseur, contacts, réglages), en SQL brut : la
/// migration passe, chaque ligne prend le défaut de chaque colonne neuve,
/// aucune colonne d'avant ne change, aucun total TTC ne change, et aucune
/// contrainte neuve ne rejette une ligne existante.
#[sqlx::test(migrations = false)]
async fn migration_vat_documents_base_peuplee(pool: MySqlPool) {
    use kesh_db::repositories::invoices::INVOICE_TTC_SUBQUERY_SQL;

    apply_migrations_up_to(
        &pool,
        common::migrations_before(VAT_DOCUMENTS_VERSION, VAT_DOCUMENTS_LABEL),
    )
    .await
    .expect("apply_migrations_up_to(avant vat_documents) failed");
    let colonne: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() \
         AND TABLE_NAME = 'invoices' AND COLUMN_NAME = 'vat_rounding'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        colonne, 0,
        "assertion de montage : la migration n'a pas tourné"
    );

    let s = kesh_db::test_fixtures::seed_accounting_company(&pool)
        .await
        .unwrap();
    let (c1100, c2000, c3000, c4000) = (
        s.accounts["1100"],
        s.accounts["2000"],
        s.accounts["3000"],
        s.accounts["4000"],
    );
    let contact: i64 = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, address, \
         ide_number) VALUES (?, 'Entreprise', 'Client SA', TRUE, TRUE, 'Rue 1\n1000 Lausanne', \
         'CHE109322551')",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client) \
         VALUES (?, 'Personne', 'Jeanne Martin', TRUE)",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap();
    for (nom, prix, taux) in [("Conseil", "150.00", "8.10"), ("Livre", "30.00", "2.60")] {
        sqlx::query(
            "INSERT INTO products (company_id, name, unit_price, vat_rate, \
             default_revenue_account_id) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(s.company_id)
        .bind(nom)
        .bind(prix)
        .bind(taux)
        .bind(c3000)
        .execute(&pool)
        .await
        .unwrap();
    }

    // Facture validée à deux taux, arrondie ; facture annulée par un avoir ;
    // un brouillon avec un commentaire.
    let (e1, _) = ecriture_brute(
        &pool,
        &s,
        1,
        "Ventes",
        &[
            (c1100, "1112.95", "0"),
            (c3000, "0", "1030.00"),
            (c2000, "0", "82.95"),
        ],
    )
    .await;
    let f1 = facture_brute(
        &pool,
        &s,
        contact,
        "F-2026-001",
        "validated",
        e1,
        "0.05",
        &[
            ("Conseil", "2", "500.00", "8.10", "1000.00"),
            ("Livre", "1", "30.00", "2.60", "30.00"),
        ],
    )
    .await;
    let (e2, _) = ecriture_brute(
        &pool,
        &s,
        2,
        "Ventes",
        &[
            (c1100, "108.10", "0"),
            (c3000, "0", "100.00"),
            (c2000, "0", "8.10"),
        ],
    )
    .await;
    let f2 = facture_brute(
        &pool,
        &s,
        contact,
        "F-2026-002",
        "cancelled",
        e2,
        "0",
        &[("Conseil", "1", "100.00", "8.10", "100.00")],
    )
    .await;
    let (a2, _) = ecriture_brute(
        &pool,
        &s,
        3,
        "Ventes",
        &[
            (c1100, "0", "108.10"),
            (c3000, "100.00", "0"),
            (c2000, "8.10", "0"),
        ],
    )
    .await;
    let avoir = sqlx::query(
        "INSERT INTO credit_notes (company_id, contact_id, invoice_id, credit_note_number, \
         status, date, total_amount, journal_entry_id) \
         VALUES (?, ?, ?, 'AV-2026-001', 'issued', '2026-03-15', 100.00, ?)",
    )
    .bind(s.company_id)
    .bind(contact)
    .bind(f2)
    .bind(a2)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO credit_note_lines (credit_note_id, position, description, quantity, \
         unit_price, vat_rate, line_total, revenue_account_id) \
         VALUES (?, 0, 'Conseil', 1, 100.00, 8.10, 100.00, ?)",
    )
    .bind(avoir)
    .bind(c3000)
    .execute(&pool)
    .await
    .unwrap();
    let brouillon = sqlx::query(
        "INSERT INTO invoices (company_id, contact_id, status, date, total_amount) \
         VALUES (?, ?, 'draft', '2026-03-20', 150.00)",
    )
    .bind(s.company_id)
    .bind(contact)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, \
         vat_rate, line_total, revenue_account_id, line_type) VALUES \
         (?, 0, 'Conseil', 1, 150.00, 8.10, 150.00, NULL, 'priced'), \
         (?, 1, 'Merci de votre confiance', 0, 0, 0, 0, NULL, 'comment')",
    )
    .bind(brouillon)
    .bind(brouillon)
    .execute(&pool)
    .await
    .unwrap();

    // Facture fournisseur en brouillon, deux lignes.
    let fournisseur = sqlx::query(
        "INSERT INTO supplier_invoices (company_id, contact_id, supplier_invoice_number, status, \
         invoice_date, total_amount) VALUES (?, ?, 'R-77', 'draft', '2026-03-05', 1110.40)",
    )
    .bind(s.company_id)
    .bind(contact)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO supplier_invoice_lines (supplier_invoice_id, position, description, \
         quantity, unit_price, vat_rate, line_total, expense_account_id) VALUES \
         (?, 0, 'Fournitures', 1, 1000.00, 8.10, 1000.00, ?), \
         (?, 1, 'Livres', 1, 30.00, 2.60, 30.00, ?)",
    )
    .bind(fournisseur)
    .bind(c4000)
    .bind(fournisseur)
    .bind(c4000)
    .execute(&pool)
    .await
    .unwrap();

    // Avant : colonnes, empreintes, totaux TTC.
    let mut avant = Vec::new();
    for (table, _) in VAT_DOCUMENTS_NOUVELLES {
        let cols = colonnes_de(&pool, table).await;
        let cle = if *table == "company_invoice_settings" {
            "company_id"
        } else {
            "id"
        };
        let lignes = empreinte_par(&pool, table, &cols, cle).await;
        assert!(
            !lignes.is_empty(),
            "assertion de montage : {table} est peuplée avant la migration"
        );
        avant.push((cols, lignes));
    }
    let ttc = |id: i64| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, rust_decimal::Decimal>(sqlx::AssertSqlSafe(format!(
                "SELECT {INVOICE_TTC_SUBQUERY_SQL} FROM invoices i WHERE i.id = ?"
            )))
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };
    // Story 85-3 : avant la migration, `vat_rounding` n'existe pas — le TTC se
    // mesure par la forme d'avant la règle par pièce ; après, par la forme courante.
    let ttc_avant = [
        ttc_et_reste_avant_85_3(&pool, f1).await.0,
        ttc_et_reste_avant_85_3(&pool, f2).await.0,
        ttc_et_reste_avant_85_3(&pool, brouillon).await.0,
    ];
    let min_required = || {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, String>(
                "SELECT kesh_version_min_required FROM _kesh_version WHERE id = 1",
            )
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };
    let min_required_avant = min_required().await;

    // Story 85-6b1 : la migration des documents codés **seule** (résolue par sa
    // version, P6) — une migration postérieure (`invoice_reverse_charge`)
    // ajouterait ses colonnes à `invoices` et fausserait la liste attendue.
    apply_migrations_up_to(
        &pool,
        common::migrations_before(VAT_DOCUMENTS_VERSION, VAT_DOCUMENTS_LABEL) + 1,
    )
    .await
    .expect("la migration des documents codés passe sur une base peuplée");

    // Après : les colonnes d'avant sont identiques ligne à ligne ; chaque
    // colonne neuve porte son défaut sur chaque ligne.
    for ((table, nouvelles), (cols_avant, lignes_avant)) in
        VAT_DOCUMENTS_NOUVELLES.iter().zip(&avant)
    {
        let cle = if *table == "company_invoice_settings" {
            "company_id"
        } else {
            "id"
        };
        let cols_apres = colonnes_de(&pool, table).await;
        let mut attendues = cols_avant.clone();
        attendues.extend(nouvelles.iter().map(|(c, _)| c.to_string()));
        assert_eq!(
            cols_apres, attendues,
            "{table} : seules les colonnes neuves s'ajoutent, en fin de table"
        );
        assert_eq!(
            &empreinte_par(&pool, table, cols_avant, cle).await,
            lignes_avant,
            "{table} : les colonnes d'avant ne changent pas"
        );
        for (colonne, defaut) in *nouvelles {
            let valeurs = empreinte_par(&pool, table, &[colonne.to_string()], cle).await;
            assert!(
                valeurs.iter().all(|v| v == defaut),
                "{table}.{colonne} : chaque ligne existante prend {defaut}, reçu {valeurs:?}"
            );
            assert_eq!(valeurs.len(), lignes_avant.len());
        }
    }
    assert_eq!(
        [ttc(f1).await, ttc(f2).await, ttc(brouillon).await],
        ttc_avant,
        "aucun total TTC ne change"
    );
    let inscrite: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM _sqlx_migrations WHERE version = ? AND success = 1",
    )
    .bind(VAT_DOCUMENTS_VERSION)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(inscrite, 1, "la migration est inscrite");
    assert_eq!(
        min_required().await,
        min_required_avant,
        "kesh_version_min_required inchangé (non breaking, aucun UPDATE)"
    );
}

// ---------------------------------------------------------------------------
// Story 116-3 (refs #223) — `20261227000002_lease_parties` : montée d'une base
// peuplée de baux, puis retour par le SQL de l'en-tête.
// ---------------------------------------------------------------------------

const LEASE_PARTIES_VERSION: i64 = 20261227000002;
const LEASE_PARTIES_LABEL: &str = "lease_parties";

/// La définition d'une table, index et contraintes compris.
async fn definition(pool: &MySqlPool, table: &str) -> String {
    let (_, sql): (String, String) =
        sqlx::query_as(sqlx::AssertSqlSafe(format!("SHOW CREATE TABLE `{table}`")))
            .fetch_one(pool)
            .await
            .unwrap();
    sql
}

/// Chaque fiche existante reste identique, sans personne, le logement de la famille non
/// coché et la solidarité non renseignée ; le SQL de retour, **lu dans l'en-tête de la
/// migration**, rend le schéma d'avant, lignes comprises, puis la migration repasse.
#[sqlx::test(migrations = false)]
async fn personnes_du_bail_montee_et_retour(pool: MySqlPool) {
    let n = common::migrations_before(LEASE_PARTIES_VERSION, LEASE_PARTIES_LABEL);
    apply_migrations_up_to(&pool, n).await.unwrap();
    let s = kesh_db::test_fixtures::seed_accounting_company(&pool)
        .await
        .unwrap();
    let contact = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name) VALUES (?, 'Personne', 'Jean Exemple')",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id();
    let immeuble = sqlx::query("INSERT INTO buildings (company_id, name) VALUES (?, 'Lac 4')")
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_id();
    for (libelle, active) in [("Appartement", true), ("Cave", false)] {
        let objet = sqlx::query("INSERT INTO building_units (building_id, label) VALUES (?, ?)")
            .bind(immeuble)
            .bind(libelle)
            .execute(&pool)
            .await
            .unwrap()
            .last_insert_id();
        let bail = sqlx::query(
            "INSERT INTO leases (company_id, contact_id, unit_id, start_date, remark, \
             rent_account_id, active) \
             SELECT ?, ?, ?, '2026-04-01', 'Clés remises', MIN(id), ? FROM accounts \
             WHERE company_id = ? AND account_type = 'Revenue'",
        )
        .bind(s.company_id)
        .bind(contact)
        .bind(objet)
        .bind(active)
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_id();
        sqlx::query(
            "INSERT INTO lease_amounts (lease_id, valid_from, rent_amount) \
             VALUES (?, '2026-04-01', 1500.00)",
        )
        .bind(bail)
        .execute(&pool)
        .await
        .unwrap();
    }
    let tables = application_tables(&pool).await;
    let colonnes = columns_of(&pool, "leases").await;
    let lignes = table_snapshot_on(&pool, "leases", &colonnes).await;
    assert_eq!(lignes.len(), 2, "montage : {lignes:?}");
    let schema = definition(&pool, "leases").await;

    apply_migrations_up_to(&pool, n + 1).await.unwrap();
    let mut attendues = tables.clone();
    attendues.push("lease_parties".into());
    attendues.sort();
    let mut montees = application_tables(&pool).await;
    montees.sort();
    assert_eq!(montees, attendues);
    assert_eq!(
        table_snapshot_on(&pool, "leases", &colonnes).await,
        lignes,
        "les fiches existantes ne changent pas"
    );
    let neuves: Vec<(bool, Option<bool>)> =
        sqlx::query_as("SELECT family_home, joint_liability FROM leases")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(neuves, [(false, None), (false, None)]);
    sqlx::query(
        "INSERT INTO lease_parties (lease_id, contact_id, role) \
         SELECT MIN(id), MIN(contact_id), 'tenant' FROM leases",
    )
    .execute(&pool)
    .await
    .expect("une personne se note sur une fiche d'avant");

    // Le retour, tel que l'en-tête l'écrit.
    let retour: String = include_str!("../migrations/20261227000002_lease_parties.sql")
        .lines()
        .filter_map(|l| l.strip_prefix("--   "))
        .collect::<Vec<_>>()
        .join("\n");
    let instructions: Vec<&str> = retour
        .split(';')
        .map(str::trim)
        .filter(|i| !i.is_empty())
        .collect();
    assert_eq!(instructions.len(), 3, "montage : {instructions:?}");
    for i in instructions {
        sqlx::query(sqlx::AssertSqlSafe(i))
            .execute(&pool)
            .await
            .unwrap_or_else(|e| panic!("retour « {i} » : {e}"));
    }
    assert_eq!(application_tables(&pool).await, tables);
    assert_eq!(definition(&pool, "leases").await, schema, "schéma d'avant");
    assert_eq!(table_snapshot_on(&pool, "leases", &colonnes).await, lignes);
    apply_migrations_up_to(&pool, n + 1)
        .await
        .expect("la migration repasse après le retour");
}

// ---------------------------------------------------------------------------
// Story 116-1 (refs #223) — `20270112000001_rent_early_settlement` : la contrainte
// qui borne la date de règlement d'une facture s'élargit pour les loyers.
// ---------------------------------------------------------------------------

const RENT_EARLY_SETTLEMENT_VERSION: i64 = 20270112000001;
const RENT_EARLY_SETTLEMENT_LABEL: &str = "rent_early_settlement";

/// Les clauses d'une table, sans leur ordre : une contrainte remplacée passe en dernier.
fn clauses(definition: &str) -> Vec<String> {
    let mut v: Vec<String> = definition
        .lines()
        .map(|l| l.trim().trim_end_matches(',').to_owned())
        .collect();
    v.sort();
    v
}

/// Montée d'une base peuplée, puis retour par le SQL de l'en-tête : les factures ne
/// changent pas ; un loyer s'écrit payé un mois d'avance et pas un jour de plus ; toute
/// autre facture garde le jour de tolérance ; le retour échoue sans rien changer tant
/// qu'un loyer est payé d'avance, puis rend le schéma d'avant.
#[sqlx::test(migrations = false)]
async fn reglement_anticipe_d_un_loyer_montee_et_retour(pool: MySqlPool) {
    let n = common::migrations_before(RENT_EARLY_SETTLEMENT_VERSION, RENT_EARLY_SETTLEMENT_LABEL);
    apply_migrations_up_to(&pool, n).await.unwrap();
    let s = kesh_db::test_fixtures::seed_accounting_company(&pool)
        .await
        .unwrap();
    let contact = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name) VALUES (?, 'Personne', 'Jean Exemple')",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id();
    let immeuble = sqlx::query("INSERT INTO buildings (company_id, name) VALUES (?, 'Lac 4')")
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_id();
    let objet = sqlx::query("INSERT INTO building_units (building_id, label) VALUES (?, 'Bureau')")
        .bind(immeuble)
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_id();
    let bail = sqlx::query(
        "INSERT INTO leases (company_id, contact_id, unit_id, start_date, rent_account_id) \
         SELECT ?, ?, ?, '2026-04-01', MIN(id) FROM accounts \
         WHERE company_id = ? AND account_type = 'Revenue'",
    )
    .bind(s.company_id)
    .bind(contact)
    .bind(objet)
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id();
    // Une facture ordinaire, un loyer et un décompte, tous datés du 1er janvier 2027. Annulés,
    // parce qu'une facture validée exigerait son écriture : la contrainte ne lit pas l'état.
    let mut ids = Vec::new();
    for lien in [None, Some("rent"), Some("statement")] {
        ids.push(
            sqlx::query(
                "INSERT INTO invoices (company_id, contact_id, status, date, total_amount, lease_id, \
                 lease_kind, lease_period_start, lease_period_end) \
                 VALUES (?, ?, 'cancelled', '2027-01-01', 1500, ?, ?, ?, ?)",
            )
            .bind(s.company_id)
            .bind(contact)
            .bind(lien.map(|_| bail))
            .bind(lien)
            .bind(lien.map(|_| "2027-01-01"))
            .bind(lien.map(|_| "2027-01-31"))
            .execute(&pool)
            .await
            .unwrap()
            .last_insert_id(),
        );
    }
    let [ordinaire, loyer, decompte] = ids[..] else {
        panic!("montage")
    };
    let payer = |id: u64, le: Option<&'static str>| {
        sqlx::query("UPDATE invoices SET paid_at = ? WHERE id = ?")
            .bind(le)
            .bind(id)
            .execute(&pool)
    };
    payer(ordinaire, Some("2026-12-31")).await.unwrap();
    payer(loyer, Some("2026-12-30"))
        .await
        .expect_err("avant la migration, un loyer n'a qu'un jour");
    let colonnes = columns_of(&pool, "invoices").await;
    let lignes = table_snapshot_on(&pool, "invoices", &colonnes).await;
    let schema = clauses(&definition(&pool, "invoices").await);

    apply_migrations_up_to(&pool, n + 1).await.unwrap();
    assert_eq!(
        table_snapshot_on(&pool, "invoices", &colonnes).await,
        lignes,
        "aucune facture ne change"
    );
    for (id, le, admis) in [
        (loyer, "2026-12-01", true),
        (loyer, "2026-11-30", false),
        (decompte, "2026-12-31", true),
        (decompte, "2026-12-30", false),
        (ordinaire, "2026-12-31", true),
        (ordinaire, "2026-12-30", false),
    ] {
        let rendu = payer(id, Some(le)).await;
        assert_eq!(
            rendu.is_ok(),
            admis,
            "facture {id} payée le {le} : {rendu:?}"
        );
        if let Err(e) = rendu {
            assert!(
                e.to_string().contains("chk_invoices_paid_at_after_date"),
                "le refus est celui de la contrainte : {e}"
            );
        }
    }

    // Le retour, tel que l'en-tête l'écrit.
    let retour: String = include_str!("../migrations/20270112000001_rent_early_settlement.sql")
        .lines()
        .filter_map(|l| l.strip_prefix("--   "))
        .collect::<Vec<_>>()
        .join("\n");
    let instructions: Vec<&str> = retour
        .split(';')
        .map(str::trim)
        .filter(|i| !i.is_empty())
        .collect();
    assert_eq!(instructions.len(), 2, "montage : {instructions:?}");
    let elargi = definition(&pool, "invoices").await;
    sqlx::query(sqlx::AssertSqlSafe(instructions[0]))
        .execute(&pool)
        .await
        .expect_err("un loyer payé le 1er décembre arrête le retour");
    assert_eq!(
        definition(&pool, "invoices").await,
        elargi,
        "rien n'a changé"
    );
    // Les règlements en cause annulés, il passe.
    payer(loyer, None).await.unwrap();
    payer(decompte, None).await.unwrap();
    for i in instructions {
        sqlx::query(sqlx::AssertSqlSafe(i))
            .execute(&pool)
            .await
            .unwrap_or_else(|e| panic!("retour « {i} » : {e}"));
    }
    assert_eq!(
        clauses(&definition(&pool, "invoices").await),
        schema,
        "schéma d'avant"
    );
    apply_migrations_up_to(&pool, n + 1)
        .await
        .expect("la migration repasse après le retour");
    assert_eq!(definition(&pool, "invoices").await, elargi);
}
