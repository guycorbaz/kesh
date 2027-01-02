-- SQUASH DU SCHÉMA DE TEST — Story 22-5 (#251). GÉNÉRÉ, NE PAS ÉDITER.
-- Régénérer : scripts/regen-test-schema.sh
-- Équivalent des 124 migrations de crates/kesh-db/migrations/,
-- rejouées en UN batch DDL par base éphémère de test.
--
-- Le garde-fou crates/kesh-db/tests/test_schema_guard.rs compare ce schéma
-- au vrai à chaque gate : une migration ajoutée sans régénération rougit.


/*!40101 SET @OLD_CHARACTER_SET_CLIENT=@@CHARACTER_SET_CLIENT */;
/*!40101 SET @OLD_CHARACTER_SET_RESULTS=@@CHARACTER_SET_RESULTS */;
/*!40101 SET @OLD_COLLATION_CONNECTION=@@COLLATION_CONNECTION */;
/*!50503 SET NAMES utf8mb4 */;
/*!40103 SET @OLD_TIME_ZONE=@@TIME_ZONE */;
/*!40103 SET TIME_ZONE='+00:00' */;
/*!40014 SET @OLD_UNIQUE_CHECKS=@@UNIQUE_CHECKS, UNIQUE_CHECKS=0 */;
/*!40014 SET @OLD_FOREIGN_KEY_CHECKS=@@FOREIGN_KEY_CHECKS, FOREIGN_KEY_CHECKS=0 */;
/*!40101 SET @OLD_SQL_MODE=@@SQL_MODE, SQL_MODE='NO_AUTO_VALUE_ON_ZERO' */;
/*!40111 SET @OLD_SQL_NOTES=@@SQL_NOTES, SQL_NOTES=0 */;
DROP TABLE IF EXISTS `_kesh_backup_schedule`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `_kesh_backup_schedule` (
  `id` tinyint(3) unsigned NOT NULL DEFAULT 1,
  `enabled` tinyint(1) NOT NULL DEFAULT 1,
  `interval_hours` int(11) NOT NULL DEFAULT 24,
  `retention_count` int(11) NOT NULL DEFAULT 7,
  `last_attempt_at` datetime(3) DEFAULT NULL,
  `last_success_at` datetime(3) DEFAULT NULL,
  `last_success_file` varchar(255) DEFAULT NULL,
  `last_success_bytes` bigint(20) DEFAULT NULL,
  `last_status` varchar(32) DEFAULT NULL,
  `last_files_not_included` int(11) DEFAULT NULL,
  `last_complete_file` varchar(255) DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  CONSTRAINT `chk_kesh_backup_schedule_single_row` CHECK (`id` = 1),
  CONSTRAINT `chk_kesh_backup_schedule_interval` CHECK (`interval_hours` in (6,12,24,168)),
  CONSTRAINT `chk_kesh_backup_schedule_retention` CHECK (`retention_count` between 1 and 60),
  CONSTRAINT `chk_kesh_backup_schedule_status` CHECK (`last_status` in ('ok','partial','failed','insufficient_space','disk_full'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `_kesh_exchange_rate_fetch`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `_kesh_exchange_rate_fetch` (
  `id` tinyint(3) unsigned NOT NULL DEFAULT 1,
  `triggered_by` enum('auto','manual') NOT NULL COMMENT 'auto = tâche ou connexion, manual = POST /exchange-rates/fetch',
  `last_run_at` datetime(3) NOT NULL COMMENT 'Fin de la dernière récupération (UTC)',
  `last_status` varchar(16) CHARACTER SET ascii COLLATE ascii_general_ci NOT NULL COMMENT 'ok, error ou not_published (le pire d''un tour)',
  `last_error` varchar(64) CHARACTER SET ascii COLLATE ascii_general_ci DEFAULT NULL COMMENT 'Code classé (timeout, connect, http_status:<n>, malformed…), jamais un texte libre',
  `last_kind` varchar(5) CHARACTER SET ascii COLLATE ascii_general_ci NOT NULL COMMENT 'Genre de l''unité en cause',
  `last_rate_date` date NOT NULL COMMENT 'Date de l''unité en cause (1er du mois ou jour demandé)',
  PRIMARY KEY (`id`),
  CONSTRAINT `chk_kesh_exchange_rate_fetch_single_row` CHECK (`id` = 1),
  CONSTRAINT `chk_kesh_exchange_rate_fetch_status` CHECK (cast(`last_status` as char charset binary) in ('ok','error','not_published')),
  CONSTRAINT `chk_kesh_exchange_rate_fetch_kind` CHECK (cast(`last_kind` as char charset binary) in ('month','day'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `_kesh_fetched_exchange_rates`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `_kesh_fetched_exchange_rates` (
  `source` varchar(12) CHARACTER SET ascii COLLATE ascii_general_ci NOT NULL COMMENT 'Source des cours (afc aujourd''hui ; format seul au schéma)',
  `currency` char(3) CHARACTER SET ascii COLLATE ascii_general_ci NOT NULL COMMENT 'Code ISO 4217, majuscules',
  `kind` varchar(5) CHARACTER SET ascii COLLATE ascii_general_ci NOT NULL COMMENT 'month = cours mensuel, day = cours journalier',
  `rate_date` date NOT NULL COMMENT '1er du mois (month) ou date demandée (day)',
  `rate_per_unit` decimal(20,10) NOT NULL COMMENT 'published_rate / published_unit, arrondi à 10 décimales',
  `published_unit` int(11) NOT NULL COMMENT 'Unité publiée (1, 100, 1000, 10000…)',
  `published_rate` decimal(19,6) NOT NULL COMMENT 'Cours publié pour l''unité',
  `source_date` date DEFAULT NULL COMMENT 'Date de publication lue (day), NULL pour month',
  `first_fetched_at` datetime(3) NOT NULL COMMENT 'Première obtention (UTC), jamais mise à jour',
  `fetched_at` datetime(3) NOT NULL COMMENT 'Dernière récupération qui a confirmé la ligne (UTC)',
  `value_changed_at` datetime(3) NOT NULL COMMENT 'Récupération qui a apporté la valeur actuelle (UTC)',
  PRIMARY KEY (`source`,`currency`,`kind`,`rate_date`),
  KEY `idx_kesh_fetched_exchange_rates_unit` (`source`,`kind`,`rate_date`),
  CONSTRAINT `chk_kesh_fetched_exchange_rates_source` CHECK (cast(`source` as char charset binary) regexp '^[a-z]{2,12}$'),
  CONSTRAINT `chk_kesh_fetched_exchange_rates_kind` CHECK (cast(`kind` as char charset binary) in ('month','day')),
  CONSTRAINT `chk_kesh_fetched_exchange_rates_month_day` CHECK (cast(`kind` as char charset binary) <> 'month' or dayofmonth(`rate_date`) = 1),
  CONSTRAINT `chk_kesh_fetched_exchange_rates_source_date` CHECK (cast(`kind` as char charset binary) = 'day' = (`source_date` is not null)),
  CONSTRAINT `chk_kesh_fetched_exchange_rates_rate` CHECK (`rate_per_unit` > 0),
  CONSTRAINT `chk_kesh_fetched_exchange_rates_unit` CHECK (`published_unit` > 0),
  CONSTRAINT `chk_kesh_fetched_exchange_rates_currency` CHECK (cast(`currency` as char charset binary) regexp '^[A-Z]{3}$')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `_kesh_installation_settings`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `_kesh_installation_settings` (
  `id` tinyint(3) unsigned NOT NULL DEFAULT 1,
  `session_idle_minutes` int(11) NOT NULL DEFAULT 60,
  `version` int(11) NOT NULL DEFAULT 1,
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `remember_device_enabled` tinyint(1) NOT NULL DEFAULT 1,
  `remember_device_days` int(11) NOT NULL DEFAULT 30,
  PRIMARY KEY (`id`),
  CONSTRAINT `chk_kesh_installation_settings_single_row` CHECK (`id` = 1),
  CONSTRAINT `chk_kesh_installation_settings_idle` CHECK (`session_idle_minutes` between 1 and 1440),
  CONSTRAINT `chk_kesh_installation_settings_remember_days` CHECK (`remember_device_days` between 1 and 30)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `_kesh_version`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `_kesh_version` (
  `id` tinyint(3) unsigned NOT NULL DEFAULT 1,
  `kesh_version_min_required` varchar(40) NOT NULL,
  `kesh_version_last_applied` varchar(40) NOT NULL,
  `applied_at` datetime NOT NULL DEFAULT current_timestamp(),
  `last_boot_at` datetime DEFAULT NULL,
  PRIMARY KEY (`id`),
  CONSTRAINT `chk_kesh_version_single_row` CHECK (`id` = 1)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `accounts`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `accounts` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `number` varchar(10) NOT NULL,
  `name` varchar(255) NOT NULL,
  `account_type` varchar(20) NOT NULL COMMENT 'Asset|Liability|Revenue|Expense',
  `parent_id` bigint(20) DEFAULT NULL,
  `active` tinyint(1) NOT NULL DEFAULT 1,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `role` varchar(32) DEFAULT NULL COMMENT 'Rôle métier explicite (Story 14-3a) — NULL = aucun',
  `postable` tinyint(1) NOT NULL DEFAULT 1 COMMENT 'FALSE = compte titre/regroupement ou compte de résultat calculé',
  `singleton_role` varchar(32) GENERATED ALWAYS AS (case when `active` <> 0 and `role` in ('Receivable','DefaultRevenue','Payable','VatRecoverable','VatPayable','VatSettlement','RetainedEarnings','CurrentYearResult') then `role` else NULL end) VIRTUAL,
  `currency` char(3) CHARACTER SET ascii COLLATE ascii_general_ci DEFAULT NULL COMMENT 'Code ISO 4217 de la devise du compte, NULL = devise principale (CHF)',
  `fx_gain_account_id` bigint(20) DEFAULT NULL COMMENT 'Compte de gains de change propre (accounts.id, sans FK), NULL = réglage de la société',
  `fx_loss_account_id` bigint(20) DEFAULT NULL COMMENT 'Compte de pertes de change propre (accounts.id, sans FK), NULL = réglage de la société',
  `mirror_account_id` bigint(20) DEFAULT NULL COMMENT 'Compte miroir de présentation (accounts.id, sans FK), NULL = aucun',
  `default_vat_code_id` bigint(20) DEFAULT NULL COMMENT 'Code TVA proposé à la saisie (vat_codes.id), NULL = aucun',
  `frozen_full_through` date DEFAULT NULL COMMENT 'Gel complet du compte jusqu''à cette date (incluse), NULL = aucun',
  `frozen_amounts_through` date DEFAULT NULL COMMENT 'Gel des montants du compte jusqu''à cette date (incluse), NULL = aucun',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_accounts_company_number` (`company_id`,`number`),
  UNIQUE KEY `uq_accounts_company_singleton_role` (`company_id`,`singleton_role`),
  KEY `fk_accounts_parent` (`parent_id`),
  KEY `idx_accounts_fx_gain` (`company_id`,`fx_gain_account_id`),
  KEY `idx_accounts_fx_loss` (`company_id`,`fx_loss_account_id`),
  KEY `idx_accounts_mirror` (`company_id`,`mirror_account_id`),
  KEY `fk_accounts_default_vat_code` (`default_vat_code_id`),
  CONSTRAINT `fk_accounts_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_accounts_default_vat_code` FOREIGN KEY (`default_vat_code_id`) REFERENCES `vat_codes` (`id`),
  CONSTRAINT `fk_accounts_parent` FOREIGN KEY (`parent_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `chk_accounts_type` CHECK (cast(`account_type` as char charset binary) in (cast('Asset' as char charset binary),cast('Liability' as char charset binary),cast('Revenue' as char charset binary),cast('Expense' as char charset binary))),
  CONSTRAINT `chk_accounts_number_nonempty` CHECK (char_length(trim(`number`)) > 0),
  CONSTRAINT `chk_accounts_name_nonempty` CHECK (char_length(trim(`name`)) > 0),
  CONSTRAINT `chk_accounts_currency_format` CHECK (`currency` is null or cast(`currency` as char charset binary) regexp '^[A-Z]{3}$'),
  CONSTRAINT `chk_accounts_currency_not_base` CHECK (`currency` is null or cast(`currency` as char charset binary) <> cast('CHF' as char charset binary)),
  CONSTRAINT `chk_accounts_fx_own_pair` CHECK (`fx_gain_account_id` is null = (`fx_loss_account_id` is null)),
  CONSTRAINT `chk_accounts_fx_own_foreign` CHECK (`fx_gain_account_id` is null or `currency` is not null),
  CONSTRAINT `chk_accounts_role` CHECK (`role` is null or cast(`role` as char charset binary) in (cast('Receivable' as char charset binary),cast('DefaultRevenue' as char charset binary),cast('Payable' as char charset binary),cast('VatRecoverable' as char charset binary),cast('VatPayable' as char charset binary),cast('VatSettlement' as char charset binary),cast('EquityCapital' as char charset binary),cast('EquityOther' as char charset binary),cast('RetainedEarnings' as char charset binary),cast('CurrentYearResult' as char charset binary),cast('VatPayableDeferred' as char charset binary),cast('VatRecoverableDeferred' as char charset binary),cast('ForeignVatPayable' as char charset binary),cast('ForeignVatRecoverable' as char charset binary)))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `api_keys`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `api_keys` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `created_by_user_id` bigint(20) NOT NULL COMMENT 'Créateur de la clé — le PAT authentifie en son nom (DC2)',
  `name` varchar(255) NOT NULL COMMENT 'Libellé human-readable de l''intégration',
  `key_hash` char(64) NOT NULL COMMENT 'SHA-256(token) hex — jamais le secret en clair (DC1)',
  `scope` varchar(16) NOT NULL COMMENT 'read | read-write (DC3)',
  `expires_at` datetime(3) DEFAULT NULL COMMENT 'Expiration optionnelle ; NULL = permanente jusqu''à révocation',
  `last_used_at` datetime(3) DEFAULT NULL COMMENT 'Best-effort, mis à jour au lookup auth (eventual consistency)',
  `revoked_at` datetime(3) DEFAULT NULL COMMENT 'Soft-delete — révocation immédiate (find_active exclut)',
  `version` int(11) NOT NULL DEFAULT 1 COMMENT 'Optimistic lock pour la révocation',
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_api_keys_key_hash` (`key_hash`),
  KEY `fk_api_keys_created_by` (`created_by_user_id`),
  KEY `idx_api_keys_company` (`company_id`),
  KEY `idx_api_keys_created` (`created_at` DESC),
  CONSTRAINT `fk_api_keys_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_api_keys_created_by` FOREIGN KEY (`created_by_user_id`) REFERENCES `users` (`id`),
  CONSTRAINT `chk_api_keys_name_nonempty` CHECK (char_length(trim(`name`)) > 0),
  CONSTRAINT `chk_api_keys_scope` CHECK (`scope` in ('read','read-write'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `audit_log`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `audit_log` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `user_id` bigint(20) NOT NULL,
  `action` varchar(64) NOT NULL COMMENT 'ex: journal_entry.updated, journal_entry.deleted',
  `entity_type` varchar(32) NOT NULL COMMENT 'ex: journal_entry',
  `entity_id` bigint(20) NOT NULL COMMENT 'Pointeur logique (PAS une FK) — survit aux DELETE',
  `details_json` longtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin DEFAULT NULL COMMENT 'Snapshot before/after ou autre contexte' CHECK (json_valid(`details_json`)),
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `actor_type` enum('user','api_key') NOT NULL DEFAULT 'user' COMMENT 'Story 17-2a — user (UI/JWT) ou api_key (PAT)',
  `actor_api_key_id` bigint(20) DEFAULT NULL COMMENT 'Story 17-2a — id clé API si actor_type=api_key (pointeur logique, pas de FK)',
  `actor_label` varchar(64) NOT NULL DEFAULT '' COMMENT 'Story 25-1a — nom de l''acteur AU MOMENT de l''écriture (instantané, pas une jointure). Survit au remplacement de users par un import de sauvegarde.',
  `company_id` bigint(20) DEFAULT NULL COMMENT 'Story 25-1c-zero — société de l''acteur AU MOMENT de l''écriture. Pointeur logique, sans FK (companies est remplacée au restore). NULL = société indéterminable, état permanent.',
  PRIMARY KEY (`id`),
  KEY `idx_audit_log_entity` (`entity_type`,`entity_id`),
  KEY `idx_audit_log_user_date` (`user_id`,`created_at` DESC),
  KEY `idx_audit_log_company_date` (`company_id`,`created_at`),
  CONSTRAINT `chk_audit_log_action_nonempty` CHECK (char_length(trim(`action`)) > 0),
  CONSTRAINT `chk_audit_log_entity_type_nonempty` CHECK (char_length(trim(`entity_type`)) > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `bank_accounts`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `bank_accounts` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `bank_name` varchar(255) NOT NULL,
  `iban` varchar(34) DEFAULT NULL COMMENT 'IBAN normalisé sans espaces ; NULL pour un compte sans IBAN (carte de crédit)',
  `qr_iban` varchar(34) DEFAULT NULL COMMENT 'QR-IBAN optionnel (QR-IID 30000-31999)',
  `journal_account_id` bigint(20) DEFAULT NULL,
  `is_primary` tinyint(1) NOT NULL DEFAULT 0,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `archived` tinyint(1) NOT NULL DEFAULT 0,
  `description` varchar(60) DEFAULT NULL,
  `closed_on` date DEFAULT NULL,
  `account_kind` varchar(20) NOT NULL DEFAULT 'bank' COMMENT 'Type du compte : bank (IBAN obligatoire) ou credit_card (sans IBAN)',
  `card_last4` char(4) DEFAULT NULL COMMENT 'Quatre derniers chiffres d''une carte ; le numéro complet n''est jamais gardé',
  `provider` varchar(16) DEFAULT NULL COMMENT 'Prestataire dont ce compte est le solde dans une devise : paypal (wise, stripe réservés) ; NULL = compte bancaire ordinaire',
  `provider_account` varchar(120) DEFAULT NULL COMMENT 'Libellé du compte du prestataire (p. ex. « PayPal www ») ; un compte bancaire par devise et par libellé',
  `fee_account_id` bigint(20) DEFAULT NULL COMMENT 'Compte de charge des frais du prestataire ; NULL = frais à examiner',
  `payout_bank_account_id` bigint(20) DEFAULT NULL COMMENT 'Compte Stripe : compte bancaire où Stripe verse (même devise) ; NULL = versements à examiner',
  PRIMARY KEY (`id`),
  KEY `fk_bank_accounts_company` (`company_id`),
  KEY `idx_bank_accounts_journal_account` (`journal_account_id`),
  KEY `fk_bank_accounts_fee_account` (`fee_account_id`),
  KEY `fk_bank_accounts_payout_bank_account` (`payout_bank_account_id`),
  CONSTRAINT `fk_bank_accounts_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_bank_accounts_fee_account` FOREIGN KEY (`fee_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_bank_accounts_payout_bank_account` FOREIGN KEY (`payout_bank_account_id`) REFERENCES `bank_accounts` (`id`),
  CONSTRAINT `chk_bank_accounts_bank_name_nonempty` CHECK (char_length(trim(`bank_name`)) > 0),
  CONSTRAINT `chk_bank_accounts_iban_nonempty` CHECK (char_length(trim(`iban`)) > 0),
  CONSTRAINT `chk_bank_accounts_closed_not_primary` CHECK (`closed_on` is null or `is_primary` = 0),
  CONSTRAINT `chk_bank_accounts_account_kind` CHECK (cast(`account_kind` as char charset binary) in ('bank','credit_card')),
  CONSTRAINT `chk_bank_accounts_card_shape` CHECK (`account_kind` <> 'credit_card' or `iban` is null and `qr_iban` is null and `is_primary` = 0),
  CONSTRAINT `chk_bank_accounts_card_last4` CHECK (`card_last4` is null or `account_kind` = 'credit_card' and `card_last4` regexp '^[0-9]{4}$'),
  CONSTRAINT `chk_bank_accounts_provider` CHECK (`provider` is null and `provider_account` is null and `fee_account_id` is null or `provider` is not null and `provider_account` is not null and cast(`provider` as char charset binary) in ('paypal','wise','stripe') and `account_kind` = 'bank' and `is_primary` = 0 and char_length(trim(`provider_account`)) > 0),
  CONSTRAINT `chk_bank_accounts_bank_has_iban` CHECK (`account_kind` <> 'bank' or `iban` is not null or `provider` is not null),
  CONSTRAINT `chk_bank_accounts_payout_stripe` CHECK (`payout_bank_account_id` is null or `provider` is not null and cast(`provider` as char charset binary) = 'stripe')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `bank_imports`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `bank_imports` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `bank_account_id` bigint(20) NOT NULL,
  `filename` varchar(255) NOT NULL,
  `file_hash` char(64) NOT NULL,
  `source_format` varchar(32) NOT NULL,
  `statement_id` varchar(255) DEFAULT NULL,
  `period_from` date NOT NULL,
  `period_to` date NOT NULL,
  `opening_balance` decimal(18,2) DEFAULT NULL,
  `closing_balance` decimal(18,2) DEFAULT NULL,
  `transaction_count` int(11) NOT NULL DEFAULT 0,
  `imported_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `imported_by_user_id` bigint(20) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `fk_bank_imports_bank_account` (`bank_account_id`),
  KEY `fk_bank_imports_user` (`imported_by_user_id`),
  KEY `idx_bank_imports_company_account_imported` (`company_id`,`bank_account_id`,`imported_at`),
  KEY `idx_bank_imports_company_hash` (`company_id`,`file_hash`),
  CONSTRAINT `fk_bank_imports_bank_account` FOREIGN KEY (`bank_account_id`) REFERENCES `bank_accounts` (`id`),
  CONSTRAINT `fk_bank_imports_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_bank_imports_user` FOREIGN KEY (`imported_by_user_id`) REFERENCES `users` (`id`),
  CONSTRAINT `chk_bank_imports_period` CHECK (`period_to` >= `period_from`),
  CONSTRAINT `chk_bank_imports_tx_count` CHECK (`transaction_count` >= 0),
  CONSTRAINT `chk_bank_imports_hash_len` CHECK (char_length(`file_hash`) = 64)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `bank_profiles`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `bank_profiles` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `bank_name` varchar(100) NOT NULL,
  `filename_pattern` varchar(200) DEFAULT NULL,
  `column_mapping` longtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL CHECK (json_valid(`column_mapping`)),
  `date_format` varchar(50) NOT NULL,
  `decimal_separator` char(1) NOT NULL,
  `field_separator` char(1) NOT NULL,
  `encoding` varchar(20) DEFAULT NULL,
  `header_row_count` tinyint(3) unsigned NOT NULL DEFAULT 1,
  `debit_sign` varchar(10) NOT NULL DEFAULT 'positive' COMMENT 'Colonne Débit en mode séparé. positive = sans signe, Kesh inverse. negative = déjà négatif, Kesh garde',
  `created_at` datetime(6) NOT NULL DEFAULT current_timestamp(6),
  `updated_at` datetime(6) NOT NULL DEFAULT current_timestamp(6) ON UPDATE current_timestamp(6),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_bank_profiles_company_name` (`company_id`,`bank_name`),
  KEY `idx_bank_profiles_company` (`company_id`),
  KEY `idx_bank_profiles_company_pattern` (`company_id`,`filename_pattern`),
  CONSTRAINT `fk_bank_profiles_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`) ON DELETE CASCADE,
  CONSTRAINT `chk_bank_profiles_field_separator` CHECK (`field_separator` in (',',';','	')),
  CONSTRAINT `chk_bank_profiles_decimal_separator` CHECK (`decimal_separator` in ('.',',')),
  CONSTRAINT `chk_bank_profiles_separators_distinct` CHECK (`field_separator` <> `decimal_separator`),
  CONSTRAINT `chk_bank_profiles_bank_name_len` CHECK (char_length(`bank_name`) between 1 and 100),
  CONSTRAINT `chk_bank_profiles_column_mapping_valid` CHECK (json_valid(`column_mapping`)),
  CONSTRAINT `chk_bank_profiles_date_format_len` CHECK (char_length(`date_format`) between 1 and 50),
  CONSTRAINT `chk_bank_profiles_filename_pattern_len` CHECK (`filename_pattern` is null or char_length(`filename_pattern`) between 1 and 200),
  CONSTRAINT `chk_bank_profiles_debit_sign` CHECK (`debit_sign` in ('positive','negative')),
  CONSTRAINT `chk_bank_profiles_header_row_count` CHECK (`header_row_count` <= 20)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `bank_transactions`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `bank_transactions` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `import_id` bigint(20) NOT NULL,
  `bank_account_id` bigint(20) NOT NULL,
  `booking_date` date NOT NULL,
  `value_date` date DEFAULT NULL,
  `amount` decimal(18,2) NOT NULL,
  `currency` char(3) NOT NULL,
  `reference` varchar(255) DEFAULT NULL,
  `details` text NOT NULL,
  `end_to_end_id` varchar(255) DEFAULT NULL,
  `transaction_id` varchar(255) DEFAULT NULL,
  `counterparty_iban` varchar(34) DEFAULT NULL,
  `counterparty_name` varchar(255) DEFAULT NULL,
  `status` varchar(16) NOT NULL DEFAULT 'pending',
  `matched_entry_id` bigint(20) DEFAULT NULL,
  `auto_match_rejected_at` datetime(3) DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `provider_type` varchar(64) DEFAULT NULL COMMENT 'Type de la transaction chez le prestataire (Type PayPal) ; NULL pour un import bancaire',
  `counterparty_email` varchar(254) DEFAULT NULL COMMENT 'Adresse électronique de la contrepartie (import d''un prestataire)',
  PRIMARY KEY (`id`),
  KEY `fk_bank_transactions_matched_entry` (`matched_entry_id`),
  KEY `idx_bank_transactions_company_account_date` (`company_id`,`bank_account_id`,`booking_date`),
  KEY `idx_bank_transactions_import` (`import_id`),
  KEY `idx_bank_transactions_pending` (`company_id`,`bank_account_id`,`status`,`booking_date`),
  KEY `idx_bank_transactions_account_txid` (`bank_account_id`,`transaction_id`),
  CONSTRAINT `fk_bank_transactions_bank_account` FOREIGN KEY (`bank_account_id`) REFERENCES `bank_accounts` (`id`),
  CONSTRAINT `fk_bank_transactions_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_bank_transactions_import` FOREIGN KEY (`import_id`) REFERENCES `bank_imports` (`id`) ON DELETE CASCADE,
  CONSTRAINT `fk_bank_transactions_matched_entry` FOREIGN KEY (`matched_entry_id`) REFERENCES `journal_entries` (`id`) ON DELETE SET NULL,
  CONSTRAINT `chk_bank_transactions_status` CHECK (`status` in ('pending','reconciled')),
  CONSTRAINT `chk_bank_transactions_currency_iso4217` CHECK (char_length(`currency`) = 3)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `building_units`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `building_units` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `building_id` bigint(20) NOT NULL,
  `label` varchar(150) NOT NULL,
  `unit_usage` varchar(16) NOT NULL DEFAULT 'dwelling',
  `description` varchar(500) DEFAULT NULL,
  `floor_area` decimal(9,2) DEFAULT NULL,
  `volume` decimal(10,2) DEFAULT NULL,
  `active` tinyint(1) NOT NULL DEFAULT 1,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_building_units_building_label` (`building_id`,`label`),
  CONSTRAINT `fk_building_units_building` FOREIGN KEY (`building_id`) REFERENCES `buildings` (`id`),
  CONSTRAINT `chk_building_units_label_not_empty` CHECK (char_length(trim(`label`)) > 0),
  CONSTRAINT `chk_building_units_usage` CHECK (cast(`unit_usage` as char charset binary) in ('dwelling','commercial','annex','other')),
  CONSTRAINT `chk_building_units_floor_area` CHECK (`floor_area` is null or `floor_area` > 0),
  CONSTRAINT `chk_building_units_volume` CHECK (`volume` is null or `volume` > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `buildings`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `buildings` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `name` varchar(150) NOT NULL,
  `address` varchar(500) DEFAULT NULL,
  `active` tinyint(1) NOT NULL DEFAULT 1,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_buildings_company_name` (`company_id`,`name`),
  CONSTRAINT `fk_buildings_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `chk_buildings_name_not_empty` CHECK (char_length(trim(`name`)) > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `companies`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `companies` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `name` varchar(255) NOT NULL,
  `address` text NOT NULL,
  `ide_number` varchar(15) DEFAULT NULL COMMENT 'Format: CHExxxxxxxxx (normalisé, sans séparateurs)',
  `org_type` varchar(20) NOT NULL COMMENT 'Independant|Association|Pme (ASCII par design, pas d''accent)',
  `accounting_language` char(2) NOT NULL COMMENT 'FR|DE|IT|EN — langue des libellés comptables',
  `instance_language` char(2) NOT NULL COMMENT 'FR|DE|IT|EN — langue de l''interface',
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `country` char(2) NOT NULL DEFAULT 'CH',
  `is_stub` tinyint(1) NOT NULL DEFAULT 0,
  `address_street` varchar(70) NOT NULL DEFAULT '',
  `address_building` varchar(16) NOT NULL DEFAULT '',
  `address_postal_code` varchar(16) NOT NULL DEFAULT '',
  `address_city` varchar(35) NOT NULL DEFAULT '',
  `address_country` char(2) NOT NULL DEFAULT 'CH',
  `first_name` varchar(70) DEFAULT NULL,
  `last_name` varchar(70) DEFAULT NULL,
  `email` varchar(320) DEFAULT NULL,
  `phone` varchar(50) DEFAULT NULL,
  `website` varchar(255) DEFAULT NULL,
  `books_locked_through` date DEFAULT NULL COMMENT 'Story 24-4c (#380) : borne INCLUSIVE du verrou de période. NULL = aucun verrou. Aucune écriture ne peut être créée avec une entry_date <= cette date.',
  `multi_currency_enabled` tinyint(1) NOT NULL DEFAULT 0 COMMENT 'Mode multi-devises de la société, irréversible une fois activé',
  `fx_gain_account_id` bigint(20) DEFAULT NULL COMMENT 'Compte des gains de change (accounts.id, sans FK : intégrité par le dépôt)',
  `fx_loss_account_id` bigint(20) DEFAULT NULL COMMENT 'Compte des pertes de change (accounts.id, sans FK : intégrité par le dépôt)',
  `fx_transit_account_id` bigint(20) DEFAULT NULL COMMENT 'Compte de conversion entre devises, de bilan, en CHF (accounts.id, sans FK)',
  `manages_leases` tinyint(1) NOT NULL DEFAULT 0 COMMENT 'Affiche le groupe « Loyers et baux » du menu ; ne garde ni page ni route',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_companies_ide_number` (`ide_number`),
  CONSTRAINT `chk_companies_org_type` CHECK (cast(`org_type` as char charset binary) in (cast('Independant' as char charset binary),cast('Association' as char charset binary),cast('Pme' as char charset binary))),
  CONSTRAINT `chk_companies_accounting_language` CHECK (cast(`accounting_language` as char charset binary) in (cast('FR' as char charset binary),cast('DE' as char charset binary),cast('IT' as char charset binary),cast('EN' as char charset binary))),
  CONSTRAINT `chk_companies_instance_language` CHECK (cast(`instance_language` as char charset binary) in (cast('FR' as char charset binary),cast('DE' as char charset binary),cast('IT' as char charset binary),cast('EN' as char charset binary))),
  CONSTRAINT `chk_companies_name_nonempty` CHECK (char_length(trim(`name`)) > 0),
  CONSTRAINT `chk_companies_address_nonempty` CHECK (char_length(trim(`address`)) > 0),
  CONSTRAINT `chk_companies_ide_format` CHECK (`ide_number` is null or `ide_number` regexp '^CHE[0-9]{9}$'),
  CONSTRAINT `chk_companies_country` CHECK (`country` regexp '^[A-Z]{2}$')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `company_dunning_settings`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `company_dunning_settings` (
  `company_id` bigint(20) NOT NULL,
  `grace_period_days` int(11) NOT NULL DEFAULT 5,
  `seeded_at` datetime(3) DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `fee_income_account_id` bigint(20) DEFAULT NULL,
  PRIMARY KEY (`company_id`),
  KEY `fk_cds_fee_income_account` (`fee_income_account_id`),
  CONSTRAINT `fk_cds_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_cds_fee_income_account` FOREIGN KEY (`fee_income_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `chk_cds_grace_nonneg` CHECK (`grace_period_days` >= 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `company_invoice_settings`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `company_invoice_settings` (
  `company_id` bigint(20) NOT NULL,
  `invoice_number_format` varchar(64) NOT NULL DEFAULT 'F-{YEAR}-{SEQ:04}',
  `default_receivable_account_id` bigint(20) DEFAULT NULL,
  `default_revenue_account_id` bigint(20) DEFAULT NULL,
  `default_sales_journal` varchar(10) NOT NULL DEFAULT 'Ventes',
  `journal_entry_description_template` varchar(128) NOT NULL DEFAULT '{YEAR}-{INVOICE_NUMBER}',
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `default_vat_payable_account_id` bigint(20) DEFAULT NULL,
  `default_vat_recoverable_account_id` bigint(20) DEFAULT NULL,
  `default_vat_decompte_account_id` bigint(20) DEFAULT NULL,
  `credit_note_number_format` varchar(64) NOT NULL DEFAULT 'AV-{YEAR}-{SEQ:04}',
  `default_payable_account_id` bigint(20) DEFAULT NULL,
  `default_rounding_account_id` bigint(20) DEFAULT NULL,
  `round_to_5_centimes` tinyint(1) NOT NULL DEFAULT 1,
  `minimum_invoice_amount` decimal(19,4) DEFAULT NULL,
  `default_discount_account_id` bigint(20) DEFAULT NULL,
  `default_bank_fees_account_id` bigint(20) DEFAULT NULL,
  `default_bad_debt_account_id` bigint(20) DEFAULT NULL,
  `supplier_internal_number_format` varchar(64) NOT NULL DEFAULT 'FF-{YEAR}-{SEQ:03}',
  `group_settlement_max_difference` decimal(19,4) NOT NULL DEFAULT 5.0000 COMMENT 'Plafond de l''écart admis dans un règlement groupé (0 à 100)',
  `difference_rounding_threshold` decimal(19,4) NOT NULL DEFAULT 0.0500 COMMENT 'Seuil du compte d''arrondi (0 à 1) : jusqu''à ce montant, l''écran propose le compte de différences d''arrondi pour l''écart d''un règlement ; jamais lu par le serveur',
  `default_product_price_type` varchar(8) NOT NULL DEFAULT 'net' COMMENT 'Type de prix par défaut des articles neufs : net, gross',
  `price_display` varchar(8) NOT NULL DEFAULT 'net' COMMENT 'Affichage des prix HT ou TTC (story 8.3 de l''Epic 88)',
  PRIMARY KEY (`company_id`),
  KEY `fk_cis_receivable` (`default_receivable_account_id`),
  KEY `fk_cis_revenue` (`default_revenue_account_id`),
  KEY `idx_company_invoice_settings_created_at` (`created_at`),
  KEY `fk_cis_vat_payable` (`default_vat_payable_account_id`),
  KEY `fk_cis_vat_recoverable` (`default_vat_recoverable_account_id`),
  KEY `fk_cis_vat_decompte` (`default_vat_decompte_account_id`),
  KEY `fk_cis_payable_account` (`default_payable_account_id`),
  KEY `fk_cis_rounding` (`default_rounding_account_id`),
  KEY `fk_cis_discount` (`default_discount_account_id`),
  KEY `fk_cis_bank_fees` (`default_bank_fees_account_id`),
  KEY `fk_cis_bad_debt` (`default_bad_debt_account_id`),
  CONSTRAINT `fk_cis_bad_debt` FOREIGN KEY (`default_bad_debt_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_cis_bank_fees` FOREIGN KEY (`default_bank_fees_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_cis_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_cis_discount` FOREIGN KEY (`default_discount_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_cis_payable_account` FOREIGN KEY (`default_payable_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_cis_receivable` FOREIGN KEY (`default_receivable_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_cis_revenue` FOREIGN KEY (`default_revenue_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_cis_rounding` FOREIGN KEY (`default_rounding_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_cis_vat_decompte` FOREIGN KEY (`default_vat_decompte_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_cis_vat_payable` FOREIGN KEY (`default_vat_payable_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_cis_vat_recoverable` FOREIGN KEY (`default_vat_recoverable_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `chk_cis_journal` CHECK (cast(`default_sales_journal` as char charset binary) in (cast('Achats' as char charset binary),cast('Ventes' as char charset binary),cast('Banque' as char charset binary),cast('Caisse' as char charset binary),cast('OD' as char charset binary))),
  CONSTRAINT `chk_cis_format_nonempty` CHECK (char_length(trim(`invoice_number_format`)) > 0),
  CONSTRAINT `chk_cis_je_template_nonempty` CHECK (char_length(trim(`journal_entry_description_template`)) > 0),
  CONSTRAINT `chk_cis_cn_format_nonempty` CHECK (char_length(trim(`credit_note_number_format`)) > 0),
  CONSTRAINT `chk_cis_supplier_format_nonempty` CHECK (char_length(trim(`supplier_internal_number_format`)) > 0),
  CONSTRAINT `chk_company_invoice_settings_group_max` CHECK (`group_settlement_max_difference` >= 0 and `group_settlement_max_difference` <= 100),
  CONSTRAINT `chk_company_invoice_settings_rounding_threshold` CHECK (`difference_rounding_threshold` >= 0 and `difference_rounding_threshold` <= 1),
  CONSTRAINT `chk_cis_default_product_price_type` CHECK (cast(`default_product_price_type` as char charset binary) in (cast('net' as char charset binary),cast('gross' as char charset binary))),
  CONSTRAINT `chk_cis_price_display` CHECK (cast(`price_display` as char charset binary) in (cast('net' as char charset binary),cast('gross' as char charset binary)))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `contact_persons`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `contact_persons` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `contact_id` bigint(20) NOT NULL,
  `first_name` varchar(70) NOT NULL,
  `last_name` varchar(70) NOT NULL,
  `role` varchar(100) DEFAULT NULL,
  `email` varchar(320) DEFAULT NULL,
  `phone` varchar(50) DEFAULT NULL,
  `active` tinyint(1) NOT NULL DEFAULT 1,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  KEY `fk_contact_persons_company` (`company_id`),
  KEY `idx_contact_persons_contact` (`contact_id`,`active`),
  CONSTRAINT `fk_contact_persons_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`) ON DELETE CASCADE,
  CONSTRAINT `fk_contact_persons_contact` FOREIGN KEY (`contact_id`) REFERENCES `contacts` (`id`) ON DELETE CASCADE,
  CONSTRAINT `chk_contact_persons_names` CHECK (char_length(trim(`first_name`)) > 0 and char_length(trim(`last_name`)) > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `contacts`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `contacts` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `contact_type` varchar(20) NOT NULL,
  `name` varchar(255) NOT NULL,
  `is_client` tinyint(1) NOT NULL DEFAULT 0,
  `is_supplier` tinyint(1) NOT NULL DEFAULT 0,
  `address` varchar(500) DEFAULT NULL,
  `email` varchar(320) DEFAULT NULL,
  `phone` varchar(50) DEFAULT NULL,
  `ide_number` varchar(12) DEFAULT NULL,
  `default_payment_terms` varchar(100) DEFAULT NULL,
  `active` tinyint(1) NOT NULL DEFAULT 1,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `country` char(2) NOT NULL DEFAULT 'CH',
  `address_street` varchar(70) DEFAULT NULL,
  `address_building` varchar(16) DEFAULT NULL,
  `address_postal_code` varchar(16) DEFAULT NULL,
  `address_city` varchar(35) DEFAULT NULL,
  `address_country` char(2) DEFAULT NULL,
  `first_name` varchar(70) DEFAULT NULL,
  `last_name` varchar(70) DEFAULT NULL,
  `language` char(2) DEFAULT NULL,
  `salutation` varchar(10) NOT NULL DEFAULT 'Neutre',
  `default_payment_terms_days` int(11) DEFAULT NULL,
  `client_number` varchar(50) DEFAULT NULL COMMENT 'Numéro de client attribué par l''émetteur (Story 16-3b) — NULL = non renseigné',
  `client_number_canonical` varchar(50) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin DEFAULT NULL COMMENT 'Forme canonique de client_number (kesh_core::text::canonical_key, Story 22-1) — colonne de comparaison, jamais affichée',
  `client_number_uniq` varchar(50) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin GENERATED ALWAYS AS (case when `active` then `client_number_canonical` else NULL end) VIRTUAL,
  `vat_number` varchar(32) DEFAULT NULL COMMENT 'Numéro TVA du contact (autre pays, ou TVA suisse en entier)',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_contacts_company_ide` (`company_id`,`ide_number`),
  UNIQUE KEY `uq_contacts_company_client_number` (`company_id`,`client_number_uniq`),
  KEY `idx_contacts_company_active` (`company_id`,`active`),
  KEY `idx_contacts_company_name` (`company_id`,`name`),
  FULLTEXT KEY `ft_contacts_name` (`name`),
  CONSTRAINT `fk_contacts_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `chk_contacts_name_not_empty` CHECK (char_length(trim(`name`)) > 0),
  CONSTRAINT `chk_contacts_type` CHECK (cast(`contact_type` as char charset binary) in (cast('Personne' as char charset binary),cast('Entreprise' as char charset binary))),
  CONSTRAINT `chk_contacts_country` CHECK (`country` regexp '^[A-Z]{2}$'),
  CONSTRAINT `chk_contacts_language` CHECK (`language` is null or cast(`language` as char charset binary) in (cast('FR' as char charset binary),cast('DE' as char charset binary),cast('IT' as char charset binary),cast('EN' as char charset binary))),
  CONSTRAINT `chk_contacts_salutation` CHECK (`salutation` in ('Monsieur','Madame','Neutre')),
  CONSTRAINT `chk_contacts_payment_terms_days` CHECK (`default_payment_terms_days` is null or `default_payment_terms_days` >= 0 and `default_payment_terms_days` <= 365)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `credit_note_lines`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `credit_note_lines` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `credit_note_id` bigint(20) NOT NULL,
  `position` int(11) NOT NULL,
  `description` varchar(1000) NOT NULL,
  `quantity` decimal(19,4) NOT NULL,
  `unit_price` decimal(19,4) NOT NULL,
  `vat_rate` decimal(5,2) NOT NULL,
  `line_total` decimal(19,4) NOT NULL,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `revenue_account_id` bigint(20) DEFAULT NULL,
  `line_type` varchar(16) NOT NULL DEFAULT 'priced',
  `vat_code_id` bigint(20) DEFAULT NULL COMMENT 'Code TVA hérité de la ligne de facture diminuée',
  `price_type` varchar(8) NOT NULL DEFAULT 'net' COMMENT 'Type du prix hérité : net (HT), gross (TTC)',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_credit_note_lines_position` (`credit_note_id`,`position`),
  KEY `idx_credit_note_lines_credit_note` (`credit_note_id`),
  KEY `idx_credit_note_lines_revenue_account` (`revenue_account_id`),
  KEY `fk_credit_note_lines_vat_code` (`vat_code_id`),
  CONSTRAINT `fk_credit_note_lines_credit_note` FOREIGN KEY (`credit_note_id`) REFERENCES `credit_notes` (`id`) ON DELETE CASCADE,
  CONSTRAINT `fk_credit_note_lines_revenue_account` FOREIGN KEY (`revenue_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_credit_note_lines_vat_code` FOREIGN KEY (`vat_code_id`) REFERENCES `vat_codes` (`id`),
  CONSTRAINT `chk_credit_note_lines_unit_price_non_negative` CHECK (`unit_price` >= 0),
  CONSTRAINT `chk_credit_note_lines_vat_rate_range` CHECK (`vat_rate` >= 0 and `vat_rate` <= 100),
  CONSTRAINT `chk_credit_note_lines_description_not_empty` CHECK (char_length(trim(`description`)) > 0),
  CONSTRAINT `chk_credit_note_lines_line_total_non_negative` CHECK (`line_total` >= 0),
  CONSTRAINT `chk_credit_note_lines_line_type` CHECK (cast(`line_type` as char charset binary) in ('priced','comment','heading')),
  CONSTRAINT `chk_credit_note_lines_priced_quantity` CHECK (`line_type` <> 'priced' or `quantity` > 0),
  CONSTRAINT `chk_credit_note_lines_unpriced_neutral` CHECK (`line_type` = 'priced' or `quantity` = 0 and `unit_price` = 0 and `vat_rate` = 0 and `line_total` = 0 and `revenue_account_id` is null),
  CONSTRAINT `chk_credit_note_lines_price_type` CHECK (cast(`price_type` as char charset binary) in (cast('net' as char charset binary),cast('gross' as char charset binary))),
  CONSTRAINT `chk_credit_note_lines_unpriced_no_vat_code` CHECK (`line_type` = 'priced' or `vat_code_id` is null)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `credit_note_number_sequences`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `credit_note_number_sequences` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `fiscal_year_id` bigint(20) NOT NULL,
  `next_number` bigint(20) NOT NULL DEFAULT 1,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_cns_company_fy` (`company_id`,`fiscal_year_id`),
  KEY `fk_cns_fiscal_year` (`fiscal_year_id`),
  CONSTRAINT `fk_cns_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_cns_fiscal_year` FOREIGN KEY (`fiscal_year_id`) REFERENCES `fiscal_years` (`id`),
  CONSTRAINT `chk_cns_next_positive` CHECK (`next_number` >= 1)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `credit_notes`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `credit_notes` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `contact_id` bigint(20) NOT NULL,
  `invoice_id` bigint(20) NOT NULL,
  `credit_note_number` varchar(64) DEFAULT NULL,
  `status` varchar(16) NOT NULL,
  `date` date NOT NULL,
  `total_amount` decimal(19,4) NOT NULL DEFAULT 0.0000,
  `journal_entry_id` bigint(20) DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `rounding_amount` decimal(19,4) NOT NULL DEFAULT 0.0000,
  `vat_rounding` varchar(10) NOT NULL DEFAULT 'per_line' COMMENT 'Arrondi de la TVA repris de la facture : per_line, per_rate',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_credit_notes_invoice` (`invoice_id`),
  UNIQUE KEY `uq_credit_notes_number` (`company_id`,`credit_note_number`),
  KEY `fk_credit_notes_journal_entry` (`journal_entry_id`),
  KEY `idx_credit_notes_company_status` (`company_id`,`status`),
  KEY `idx_credit_notes_company_date` (`company_id`,`date`),
  KEY `idx_credit_notes_contact` (`contact_id`),
  CONSTRAINT `fk_credit_notes_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_credit_notes_contact` FOREIGN KEY (`contact_id`) REFERENCES `contacts` (`id`),
  CONSTRAINT `fk_credit_notes_invoice` FOREIGN KEY (`invoice_id`) REFERENCES `invoices` (`id`),
  CONSTRAINT `fk_credit_notes_journal_entry` FOREIGN KEY (`journal_entry_id`) REFERENCES `journal_entries` (`id`),
  CONSTRAINT `chk_credit_notes_status` CHECK (`status` in ('draft','issued','cancelled')),
  CONSTRAINT `chk_credit_notes_total_non_negative` CHECK (`total_amount` >= 0),
  CONSTRAINT `chk_credit_notes_issued_has_je` CHECK (`status` <> 'issued' or `credit_note_number` is not null and `journal_entry_id` is not null),
  CONSTRAINT `chk_credit_notes_vat_rounding` CHECK (cast(`vat_rounding` as char charset binary) in (cast('per_line' as char charset binary),cast('per_rate' as char charset binary)))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `dunning_levels`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `dunning_levels` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `level_number` smallint(6) NOT NULL,
  `delay_days` int(11) NOT NULL,
  `fee_amount` decimal(7,2) NOT NULL,
  `version` int(11) NOT NULL DEFAULT 0,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_dunning_levels_company_level` (`company_id`,`level_number`),
  KEY `idx_dunning_levels_company` (`company_id`),
  CONSTRAINT `fk_dunning_levels_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `chk_dunning_levels_fee_range` CHECK (`fee_amount` >= 0 and `fee_amount` <= 10000),
  CONSTRAINT `chk_dunning_levels_delay_nonneg` CHECK (`delay_days` >= 0),
  CONSTRAINT `chk_dunning_levels_level_positive` CHECK (`level_number` >= 1)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `email_templates`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `email_templates` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `template_type` varchar(50) NOT NULL,
  `language` char(2) NOT NULL,
  `subject` text NOT NULL,
  `body` text NOT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(6) NOT NULL DEFAULT current_timestamp(6),
  `updated_at` datetime(6) NOT NULL DEFAULT current_timestamp(6) ON UPDATE current_timestamp(6),
  `level_number` smallint(6) NOT NULL DEFAULT 0,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_email_templates_company_type_language_level` (`company_id`,`template_type`,`language`,`level_number`),
  CONSTRAINT `fk_email_templates_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`) ON DELETE CASCADE,
  CONSTRAINT `chk_email_templates_language` CHECK (cast(`language` as char charset binary) in (cast('FR' as char charset binary),cast('DE' as char charset binary),cast('IT' as char charset binary),cast('EN' as char charset binary))),
  CONSTRAINT `chk_email_templates_subject_body_nonempty` CHECK (char_length(trim(`subject`)) > 0 and char_length(trim(`body`)) > 0),
  CONSTRAINT `chk_email_templates_template_type` CHECK (`template_type` in ('invoice_send','invoice_reminder'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `exchange_rates`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `exchange_rates` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `currency` char(3) CHARACTER SET ascii COLLATE ascii_general_ci NOT NULL COMMENT 'Code ISO 4217, majuscules, jamais CHF',
  `kind` varchar(5) CHARACTER SET ascii COLLATE ascii_general_ci NOT NULL COMMENT 'month = cours mensuel, day = cours journalier',
  `rate_date` date NOT NULL COMMENT '1er du mois (month) ou jour (day)',
  `rate` decimal(20,10) NOT NULL COMMENT 'Cours retenu par la société, par unité de devise',
  `source` varchar(12) CHARACTER SET ascii COLLATE ascii_general_ci NOT NULL COMMENT 'afc (copie ou reprise d''une valeur publiée) ou manual (cours saisi) ; format seul au schéma',
  `acknowledged_rate` decimal(20,10) DEFAULT NULL COMMENT 'Valeur publiée (par unité) dont la correction a été acquittée par la société',
  `acknowledged_at` datetime(3) DEFAULT NULL COMMENT 'Acquittement (UTC)',
  `version` int(11) NOT NULL DEFAULT 1,
  `updated_by` bigint(20) DEFAULT NULL COMMENT 'Auteur de la dernière écriture ; NULL = ligne écrite par Kesh (copie)',
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_exchange_rates_key` (`company_id`,`currency`,`kind`,`rate_date`),
  KEY `fk_exchange_rates_updated_by` (`updated_by`),
  KEY `idx_exchange_rates_company_kind_date` (`company_id`,`kind`,`rate_date`),
  CONSTRAINT `fk_exchange_rates_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_exchange_rates_updated_by` FOREIGN KEY (`updated_by`) REFERENCES `users` (`id`),
  CONSTRAINT `chk_exchange_rates_currency` CHECK (cast(`currency` as char charset binary) regexp '^[A-Z]{3}$' and cast(`currency` as char charset binary) <> cast('CHF' as char charset binary)),
  CONSTRAINT `chk_exchange_rates_kind` CHECK (cast(`kind` as char charset binary) in ('month','day')),
  CONSTRAINT `chk_exchange_rates_month_day` CHECK (cast(`kind` as char charset binary) <> 'month' or dayofmonth(`rate_date`) = 1),
  CONSTRAINT `chk_exchange_rates_rate` CHECK (`rate` > 0),
  CONSTRAINT `chk_exchange_rates_source` CHECK (cast(`source` as char charset binary) regexp '^[a-z]{2,12}$'),
  CONSTRAINT `chk_exchange_rates_ack_pair` CHECK (`acknowledged_rate` is null = (`acknowledged_at` is null)),
  CONSTRAINT `chk_exchange_rates_ack_afc` CHECK (`acknowledged_rate` is null or cast(`source` as char charset binary) = 'afc')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `fiscal_years`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `fiscal_years` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `name` varchar(50) NOT NULL COMMENT 'ex: "Exercice 2026"',
  `start_date` date NOT NULL,
  `end_date` date NOT NULL,
  `status` varchar(10) NOT NULL DEFAULT 'Open' COMMENT 'Open|Closed',
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `supplier_invoice_next_number` bigint(20) NOT NULL DEFAULT 1,
  `multi_currency` tinyint(1) NOT NULL DEFAULT 0 COMMENT 'Exercice multi-devises, posé à la création et à l''activation, jamais changé ensuite',
  `opening_rate_kind` enum('day','month') NOT NULL DEFAULT 'day' COMMENT 'Genre du cours d''ouverture : day = veille de start_date, month = mois de la veille',
  `closing_rate_kind` enum('day','month') NOT NULL DEFAULT 'day' COMMENT 'Genre du cours de clôture : day = end_date, month = mois de end_date',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_fiscal_years_company_name` (`company_id`,`name`),
  UNIQUE KEY `uq_fiscal_years_company_start_date` (`company_id`,`start_date`),
  CONSTRAINT `fk_fiscal_years_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `chk_fiscal_years_dates` CHECK (`end_date` > `start_date`),
  CONSTRAINT `chk_fiscal_years_status` CHECK (cast(`status` as char charset binary) in (cast('Open' as char charset binary),cast('Closed' as char charset binary))),
  CONSTRAINT `chk_fiscal_years_name_nonempty` CHECK (char_length(trim(`name`)) > 0),
  CONSTRAINT `chk_fiscal_years_supplier_next_positive` CHECK (`supplier_invoice_next_number` >= 1)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `imported_supplier_invoices`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `imported_supplier_invoices` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `status` varchar(16) NOT NULL DEFAULT 'to_complete',
  `supplier_invoice_id` bigint(20) DEFAULT NULL,
  `file_hash` char(64) NOT NULL,
  `storage_path` varchar(512) NOT NULL,
  `original_filename` varchar(255) NOT NULL,
  `mime_type` varchar(100) NOT NULL,
  `byte_size` bigint(20) NOT NULL,
  `creditor_iban` varchar(34) DEFAULT NULL,
  `is_qr_iban` tinyint(1) DEFAULT NULL,
  `creditor_address_type` char(1) DEFAULT NULL,
  `creditor_name` varchar(70) DEFAULT NULL,
  `creditor_line1` varchar(70) DEFAULT NULL,
  `creditor_line2` varchar(70) DEFAULT NULL,
  `creditor_postal_code` varchar(16) DEFAULT NULL,
  `creditor_town` varchar(35) DEFAULT NULL,
  `creditor_country` char(2) DEFAULT NULL,
  `reference_type` varchar(8) DEFAULT NULL,
  `reference_value` varchar(40) DEFAULT NULL,
  `amount` decimal(19,4) DEFAULT NULL,
  `currency` varchar(3) DEFAULT NULL,
  `unstructured_message` varchar(140) DEFAULT NULL,
  `billing_information` varchar(140) DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `link_origin` varchar(16) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_imported_company_hash` (`company_id`,`file_hash`),
  UNIQUE KEY `uq_imported_supplier_invoice` (`supplier_invoice_id`),
  KEY `idx_imported_company_status` (`company_id`,`status`),
  CONSTRAINT `fk_imported_si_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_imported_si_supplier_invoice` FOREIGN KEY (`supplier_invoice_id`) REFERENCES `supplier_invoices` (`id`) ON DELETE SET NULL,
  CONSTRAINT `chk_imported_si_status` CHECK (`status` in ('to_complete','completed','discarded')),
  CONSTRAINT `chk_imported_si_address_type` CHECK (`creditor_address_type` in ('K','S')),
  CONSTRAINT `chk_imported_si_reference_type` CHECK (`reference_type` in ('QRR','SCOR','NON')),
  CONSTRAINT `chk_imported_si_byte_size_positive` CHECK (`byte_size` > 0),
  CONSTRAINT `chk_imported_si_qr_all_or_nothing` CHECK (`creditor_iban` is null = (`is_qr_iban` is null) and `creditor_iban` is null = (`creditor_address_type` is null) and `creditor_iban` is null = (`creditor_name` is null) and `creditor_iban` is null = (`creditor_country` is null) and `creditor_iban` is null = (`reference_type` is null) and `creditor_iban` is null = (`currency` is null)),
  CONSTRAINT `chk_imported_si_link_origin` CHECK (`link_origin` is null or `link_origin` in ('completion','attachment'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `invoice_lines`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `invoice_lines` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `invoice_id` bigint(20) NOT NULL,
  `position` int(11) NOT NULL,
  `description` varchar(1000) NOT NULL,
  `quantity` decimal(19,4) NOT NULL,
  `unit_price` decimal(19,4) NOT NULL,
  `vat_rate` decimal(5,2) NOT NULL,
  `line_total` decimal(19,4) NOT NULL,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `revenue_account_id` bigint(20) DEFAULT NULL,
  `line_type` varchar(16) NOT NULL DEFAULT 'priced',
  `vat_code_id` bigint(20) DEFAULT NULL COMMENT 'Code TVA copié sur la ligne',
  `price_type` varchar(8) NOT NULL DEFAULT 'net' COMMENT 'Type du prix saisi : net (HT), gross (TTC)',
  `lease_nature` varchar(24) DEFAULT NULL COMMENT 'Nature de la ligne d''une facture de bail, NULL ailleurs',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_invoice_lines_position` (`invoice_id`,`position`),
  KEY `idx_invoice_lines_invoice` (`invoice_id`),
  KEY `idx_invoice_lines_revenue_account` (`revenue_account_id`),
  KEY `fk_invoice_lines_vat_code` (`vat_code_id`),
  CONSTRAINT `fk_invoice_lines_invoice` FOREIGN KEY (`invoice_id`) REFERENCES `invoices` (`id`) ON DELETE CASCADE,
  CONSTRAINT `fk_invoice_lines_revenue_account` FOREIGN KEY (`revenue_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_invoice_lines_vat_code` FOREIGN KEY (`vat_code_id`) REFERENCES `vat_codes` (`id`),
  CONSTRAINT `chk_invoice_lines_unit_price_non_negative` CHECK (`unit_price` >= 0),
  CONSTRAINT `chk_invoice_lines_vat_rate_range` CHECK (`vat_rate` >= 0 and `vat_rate` <= 100),
  CONSTRAINT `chk_invoice_lines_description_not_empty` CHECK (char_length(trim(`description`)) > 0),
  CONSTRAINT `chk_invoice_lines_line_total_non_negative` CHECK (`line_total` >= 0),
  CONSTRAINT `chk_invoice_lines_line_type` CHECK (cast(`line_type` as char charset binary) in ('priced','comment','heading')),
  CONSTRAINT `chk_invoice_lines_priced_quantity` CHECK (`line_type` <> 'priced' or `quantity` > 0),
  CONSTRAINT `chk_invoice_lines_unpriced_neutral` CHECK (`line_type` = 'priced' or `quantity` = 0 and `unit_price` = 0 and `vat_rate` = 0 and `line_total` = 0 and `revenue_account_id` is null),
  CONSTRAINT `chk_invoice_lines_price_type` CHECK (cast(`price_type` as char charset binary) in (cast('net' as char charset binary),cast('gross' as char charset binary))),
  CONSTRAINT `chk_invoice_lines_unpriced_no_vat_code` CHECK (`line_type` = 'priced' or `vat_code_id` is null),
  CONSTRAINT `chk_invoice_lines_lease_nature` CHECK (`lease_nature` is null or cast(`lease_nature` as char charset binary) in ('rent','advance','flat','statement_charges','statement_balance','statement_consumption')),
  CONSTRAINT `chk_invoice_lines_unpriced_no_lease_nature` CHECK (`line_type` = 'priced' or `lease_nature` is null)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `invoice_number_sequences`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `invoice_number_sequences` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `fiscal_year_id` bigint(20) NOT NULL,
  `next_number` bigint(20) NOT NULL DEFAULT 1,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_ins_company_fy` (`company_id`,`fiscal_year_id`),
  KEY `fk_ins_fiscal_year` (`fiscal_year_id`),
  CONSTRAINT `fk_ins_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_ins_fiscal_year` FOREIGN KEY (`fiscal_year_id`) REFERENCES `fiscal_years` (`id`),
  CONSTRAINT `chk_ins_next_positive` CHECK (`next_number` >= 1)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `invoice_reminders`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `invoice_reminders` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `invoice_id` bigint(20) NOT NULL,
  `level_number` smallint(6) NOT NULL,
  `fee_amount` decimal(7,2) NOT NULL,
  `sent_at` datetime(6) NOT NULL,
  `channel` varchar(16) NOT NULL,
  `sent_to` varchar(320) DEFAULT NULL,
  `subject` text NOT NULL,
  `body` text NOT NULL,
  `note` text DEFAULT NULL,
  `actor_user_id` bigint(20) DEFAULT NULL,
  `cancelled_at` datetime(6) DEFAULT NULL,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  PRIMARY KEY (`id`),
  KEY `idx_invoice_reminders_company_invoice` (`company_id`,`invoice_id`),
  KEY `idx_invoice_reminders_invoice` (`invoice_id`),
  CONSTRAINT `fk_invoice_reminders_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_invoice_reminders_invoice` FOREIGN KEY (`invoice_id`) REFERENCES `invoices` (`id`) ON DELETE CASCADE,
  CONSTRAINT `chk_invoice_reminders_level_positive` CHECK (`level_number` >= 1),
  CONSTRAINT `chk_invoice_reminders_fee_range` CHECK (`fee_amount` >= 0 and `fee_amount` <= 10000),
  CONSTRAINT `chk_invoice_reminders_channel` CHECK (`channel` in ('email','manual'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `invoice_settlements`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `invoice_settlements` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `invoice_id` bigint(20) NOT NULL,
  `journal_entry_id` bigint(20) NOT NULL,
  `amount` decimal(19,4) NOT NULL,
  `settled_on` date NOT NULL,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `settlement_type` varchar(20) NOT NULL DEFAULT 'bank_transfer',
  `settlement_bank_account_id` bigint(20) DEFAULT NULL,
  `settlement_account_id` bigint(20) DEFAULT NULL,
  `write_off_nature` varchar(20) DEFAULT NULL,
  `write_off_vat` longtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin DEFAULT NULL CHECK (json_valid(`write_off_vat`)),
  `journal_entry_line_id` bigint(20) DEFAULT NULL COMMENT 'Ligne de créance de ce règlement dans une écriture groupée ; NULL = règlement unitaire',
  `fee_amount` decimal(19,2) NOT NULL DEFAULT 0.00,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_invoice_settlements_entry_invoice` (`journal_entry_id`,`invoice_id`),
  UNIQUE KEY `uq_invoice_settlements_entry_line` (`journal_entry_line_id`),
  KEY `idx_invoice_settlements_company_invoice` (`company_id`,`invoice_id`),
  KEY `idx_invoice_settlements_invoice` (`invoice_id`),
  KEY `fk_invoice_settlements_settlement_bank` (`settlement_bank_account_id`),
  KEY `fk_invoice_settlements_settlement_account` (`settlement_account_id`),
  CONSTRAINT `fk_invoice_settlements_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_invoice_settlements_entry` FOREIGN KEY (`journal_entry_id`) REFERENCES `journal_entries` (`id`),
  CONSTRAINT `fk_invoice_settlements_entry_line` FOREIGN KEY (`journal_entry_line_id`) REFERENCES `journal_entry_lines` (`id`),
  CONSTRAINT `fk_invoice_settlements_invoice` FOREIGN KEY (`invoice_id`) REFERENCES `invoices` (`id`) ON DELETE CASCADE,
  CONSTRAINT `fk_invoice_settlements_settlement_account` FOREIGN KEY (`settlement_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_invoice_settlements_settlement_bank` FOREIGN KEY (`settlement_bank_account_id`) REFERENCES `bank_accounts` (`id`),
  CONSTRAINT `chk_invoice_settlements_amount_positive` CHECK (`amount` > 0),
  CONSTRAINT `chk_invoice_settlements_type` CHECK (`settlement_type` in ('bank_transfer','internal_account','write_off')),
  CONSTRAINT `chk_invoice_settlements_counterparty` CHECK (`settlement_type` = 'bank_transfer' and `settlement_bank_account_id` is not null and `settlement_account_id` is null or `settlement_type` = 'internal_account' and `settlement_account_id` is not null and `settlement_bank_account_id` is null or `settlement_type` = 'write_off' and `settlement_account_id` is not null and `settlement_bank_account_id` is null),
  CONSTRAINT `chk_invoice_settlements_write_off_nature` CHECK (`settlement_type` = 'write_off' = (`write_off_nature` is not null) and `settlement_type` = 'write_off' = (`write_off_vat` is not null) and (`write_off_nature` is null or `write_off_nature` in ('discount','bank_fees','bad_debt','rounding'))),
  CONSTRAINT `chk_invoice_settlements_fee_nonneg` CHECK (`fee_amount` >= 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `invoices`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `invoices` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `contact_id` bigint(20) NOT NULL,
  `invoice_number` varchar(64) DEFAULT NULL,
  `status` varchar(16) NOT NULL DEFAULT 'draft',
  `date` date NOT NULL,
  `due_date` date DEFAULT NULL,
  `payment_terms` varchar(255) DEFAULT NULL,
  `total_amount` decimal(19,4) NOT NULL DEFAULT 0.0000,
  `journal_entry_id` bigint(20) DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `paid_at` datetime(3) DEFAULT NULL,
  `project_id` bigint(20) DEFAULT NULL,
  `emailed_at` datetime(6) DEFAULT NULL,
  `emailed_to` varchar(320) DEFAULT NULL,
  `dunning_paused_at` datetime(6) DEFAULT NULL,
  `dunning_paused_note` varchar(500) DEFAULT NULL,
  `rounding_amount` decimal(19,4) NOT NULL DEFAULT 0.0000,
  `pdf_storage_path` varchar(512) DEFAULT NULL,
  `pdf_sha256` char(64) DEFAULT NULL,
  `pdf_frozen_at` datetime(3) DEFAULT NULL,
  `pdf_language` char(2) DEFAULT NULL,
  `vat_rounding` varchar(10) NOT NULL DEFAULT 'per_line' COMMENT 'Arrondi de la TVA figé sur la pièce : per_line, per_rate',
  `supply_country` char(2) DEFAULT NULL COMMENT 'Pays du client ou de consommation, figé à la validation',
  `customer_vat_number` varchar(32) DEFAULT NULL COMMENT 'Numéro TVA du client, figé à la validation',
  `reverse_charge` tinyint(1) DEFAULT NULL COMMENT 'Case « autoliquidation par le preneur » : NULL = proposition (brouillon), sinon choix ou valeur figée',
  `lease_id` bigint(20) DEFAULT NULL COMMENT 'Bail que facture la pièce, NULL pour toute autre facture',
  `lease_kind` varchar(16) DEFAULT NULL COMMENT 'Genre : rent (loyer) ou statement (décompte)',
  `lease_period_start` date DEFAULT NULL COMMENT 'Premier jour de la période facturée',
  `lease_period_end` date DEFAULT NULL COMMENT 'Dernier jour de la période facturée',
  `lease_rent_key` date GENERATED ALWAYS AS (if(`lease_kind` = 'rent',`lease_period_start`,NULL)) VIRTUAL,
  `pdf_origin` varchar(8) NOT NULL DEFAULT 'kesh' COMMENT 'Origine du PDF : kesh (rendu par Kesh), external (émis hors de Kesh)',
  `external_request_sha256` char(64) DEFAULT NULL COMMENT 'Empreinte de la demande de création ; NULL : facture de Kesh',
  `external_total` decimal(19,4) DEFAULT NULL COMMENT 'Total TVA comprise de l''original',
  `external_vat_total` decimal(19,4) DEFAULT NULL COMMENT 'TVA de l''original',
  `external_payment_reference` varchar(140) DEFAULT NULL COMMENT 'Référence de paiement de l''original',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_invoices_number` (`company_id`,`invoice_number`),
  UNIQUE KEY `uq_invoices_lease_rent` (`lease_id`,`lease_rent_key`),
  KEY `idx_invoices_company_status` (`company_id`,`status`),
  KEY `idx_invoices_company_date` (`company_id`,`date`),
  KEY `idx_invoices_contact` (`contact_id`),
  KEY `fk_invoices_journal_entry` (`journal_entry_id`),
  KEY `idx_invoices_payment_status` (`company_id`,`status`,`paid_at`),
  KEY `idx_invoices_due_date` (`company_id`,`status`,`due_date`),
  KEY `idx_invoices_company_validated_unpaid_date` (`company_id`,`status`,`paid_at`,`date`),
  KEY `idx_invoices_project` (`project_id`),
  CONSTRAINT `fk_invoices_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_invoices_contact` FOREIGN KEY (`contact_id`) REFERENCES `contacts` (`id`),
  CONSTRAINT `fk_invoices_journal_entry` FOREIGN KEY (`journal_entry_id`) REFERENCES `journal_entries` (`id`),
  CONSTRAINT `fk_invoices_lease` FOREIGN KEY (`lease_id`) REFERENCES `leases` (`id`),
  CONSTRAINT `fk_invoices_project` FOREIGN KEY (`project_id`) REFERENCES `projects` (`id`),
  CONSTRAINT `chk_invoices_status` CHECK (`status` in ('draft','validated','cancelled')),
  CONSTRAINT `chk_invoices_total_non_negative` CHECK (`total_amount` >= 0),
  CONSTRAINT `chk_invoices_validated_has_je` CHECK (`status` <> 'validated' or `journal_entry_id` is not null),
  CONSTRAINT `chk_invoices_paid_at_validated` CHECK (`paid_at` is null or `status` in ('validated','cancelled')),
  CONSTRAINT `chk_invoices_frozen_pdf` CHECK (`pdf_storage_path` is null and `pdf_sha256` is null and `pdf_frozen_at` is null and `pdf_language` is null or `pdf_storage_path` is not null and `pdf_sha256` is not null and `pdf_frozen_at` is not null and `pdf_language` is not null and char_length(`pdf_sha256`) = 64 and cast(`pdf_language` as char charset binary) in (cast('FR' as char charset binary),cast('DE' as char charset binary),cast('IT' as char charset binary),cast('EN' as char charset binary))),
  CONSTRAINT `chk_invoices_vat_rounding` CHECK (cast(`vat_rounding` as char charset binary) in (cast('per_line' as char charset binary),cast('per_rate' as char charset binary))),
  CONSTRAINT `chk_invoices_supply_country` CHECK (`supply_country` is null or cast(`supply_country` as char charset binary) regexp '^[A-Z]{2}$'),
  CONSTRAINT `chk_invoices_lease_kind` CHECK (`lease_kind` is null or cast(`lease_kind` as char charset binary) in ('rent','statement')),
  CONSTRAINT `chk_invoices_lease_all_or_none` CHECK (`lease_id` is null and `lease_kind` is null and `lease_period_start` is null and `lease_period_end` is null or `lease_id` is not null and `lease_kind` is not null and `lease_period_start` is not null and `lease_period_end` is not null),
  CONSTRAINT `chk_invoices_lease_period_order` CHECK (`lease_period_end` is null or `lease_period_end` >= `lease_period_start`),
  CONSTRAINT `chk_invoices_pdf_origin` CHECK (cast(`pdf_origin` as char charset binary) in (cast('kesh' as char charset binary),cast('external' as char charset binary))),
  CONSTRAINT `chk_invoices_external` CHECK (`external_request_sha256` is null and `external_total` is null and `external_vat_total` is null and `external_payment_reference` is null or `external_request_sha256` is not null and `external_total` is not null and `external_vat_total` is not null and `invoice_number` is not null and cast(`pdf_origin` as char charset binary) = cast('external' as char charset binary)),
  CONSTRAINT `chk_invoices_paid_at_after_date` CHECK (`paid_at` is null or cast(`paid_at` as date) >= `date` - interval 1 day or `lease_kind` <=> 'rent' and cast(`paid_at` as date) >= `date` - interval 1 month)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `journal_entries`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `journal_entries` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `fiscal_year_id` bigint(20) NOT NULL,
  `entry_number` bigint(20) NOT NULL COMMENT 'Séquentiel par (company_id, fiscal_year_id), jamais de trou. BIGINT pour instances multi-décennies.',
  `entry_date` date NOT NULL,
  `journal` varchar(10) NOT NULL COMMENT 'Achats|Ventes|Banque|Caisse|OD',
  `description` varchar(500) NOT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `reverses_entry_id` bigint(20) DEFAULT NULL COMMENT 'Écriture que celle-ci contre-passe. NULL = écriture ordinaire.',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_journal_entries_number` (`company_id`,`fiscal_year_id`,`entry_number`),
  UNIQUE KEY `uq_journal_entries_reverses` (`reverses_entry_id`),
  KEY `idx_journal_entries_company_date` (`company_id`,`entry_date` DESC),
  KEY `idx_journal_entries_fiscal_year` (`fiscal_year_id`),
  FULLTEXT KEY `ft_journal_entries_description` (`description`),
  CONSTRAINT `fk_journal_entries_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_journal_entries_fiscal_year` FOREIGN KEY (`fiscal_year_id`) REFERENCES `fiscal_years` (`id`),
  CONSTRAINT `fk_journal_entries_reverses` FOREIGN KEY (`reverses_entry_id`) REFERENCES `journal_entries` (`id`),
  CONSTRAINT `chk_journal_entries_journal` CHECK (cast(`journal` as char charset binary) in (cast('Achats' as char charset binary),cast('Ventes' as char charset binary),cast('Banque' as char charset binary),cast('Caisse' as char charset binary),cast('OD' as char charset binary))),
  CONSTRAINT `chk_journal_entries_description_nonempty` CHECK (char_length(trim(`description`)) > 0),
  CONSTRAINT `chk_journal_entries_entry_number_positive` CHECK (`entry_number` > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `journal_entry_documents`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `journal_entry_documents` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `journal_entry_id` bigint(20) DEFAULT NULL COMMENT 'NULL : pièce à rattacher, son écriture a disparu',
  `storage_path` varchar(512) NOT NULL COMMENT 'Chemin relatif au dossier des documents : <sha256>.<ext>',
  `original_filename` varchar(255) NOT NULL,
  `size_bytes` bigint(20) NOT NULL,
  `sha256` char(64) NOT NULL,
  `uploaded_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `uploaded_by` bigint(20) NOT NULL,
  `former_entry_number` bigint(20) DEFAULT NULL COMMENT 'Numéro de l''écriture disparue, à sa suppression',
  `former_entry_date` date DEFAULT NULL,
  `former_entry_description` varchar(500) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_journal_entry_documents_sha256` (`journal_entry_id`,`sha256`),
  KEY `fk_journal_entry_documents_company` (`company_id`),
  KEY `fk_journal_entry_documents_uploaded_by` (`uploaded_by`),
  CONSTRAINT `fk_journal_entry_documents_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_journal_entry_documents_entry` FOREIGN KEY (`journal_entry_id`) REFERENCES `journal_entries` (`id`) ON DELETE SET NULL,
  CONSTRAINT `fk_journal_entry_documents_uploaded_by` FOREIGN KEY (`uploaded_by`) REFERENCES `users` (`id`),
  CONSTRAINT `chk_journal_entry_documents_storage_path` CHECK (char_length(trim(`storage_path`)) > 0),
  CONSTRAINT `chk_journal_entry_documents_filename` CHECK (char_length(trim(`original_filename`)) > 0),
  CONSTRAINT `chk_journal_entry_documents_size` CHECK (`size_bytes` > 0),
  CONSTRAINT `chk_journal_entry_documents_sha256` CHECK (cast(`sha256` as char charset binary) regexp '^[0-9a-f]{64}$')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `journal_entry_lines`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `journal_entry_lines` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `entry_id` bigint(20) NOT NULL,
  `account_id` bigint(20) NOT NULL,
  `line_order` int(11) NOT NULL COMMENT 'Position dans l''écriture (1, 2, 3...)',
  `debit` decimal(19,4) NOT NULL DEFAULT 0.0000,
  `credit` decimal(19,4) NOT NULL DEFAULT 0.0000,
  `project_id` bigint(20) DEFAULT NULL,
  `lettering_key` bigint(20) DEFAULT NULL COMMENT 'Clé du groupe de lettrage = plus petit id de ligne du groupe ; NULL = ligne ouverte',
  `lettering_origin` varchar(10) DEFAULT NULL COMMENT 'Origine du groupe : document, reversal, manual',
  `amount_currency` decimal(19,4) DEFAULT NULL COMMENT 'Montant en devise du compte, NULL = ligne en devise principale',
  `exchange_rate` decimal(20,10) DEFAULT NULL COMMENT 'Cours par unité de devise, NULL = ligne en devise principale',
  `rate_source` varchar(12) DEFAULT NULL COMMENT 'Provenance du cours (afc, manual, revaluation), NULL = ligne en devise principale',
  `vat_code_id` bigint(20) DEFAULT NULL COMMENT 'Code TVA de la ligne (vat_codes.id), NULL = ligne sans TVA',
  `vat_role` varchar(16) DEFAULT NULL COMMENT 'Rôle TVA : base, tax, base_deferred, tax_deferred ; NULL = ligne sans TVA',
  `vat_group` smallint(6) DEFAULT NULL COMMENT 'Groupe propre à l''écriture qui lie une ligne de TVA à sa base (1-999)',
  `vat_base_amount` decimal(19,4) DEFAULT NULL COMMENT 'Base déclarée (CHF, positive) d''une ligne de TVA sans base dans l''écriture',
  `vat_activity_id` bigint(20) DEFAULT NULL COMMENT 'Activité d''une ligne d''exportation (TDFN, taux forfaitaire), NULL = non ventilée',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_jel_entry_order` (`entry_id`,`line_order`),
  KEY `idx_jel_entry` (`entry_id`),
  KEY `idx_jel_account` (`account_id`),
  KEY `idx_jel_project` (`project_id`),
  KEY `idx_jel_account_lettering` (`account_id`,`lettering_key`),
  KEY `idx_jel_lettering` (`lettering_key`),
  KEY `idx_jel_vat_code` (`vat_code_id`,`entry_id`),
  KEY `idx_jel_vat_activity` (`vat_activity_id`),
  CONSTRAINT `fk_jel_account` FOREIGN KEY (`account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_jel_entry` FOREIGN KEY (`entry_id`) REFERENCES `journal_entries` (`id`) ON DELETE CASCADE,
  CONSTRAINT `fk_jel_project` FOREIGN KEY (`project_id`) REFERENCES `projects` (`id`),
  CONSTRAINT `fk_jel_vat_activity` FOREIGN KEY (`vat_activity_id`) REFERENCES `vat_activities` (`id`),
  CONSTRAINT `fk_jel_vat_code` FOREIGN KEY (`vat_code_id`) REFERENCES `vat_codes` (`id`),
  CONSTRAINT `chk_jel_debit_credit_exclusive` CHECK (`debit` = 0 and `credit` > 0 or `debit` > 0 and `credit` = 0),
  CONSTRAINT `chk_jel_debit_nonneg` CHECK (`debit` >= 0),
  CONSTRAINT `chk_jel_credit_nonneg` CHECK (`credit` >= 0),
  CONSTRAINT `chk_jel_lettering_origin` CHECK (`lettering_origin` is null or `lettering_origin` in ('document','reversal','manual')),
  CONSTRAINT `chk_jel_lettering_pair` CHECK (`lettering_key` is null = (`lettering_origin` is null)),
  CONSTRAINT `chk_jel_fx_all_or_none` CHECK (`amount_currency` is null and `exchange_rate` is null and `rate_source` is null or `amount_currency` is not null and `exchange_rate` is not null and `rate_source` is not null),
  CONSTRAINT `chk_jel_fx_rate_source` CHECK (`rate_source` is null or cast(`rate_source` as char charset binary) in ('afc','manual','revaluation')),
  CONSTRAINT `chk_jel_fx_amount` CHECK (`amount_currency` is null or cast(`rate_source` as char charset binary) = 'revaluation' and `amount_currency` = 0 or `rate_source` is not null and cast(`rate_source` as char charset binary) <> 'revaluation' and `amount_currency` > 0),
  CONSTRAINT `chk_jel_fx_rate` CHECK (`exchange_rate` is null or `exchange_rate` > 0),
  CONSTRAINT `chk_jel_fx_chf` CHECK (`amount_currency` is null or cast(`rate_source` as char charset binary) = 'revaluation' or `debit` + `credit` = round(`amount_currency` * `exchange_rate`,2)),
  CONSTRAINT `chk_jel_vat_role` CHECK (`vat_role` is null or cast(`vat_role` as char charset binary) in (cast('base' as char charset binary),cast('tax' as char charset binary),cast('base_deferred' as char charset binary),cast('tax_deferred' as char charset binary))),
  CONSTRAINT `chk_jel_vat_all_or_none` CHECK (`vat_code_id` is null and `vat_role` is null and `vat_group` is null and `vat_base_amount` is null or `vat_code_id` is not null and `vat_role` is not null and `vat_group` is not null),
  CONSTRAINT `chk_jel_vat_group` CHECK (`vat_group` is null or `vat_group` between 1 and 999),
  CONSTRAINT `chk_jel_vat_base_amount` CHECK (`vat_base_amount` is null or `vat_base_amount` > 0 and cast(`vat_role` as char charset binary) in (cast('tax' as char charset binary),cast('tax_deferred' as char charset binary))),
  CONSTRAINT `chk_jel_vat_activity_on_base` CHECK (`vat_activity_id` is null or `vat_code_id` is not null and cast(`vat_role` as char charset binary) = cast('base' as char charset binary))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `journal_entry_number_sequences`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `journal_entry_number_sequences` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `fiscal_year_id` bigint(20) NOT NULL,
  `next_number` bigint(20) NOT NULL DEFAULT 1 COMMENT 'Prochain numéro à attribuer. Ne redescend JAMAIS : c''est toute la propriété qui manquait au MAX+1.',
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_jens_company_fy` (`company_id`,`fiscal_year_id`),
  KEY `fk_jens_fiscal_year` (`fiscal_year_id`),
  CONSTRAINT `fk_jens_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_jens_fiscal_year` FOREIGN KEY (`fiscal_year_id`) REFERENCES `fiscal_years` (`id`),
  CONSTRAINT `chk_jens_next_positive` CHECK (`next_number` >= 1)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `lease_amounts`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `lease_amounts` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `lease_id` bigint(20) NOT NULL,
  `valid_from` date NOT NULL,
  `rent_amount` decimal(19,2) NOT NULL,
  `charges_regime` varchar(16) NOT NULL DEFAULT 'included',
  `charges_amount` decimal(19,2) DEFAULT NULL,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_lease_amounts_lease_date` (`lease_id`,`valid_from`),
  CONSTRAINT `fk_lease_amounts_lease` FOREIGN KEY (`lease_id`) REFERENCES `leases` (`id`),
  CONSTRAINT `chk_lease_amounts_rent` CHECK (`rent_amount` > 0 and `rent_amount` <= 1000000000),
  CONSTRAINT `chk_lease_amounts_regime` CHECK (cast(`charges_regime` as char charset binary) in ('included','flat','advance','statement')),
  CONSTRAINT `chk_lease_amounts_charges` CHECK (cast(`charges_regime` as char charset binary) in ('flat','advance') and `charges_amount` is not null and `charges_amount` > 0 or cast(`charges_regime` as char charset binary) in ('included','statement') and `charges_amount` is null)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `lease_parties`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `lease_parties` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `lease_id` bigint(20) NOT NULL,
  `contact_id` bigint(20) NOT NULL,
  `role` varchar(16) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_lease_parties_lease_contact` (`lease_id`,`contact_id`),
  KEY `idx_lease_parties_contact` (`contact_id`),
  CONSTRAINT `fk_lease_parties_contact` FOREIGN KEY (`contact_id`) REFERENCES `contacts` (`id`),
  CONSTRAINT `fk_lease_parties_lease` FOREIGN KEY (`lease_id`) REFERENCES `leases` (`id`),
  CONSTRAINT `chk_lease_parties_role` CHECK (cast(`role` as char charset binary) in ('tenant','spouse','guarantor','occupant'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `leases`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `leases` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `contact_id` bigint(20) NOT NULL,
  `unit_id` bigint(20) NOT NULL,
  `start_date` date NOT NULL,
  `fixed_term` tinyint(1) NOT NULL DEFAULT 0,
  `end_date` date DEFAULT NULL,
  `due_terms` varchar(255) DEFAULT NULL,
  `notice_months` smallint(6) DEFAULT NULL,
  `termination_terms` varchar(255) DEFAULT NULL,
  `reference_rate` decimal(4,2) DEFAULT NULL,
  `cpi_at_signature` varchar(64) DEFAULT NULL,
  `last_adjustment_date` date DEFAULT NULL,
  `deposit_held` tinyint(1) NOT NULL DEFAULT 0,
  `deposit_amount` decimal(19,2) DEFAULT NULL,
  `deposit_bank` varchar(255) DEFAULT NULL,
  `deposit_date` date DEFAULT NULL,
  `remark` text DEFAULT NULL,
  `billing_months` tinyint(4) NOT NULL DEFAULT 1,
  `billing_anchor_month` tinyint(4) NOT NULL DEFAULT 1,
  `standing_order` tinyint(1) NOT NULL DEFAULT 0,
  `rent_account_id` bigint(20) NOT NULL,
  `vat_code_id` bigint(20) DEFAULT NULL,
  `active` tinyint(1) NOT NULL DEFAULT 1,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `family_home` tinyint(1) NOT NULL DEFAULT 0 COMMENT 'Logement de la famille (aide-mémoire, sans effet)',
  `joint_liability` tinyint(1) DEFAULT NULL COMMENT 'Solidarité entre locataires, NULL = non renseigné (aide-mémoire, sans effet)',
  PRIMARY KEY (`id`),
  KEY `idx_leases_company_active` (`company_id`,`active`),
  KEY `idx_leases_contact` (`contact_id`),
  KEY `idx_leases_unit` (`unit_id`,`active`),
  KEY `idx_leases_rent_account` (`rent_account_id`),
  KEY `idx_leases_vat_code` (`vat_code_id`),
  CONSTRAINT `fk_leases_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_leases_contact` FOREIGN KEY (`contact_id`) REFERENCES `contacts` (`id`),
  CONSTRAINT `fk_leases_rent_account` FOREIGN KEY (`rent_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_leases_unit` FOREIGN KEY (`unit_id`) REFERENCES `building_units` (`id`),
  CONSTRAINT `fk_leases_vat_code` FOREIGN KEY (`vat_code_id`) REFERENCES `vat_codes` (`id`),
  CONSTRAINT `chk_leases_billing_months` CHECK (`billing_months` in (1,3,6,12)),
  CONSTRAINT `chk_leases_billing_anchor_month` CHECK (`billing_anchor_month` >= 1 and `billing_anchor_month` <= 12),
  CONSTRAINT `chk_leases_end_after_start` CHECK (`end_date` is null or `end_date` >= `start_date`),
  CONSTRAINT `chk_leases_fixed_term_end` CHECK (`fixed_term` = 0 or `end_date` is not null),
  CONSTRAINT `chk_leases_notice_months` CHECK (`notice_months` is null or `notice_months` >= 0 and `notice_months` <= 24),
  CONSTRAINT `chk_leases_reference_rate` CHECK (`reference_rate` is null or `reference_rate` >= 0 and `reference_rate` <= 20),
  CONSTRAINT `chk_leases_deposit` CHECK (`deposit_held` = 1 or `deposit_amount` is null and `deposit_bank` is null and `deposit_date` is null),
  CONSTRAINT `chk_leases_deposit_amount` CHECK (`deposit_amount` is null or `deposit_amount` >= 0 and `deposit_amount` <= 1000000000)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `mcp_keys`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `mcp_keys` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `created_by_user_id` bigint(20) NOT NULL COMMENT 'Créateur — la clé lit en son nom, tant qu''il est actif et Administrateur',
  `name` varchar(255) NOT NULL,
  `key_hash` char(64) NOT NULL COMMENT 'SHA-256(jeton) hex — jamais le secret',
  `scopes` longtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL COMMENT 'Tableau trié, sans doublon : books:read, invoices:read, contacts:read, documents:read, prompts:write' CHECK (json_valid(`scopes`)),
  `send_validation` varchar(16) NOT NULL DEFAULT 'required' COMMENT 'required | exempt (Q12)',
  `expires_at` datetime(3) DEFAULT NULL,
  `last_used_at` datetime(3) DEFAULT NULL,
  `revoked_at` datetime(3) DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_mcp_keys_key_hash` (`key_hash`),
  KEY `fk_mcp_keys_created_by` (`created_by_user_id`),
  KEY `idx_mcp_keys_company` (`company_id`),
  KEY `idx_mcp_keys_created` (`created_at` DESC),
  CONSTRAINT `fk_mcp_keys_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_mcp_keys_created_by` FOREIGN KEY (`created_by_user_id`) REFERENCES `users` (`id`),
  CONSTRAINT `chk_mcp_keys_name_nonempty` CHECK (`name` regexp '[^[:space:]]'),
  CONSTRAINT `chk_mcp_keys_scopes` CHECK (json_valid(`scopes`) and json_type(`scopes`) = 'ARRAY' and json_length(`scopes`) >= 1),
  CONSTRAINT `chk_mcp_keys_send_validation` CHECK (`send_validation` collate utf8mb4_nopad_bin in ('required','exempt'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `mcp_prompt_versions`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `mcp_prompt_versions` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `prompt_id` bigint(20) NOT NULL,
  `number` int(11) NOT NULL,
  `origin` varchar(16) NOT NULL COMMENT 'standard | admin | agent',
  `state` varchar(16) NOT NULL COMMENT 'approved | pending | refused',
  `nature` varchar(16) NOT NULL COMMENT 'text | withdrawal',
  `description` varchar(500) DEFAULT NULL,
  `body` text DEFAULT NULL,
  `author_user_id` bigint(20) DEFAULT NULL,
  `author_mcp_key_id` bigint(20) DEFAULT NULL,
  `decided_by_user_id` bigint(20) DEFAULT NULL,
  `decided_at` datetime(3) DEFAULT NULL,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_mcp_prompt_versions_number` (`prompt_id`,`number`),
  KEY `fk_mcp_prompt_versions_author` (`author_user_id`),
  KEY `fk_mcp_prompt_versions_key` (`author_mcp_key_id`),
  KEY `fk_mcp_prompt_versions_decider` (`decided_by_user_id`),
  KEY `idx_mcp_prompt_versions_state` (`prompt_id`,`state`,`number`),
  CONSTRAINT `fk_mcp_prompt_versions_author` FOREIGN KEY (`author_user_id`) REFERENCES `users` (`id`),
  CONSTRAINT `fk_mcp_prompt_versions_decider` FOREIGN KEY (`decided_by_user_id`) REFERENCES `users` (`id`),
  CONSTRAINT `fk_mcp_prompt_versions_key` FOREIGN KEY (`author_mcp_key_id`) REFERENCES `mcp_keys` (`id`),
  CONSTRAINT `fk_mcp_prompt_versions_prompt` FOREIGN KEY (`prompt_id`) REFERENCES `mcp_prompts` (`id`),
  CONSTRAINT `chk_mcp_prompt_versions_number` CHECK (`number` >= 1),
  CONSTRAINT `chk_mcp_prompt_versions_origin` CHECK (`origin` collate utf8mb4_nopad_bin in ('standard','admin','agent')),
  CONSTRAINT `chk_mcp_prompt_versions_state` CHECK (`state` collate utf8mb4_nopad_bin in ('approved','pending','refused')),
  CONSTRAINT `chk_mcp_prompt_versions_nature` CHECK (`nature` collate utf8mb4_nopad_bin in ('text','withdrawal')),
  CONSTRAINT `chk_mcp_prompt_versions_standard` CHECK (`origin` <> 'standard' or `state` = 'approved' and `author_user_id` is null and `author_mcp_key_id` is null and `decided_by_user_id` is null and `decided_at` is null),
  CONSTRAINT `chk_mcp_prompt_versions_admin` CHECK (`origin` <> 'admin' or `state` = 'approved' and `author_user_id` is not null and `author_mcp_key_id` is null and `decided_by_user_id` is null and `decided_at` is null),
  CONSTRAINT `chk_mcp_prompt_versions_agent` CHECK (`origin` <> 'agent' or `author_mcp_key_id` is not null and `author_user_id` is null and `nature` = 'text' and `state` = 'pending' = (`decided_by_user_id` is null) and `decided_by_user_id` is null = (`decided_at` is null)),
  CONSTRAINT `chk_mcp_prompt_versions_content` CHECK (`nature` = 'text' and `description` is not null and `body` is not null and `description` regexp '[^[:space:]]' and `body` regexp '[^[:space:]]' or `nature` = 'withdrawal' and `description` is null and `body` is null),
  CONSTRAINT `chk_mcp_prompt_versions_body_length` CHECK (`body` is null or char_length(`body`) <= 16000)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `mcp_prompts`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `mcp_prompts` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `name` varchar(64) NOT NULL COMMENT '[a-z0-9_-]{1,64} ; préfixe kesh- réservé aux standards',
  `is_standard` tinyint(1) NOT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_mcp_prompts_company_name` (`company_id`,`name`),
  CONSTRAINT `fk_mcp_prompts_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `chk_mcp_prompts_name` CHECK (`name` collate utf8mb4_nopad_bin regexp '^[a-z0-9_-]{1,64}\\z'),
  CONSTRAINT `chk_mcp_prompts_reserved` CHECK (`is_standard` <> 0 and `name` collate utf8mb4_nopad_bin like 'kesh-%' or `is_standard` = 0 and `name` collate utf8mb4_nopad_bin  not like 'kesh%')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `mcp_sends`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `mcp_sends` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `mcp_key_id` bigint(20) NOT NULL,
  `tool_name` varchar(64) NOT NULL,
  `state` varchar(16) NOT NULL COMMENT 'pending | approved | refused — « échu » est dérivé, jamais écrit',
  `summary` text DEFAULT NULL COMMENT 'Résumé de la demande, montré à l''écran, jamais envoyé',
  `content` mediumtext DEFAULT NULL COMMENT 'Texte rendu visible ; remplacé à la validation modifiée ; NULL si refusé ou purgé',
  `modified` tinyint(1) NOT NULL,
  `expires_at` datetime(3) NOT NULL,
  `decided_at` datetime(3) DEFAULT NULL,
  `decided_by_user_id` bigint(20) DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  PRIMARY KEY (`id`),
  KEY `fk_mcp_sends_decided_by` (`decided_by_user_id`),
  KEY `idx_mcp_sends_key` (`mcp_key_id`,`state`,`expires_at`),
  KEY `idx_mcp_sends_company` (`company_id`,`created_at`),
  CONSTRAINT `fk_mcp_sends_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_mcp_sends_decided_by` FOREIGN KEY (`decided_by_user_id`) REFERENCES `users` (`id`),
  CONSTRAINT `fk_mcp_sends_key` FOREIGN KEY (`mcp_key_id`) REFERENCES `mcp_keys` (`id`),
  CONSTRAINT `chk_mcp_sends_state` CHECK (`state` collate utf8mb4_nopad_bin in ('pending','approved','refused')),
  CONSTRAINT `chk_mcp_sends_decision` CHECK (`decided_at` is null = (`decided_by_user_id` is null) and `state` = 'pending' = (`decided_at` is null)),
  CONSTRAINT `chk_mcp_sends_refused_empty` CHECK (`state` <> 'refused' or `content` is null and `summary` is null),
  CONSTRAINT `chk_mcp_sends_modified` CHECK (`state` = 'approved' or `modified` = 0),
  CONSTRAINT `chk_mcp_sends_tool` CHECK (char_length(`tool_name`) between 1 and 64)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `mcp_server_settings`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `mcp_server_settings` (
  `company_id` bigint(20) NOT NULL,
  `enabled` tinyint(1) NOT NULL DEFAULT 0,
  `address_filter_enabled` tinyint(1) NOT NULL DEFAULT 1,
  `allowed_networks` longtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL CHECK (json_valid(`allowed_networks`)),
  `trusted_proxies` longtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL CHECK (json_valid(`trusted_proxies`)),
  `allowed_origins` longtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL CHECK (json_valid(`allowed_origins`)),
  `version` int(11) NOT NULL DEFAULT 1,
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`company_id`),
  CONSTRAINT `fk_mcp_server_settings_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `chk_mcp_settings_networks` CHECK (json_valid(`allowed_networks`) and json_type(`allowed_networks`) = 'ARRAY'),
  CONSTRAINT `chk_mcp_settings_proxies` CHECK (json_valid(`trusted_proxies`) and json_type(`trusted_proxies`) = 'ARRAY'),
  CONSTRAINT `chk_mcp_settings_origins` CHECK (json_valid(`allowed_origins`) and json_type(`allowed_origins`) = 'ARRAY')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `onboarding_state`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `onboarding_state` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `singleton` tinyint(1) NOT NULL DEFAULT 1 COMMENT 'Sentinelle UNIQUE — garantit une seule row',
  `step_completed` int(11) NOT NULL DEFAULT 0 COMMENT '0=pas commencé, 1=langue choisie, 2=mode choisi, 3=chemin choisi (démo ou prod), 4-10 réservés Chemin B (story 2-3)',
  `is_demo` tinyint(1) NOT NULL DEFAULT 0,
  `ui_mode` varchar(10) DEFAULT NULL COMMENT 'guided|expert — NULL tant que pas choisi',
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_onboarding_singleton` (`singleton`),
  CONSTRAINT `chk_onboarding_step` CHECK (`step_completed` between 0 and 10),
  CONSTRAINT `chk_onboarding_ui_mode` CHECK (`ui_mode` is null or cast(`ui_mode` as char charset binary) in (cast('guided' as char charset binary),cast('expert' as char charset binary))),
  CONSTRAINT `chk_onboarding_singleton` CHECK (`singleton` = 1)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `password_reset_tokens`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `password_reset_tokens` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `user_id` bigint(20) NOT NULL,
  `token_hash` char(64) NOT NULL,
  `expires_at` datetime(3) NOT NULL,
  `used_at` datetime(3) DEFAULT NULL,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_prt_token_hash` (`token_hash`),
  KEY `idx_prt_user` (`user_id`),
  KEY `idx_prt_expires` (`expires_at`),
  CONSTRAINT `fk_prt_user` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `payment_batch_items`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `payment_batch_items` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `payment_batch_id` bigint(20) NOT NULL,
  `supplier_invoice_id` bigint(20) NOT NULL,
  `position` int(11) NOT NULL,
  `end_to_end_id` varchar(35) NOT NULL,
  `amount` decimal(19,4) NOT NULL,
  `released_at` datetime(3) DEFAULT NULL,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_payment_batch_items_batch_invoice` (`payment_batch_id`,`supplier_invoice_id`),
  UNIQUE KEY `uq_payment_batch_items_position` (`payment_batch_id`,`position`),
  KEY `idx_payment_batch_items_invoice` (`supplier_invoice_id`),
  CONSTRAINT `fk_payment_batch_items_batch` FOREIGN KEY (`payment_batch_id`) REFERENCES `payment_batches` (`id`) ON DELETE CASCADE,
  CONSTRAINT `fk_payment_batch_items_supplier_invoice` FOREIGN KEY (`supplier_invoice_id`) REFERENCES `supplier_invoices` (`id`),
  CONSTRAINT `chk_payment_batch_items_amount_positive` CHECK (`amount` > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `payment_batches`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `payment_batches` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `bank_account_id` bigint(20) NOT NULL,
  `status` varchar(16) NOT NULL DEFAULT 'generated',
  `requested_execution_date` date NOT NULL,
  `total_amount` decimal(19,4) NOT NULL DEFAULT 0.0000,
  `msg_id` varchar(35) NOT NULL,
  `payment_info_id` varchar(35) NOT NULL,
  `confirmed_at` datetime(3) DEFAULT NULL,
  `pain001_first_downloaded_at` datetime(3) DEFAULT NULL,
  `pain001_download_tracked` tinyint(1) NOT NULL DEFAULT 0,
  `pain001_xml` mediumtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin DEFAULT NULL,
  `cancel_declaration` varchar(32) DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  KEY `fk_payment_batches_bank_account` (`bank_account_id`),
  KEY `idx_payment_batches_company_status` (`company_id`,`status`),
  KEY `idx_payment_batches_company_date` (`company_id`,`created_at`),
  CONSTRAINT `fk_payment_batches_bank_account` FOREIGN KEY (`bank_account_id`) REFERENCES `bank_accounts` (`id`),
  CONSTRAINT `fk_payment_batches_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `chk_payment_batches_status` CHECK (`status` in ('generated','confirmed','cancelled')),
  CONSTRAINT `chk_payment_batches_total_non_negative` CHECK (`total_amount` >= 0),
  CONSTRAINT `chk_payment_batches_cancel_declaration` CHECK (`cancel_declaration` is null or `cancel_declaration` in ('payments_rejected','debit_on_statement'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `product_prices`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `product_prices` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `product_id` bigint(20) NOT NULL,
  `valid_from` date NOT NULL,
  `unit_price` decimal(19,4) NOT NULL,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_product_prices_product_date` (`product_id`,`valid_from`),
  CONSTRAINT `fk_product_prices_product` FOREIGN KEY (`product_id`) REFERENCES `products` (`id`),
  CONSTRAINT `chk_product_prices_unit_price_range` CHECK (`unit_price` >= 0 and `unit_price` <= 1000000000)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `products`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `products` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `name` varchar(255) NOT NULL,
  `description` varchar(1000) DEFAULT NULL,
  `unit_price` decimal(19,4) NOT NULL,
  `vat_rate` decimal(5,2) NOT NULL,
  `active` tinyint(1) NOT NULL DEFAULT 1,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `default_revenue_account_id` bigint(20) DEFAULT NULL,
  `vat_code_id` bigint(20) DEFAULT NULL COMMENT 'Code TVA proposé à la saisie (défaut suisse), jamais imposé',
  `price_type` varchar(8) NOT NULL DEFAULT 'net' COMMENT 'Type du prix de l''article : net (HT), gross (TTC)',
  `product_type` varchar(32) NOT NULL DEFAULT 'other',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_products_company_name` (`company_id`,`name`),
  KEY `idx_products_company_active` (`company_id`,`active`),
  KEY `idx_products_default_revenue_account` (`default_revenue_account_id`),
  KEY `fk_products_vat_code` (`vat_code_id`),
  FULLTEXT KEY `ft_products_name` (`name`),
  FULLTEXT KEY `ft_products_description` (`description`),
  CONSTRAINT `fk_products_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_products_default_revenue_account` FOREIGN KEY (`default_revenue_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_products_vat_code` FOREIGN KEY (`vat_code_id`) REFERENCES `vat_codes` (`id`),
  CONSTRAINT `chk_products_name_not_empty` CHECK (char_length(trim(`name`)) > 0),
  CONSTRAINT `chk_products_price_non_negative` CHECK (`unit_price` >= 0),
  CONSTRAINT `chk_products_price_upper_bound` CHECK (`unit_price` <= 1000000000),
  CONSTRAINT `chk_products_vat_rate_range` CHECK (`vat_rate` >= 0 and `vat_rate` <= 100),
  CONSTRAINT `chk_products_price_type` CHECK (cast(`price_type` as char charset binary) in (cast('net' as char charset binary),cast('gross' as char charset binary))),
  CONSTRAINT `chk_products_product_type_not_empty` CHECK (char_length(trim(`product_type`)) > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `projects`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `projects` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `parent_id` bigint(20) DEFAULT NULL,
  `code` varchar(32) NOT NULL,
  `name` varchar(150) NOT NULL,
  `description` text DEFAULT NULL,
  `archived` tinyint(1) NOT NULL DEFAULT 0,
  `start_date` date DEFAULT NULL,
  `end_date` date DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 0,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_projects_company_code` (`company_id`,`code`),
  KEY `fk_projects_parent` (`parent_id`),
  KEY `idx_projects_company_parent` (`company_id`,`parent_id`),
  KEY `idx_projects_company_archived` (`company_id`,`archived`),
  CONSTRAINT `fk_projects_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_projects_parent` FOREIGN KEY (`parent_id`) REFERENCES `projects` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `reconciliation_rules`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `reconciliation_rules` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `label` varchar(120) NOT NULL,
  `match_type` enum('counterparty_contains','counterparty_exact','reference_contains','iban_exact') NOT NULL,
  `match_value` varchar(255) NOT NULL,
  `counterparty_account_id` bigint(20) NOT NULL,
  `priority` int(11) NOT NULL DEFAULT 100,
  `active` tinyint(1) NOT NULL DEFAULT 1,
  `applied_count` bigint(20) NOT NULL DEFAULT 0,
  `last_applied_at` datetime(3) DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `active_uniq` varchar(255) GENERATED ALWAYS AS (if(`active`,`match_value`,NULL)) VIRTUAL,
  `default_project_id` bigint(20) DEFAULT NULL,
  `provider_type` varchar(64) DEFAULT NULL COMMENT 'Filtre facultatif : type de la transaction chez le prestataire',
  `counterparty_email` varchar(254) DEFAULT NULL COMMENT 'Filtre facultatif : adresse électronique de la contrepartie',
  `direction` varchar(8) DEFAULT NULL COMMENT 'Filtre facultatif : sens de la transaction, credit ou debit',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_reconciliation_rules_match_active` (`company_id`,`match_type`,`active_uniq`),
  KEY `fk_reconciliation_rules_account` (`counterparty_account_id`),
  KEY `idx_reconciliation_rules_company_active_priority` (`company_id`,`active`,`priority`,`id`),
  KEY `idx_reconciliation_rules_default_project` (`default_project_id`),
  CONSTRAINT `fk_reconciliation_rules_account` FOREIGN KEY (`counterparty_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_reconciliation_rules_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_reconciliation_rules_default_project` FOREIGN KEY (`default_project_id`) REFERENCES `projects` (`id`),
  CONSTRAINT `chk_reconciliation_rules_label_non_empty` CHECK (char_length(trim(`label`)) > 0),
  CONSTRAINT `chk_reconciliation_rules_match_value_non_empty` CHECK (char_length(trim(`match_value`)) > 0),
  CONSTRAINT `chk_reconciliation_rules_priority_range` CHECK (`priority` between 1 and 1000),
  CONSTRAINT `chk_reconciliation_rules_applied_count_positive` CHECK (`applied_count` >= 0),
  CONSTRAINT `chk_reconciliation_rules_filters` CHECK ((`provider_type` is null or char_length(trim(`provider_type`)) > 0) and (`counterparty_email` is null or char_length(trim(`counterparty_email`)) > 0) and (`direction` is null or cast(`direction` as char charset binary) in ('credit','debit')))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `refresh_tokens`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `refresh_tokens` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `user_id` bigint(20) NOT NULL,
  `token` char(36) NOT NULL COMMENT 'UUID v4 opaque',
  `expires_at` datetime(3) NOT NULL,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `revoked_at` datetime(3) DEFAULT NULL,
  `revoked_reason` varchar(32) DEFAULT NULL,
  `remember_device` tinyint(1) NOT NULL DEFAULT 0,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_refresh_tokens_token` (`token`),
  KEY `idx_refresh_tokens_user_id` (`user_id`),
  KEY `idx_refresh_tokens_expires_at` (`expires_at`),
  CONSTRAINT `fk_refresh_tokens_user` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`) ON DELETE CASCADE,
  CONSTRAINT `chk_refresh_tokens_token_format` CHECK (`token` regexp '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'),
  CONSTRAINT `chk_refresh_tokens_revoked_reason` CHECK (`revoked_reason` in ('logout','rotation','password_change','admin_disable','theft_detected'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `supplier_invoice_lines`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `supplier_invoice_lines` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `supplier_invoice_id` bigint(20) NOT NULL,
  `position` int(11) NOT NULL,
  `description` varchar(1000) NOT NULL,
  `quantity` decimal(19,4) NOT NULL,
  `unit_price` decimal(19,4) NOT NULL,
  `vat_rate` decimal(5,2) NOT NULL,
  `line_total` decimal(19,4) NOT NULL,
  `expense_account_id` bigint(20) NOT NULL,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `vat_code_id` bigint(20) DEFAULT NULL COMMENT 'Code TVA de la ligne',
  `vat_amount` decimal(19,4) DEFAULT NULL COMMENT 'TVA facturée saisie (positive)',
  `declared_base_amount` decimal(19,4) DEFAULT NULL COMMENT 'Base déclarée d''une ligne de TVA seule (TVA d''importation)',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_supplier_invoice_lines_position` (`supplier_invoice_id`,`position`),
  KEY `fk_supplier_invoice_lines_expense_account` (`expense_account_id`),
  KEY `idx_supplier_invoice_lines_invoice` (`supplier_invoice_id`),
  KEY `fk_supplier_invoice_lines_vat_code` (`vat_code_id`),
  CONSTRAINT `fk_supplier_invoice_lines_expense_account` FOREIGN KEY (`expense_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_supplier_invoice_lines_invoice` FOREIGN KEY (`supplier_invoice_id`) REFERENCES `supplier_invoices` (`id`) ON DELETE CASCADE,
  CONSTRAINT `fk_supplier_invoice_lines_vat_code` FOREIGN KEY (`vat_code_id`) REFERENCES `vat_codes` (`id`),
  CONSTRAINT `chk_supplier_invoice_lines_quantity_positive` CHECK (`quantity` > 0),
  CONSTRAINT `chk_supplier_invoice_lines_unit_price_positive` CHECK (`unit_price` > 0),
  CONSTRAINT `chk_supplier_invoice_lines_vat_rate_range` CHECK (`vat_rate` >= 0 and `vat_rate` <= 100),
  CONSTRAINT `chk_supplier_invoice_lines_line_total_positive` CHECK (`line_total` > 0),
  CONSTRAINT `chk_supplier_invoice_lines_description_not_empty` CHECK (char_length(trim(`description`)) > 0),
  CONSTRAINT `chk_supplier_invoice_lines_vat_amount` CHECK (`vat_amount` is null or `vat_amount` >= 0),
  CONSTRAINT `chk_supplier_invoice_lines_declared_base` CHECK (`declared_base_amount` is null or `declared_base_amount` > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `supplier_invoices`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `supplier_invoices` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `contact_id` bigint(20) NOT NULL,
  `supplier_invoice_number` varchar(64) DEFAULT NULL,
  `internal_number` varchar(64) DEFAULT NULL,
  `status` varchar(16) NOT NULL DEFAULT 'open',
  `invoice_date` date NOT NULL,
  `due_date` date DEFAULT NULL,
  `total_amount` decimal(19,4) NOT NULL DEFAULT 0.0000,
  `creditor_iban` varchar(34) DEFAULT NULL,
  `creditor_qr_iban` varchar(34) DEFAULT NULL,
  `payment_reference` varchar(64) DEFAULT NULL,
  `expected_payment_amount` decimal(19,4) DEFAULT NULL,
  `purchase_journal_entry_id` bigint(20) DEFAULT NULL,
  `settlement_type` varchar(20) DEFAULT NULL,
  `settlement_bank_account_id` bigint(20) DEFAULT NULL,
  `settlement_account_id` bigint(20) DEFAULT NULL,
  `settlement_journal_entry_id` bigint(20) DEFAULT NULL,
  `paid_at` datetime(3) DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `project_id` bigint(20) DEFAULT NULL,
  `settlement_journal_entry_line_id` bigint(20) DEFAULT NULL COMMENT 'Ligne de dette de ce règlement dans une écriture groupée ; NULL = règlement unitaire',
  `prices_include_vat` tinyint(1) NOT NULL DEFAULT 0 COMMENT 'Convention de saisie des prix : 1 = TTC, 0 = HT',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_supplier_invoices_internal_number` (`company_id`,`internal_number`),
  UNIQUE KEY `uq_supplier_invoices_settlement_line` (`settlement_journal_entry_line_id`),
  KEY `fk_supplier_invoices_purchase_je` (`purchase_journal_entry_id`),
  KEY `fk_supplier_invoices_settlement_bank` (`settlement_bank_account_id`),
  KEY `fk_supplier_invoices_settlement_account` (`settlement_account_id`),
  KEY `fk_supplier_invoices_settlement_je` (`settlement_journal_entry_id`),
  KEY `idx_supplier_invoices_company_status` (`company_id`,`status`),
  KEY `idx_supplier_invoices_company_date` (`company_id`,`invoice_date`),
  KEY `idx_supplier_invoices_contact` (`contact_id`),
  KEY `idx_supplier_invoices_project` (`project_id`),
  CONSTRAINT `fk_supplier_invoices_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_supplier_invoices_contact` FOREIGN KEY (`contact_id`) REFERENCES `contacts` (`id`),
  CONSTRAINT `fk_supplier_invoices_project` FOREIGN KEY (`project_id`) REFERENCES `projects` (`id`),
  CONSTRAINT `fk_supplier_invoices_purchase_je` FOREIGN KEY (`purchase_journal_entry_id`) REFERENCES `journal_entries` (`id`),
  CONSTRAINT `fk_supplier_invoices_settlement_account` FOREIGN KEY (`settlement_account_id`) REFERENCES `accounts` (`id`),
  CONSTRAINT `fk_supplier_invoices_settlement_bank` FOREIGN KEY (`settlement_bank_account_id`) REFERENCES `bank_accounts` (`id`),
  CONSTRAINT `fk_supplier_invoices_settlement_je` FOREIGN KEY (`settlement_journal_entry_id`) REFERENCES `journal_entries` (`id`),
  CONSTRAINT `fk_supplier_invoices_settlement_line` FOREIGN KEY (`settlement_journal_entry_line_id`) REFERENCES `journal_entry_lines` (`id`),
  CONSTRAINT `chk_supplier_invoices_settlement_type` CHECK (`settlement_type` is null or `settlement_type` in ('bank_transfer','internal_account')),
  CONSTRAINT `chk_supplier_invoices_total_non_negative` CHECK (`total_amount` >= 0),
  CONSTRAINT `chk_supplier_invoices_paid_has_settlement` CHECK (`status` <> 'paid' or `settlement_journal_entry_id` is not null and `paid_at` is not null and `settlement_type` is not null),
  CONSTRAINT `chk_supplier_invoices_status_v2` CHECK (`status` in ('draft','open','paid','cancelled')),
  CONSTRAINT `chk_supplier_invoices_entry_iff_not_draft` CHECK (`status` = 'draft' = (`purchase_journal_entry_id` is null)),
  CONSTRAINT `chk_supplier_invoices_draft_without_settlement` CHECK (`status` <> 'draft' or `settlement_type` is null and `settlement_bank_account_id` is null and `settlement_account_id` is null and `settlement_journal_entry_id` is null and `paid_at` is null),
  CONSTRAINT `chk_supplier_invoices_settlement_line` CHECK (`settlement_journal_entry_line_id` is null or `settlement_journal_entry_id` is not null)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `users`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `users` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `username` varchar(64) NOT NULL,
  `password_hash` varchar(512) NOT NULL COMMENT 'Argon2id — format PHC string (jusqu''à 512 chars pour supporter les paramètres custom)',
  `role` varchar(20) NOT NULL COMMENT 'Admin|Comptable|Consultation',
  `active` tinyint(1) NOT NULL DEFAULT 1,
  `version` int(11) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `company_id` bigint(20) NOT NULL,
  `email` varchar(255) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_users_username` (`username`),
  KEY `idx_users_company_id` (`company_id`),
  KEY `idx_users_email` (`email`),
  CONSTRAINT `fk_users_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`) ON DELETE CASCADE,
  CONSTRAINT `chk_users_role` CHECK (cast(`role` as char charset binary) in (cast('Admin' as char charset binary),cast('Comptable' as char charset binary),cast('Consultation' as char charset binary))),
  CONSTRAINT `chk_users_username_nonempty` CHECK (char_length(trim(`username`)) > 0),
  CONSTRAINT `chk_users_password_hash_len` CHECK (octet_length(`password_hash`) >= 20)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `vat_activities`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `vat_activities` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `activity_number` varchar(5) NOT NULL COMMENT 'activityID eCH-0217 : cinq chiffres, ou T + quatre chiffres',
  `label` varchar(128) NOT NULL,
  `active` tinyint(1) NOT NULL DEFAULT 1,
  `version` int(11) NOT NULL DEFAULT 0,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_vat_activities_company_number` (`company_id`,`activity_number`),
  KEY `idx_vat_activities_company_active` (`company_id`,`active`),
  CONSTRAINT `fk_vat_activities_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `chk_vat_activities_number` CHECK (cast(`activity_number` as char charset binary) regexp '^([0-9]{5}|T[0-9]{4})$'),
  CONSTRAINT `chk_vat_activities_label_not_empty` CHECK (char_length(trim(`label`)) > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `vat_code_equivalences`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `vat_code_equivalences` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `code_id` bigint(20) NOT NULL,
  `method` varchar(16) NOT NULL COMMENT 'effective, net_tax_rate, flat_rate',
  `equivalent_code_id` bigint(20) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_vat_code_equivalences_code_method` (`code_id`,`method`),
  KEY `fk_vat_code_equivalences_equivalent` (`equivalent_code_id`),
  CONSTRAINT `fk_vat_code_equivalences_code` FOREIGN KEY (`code_id`) REFERENCES `vat_codes` (`id`) ON DELETE CASCADE,
  CONSTRAINT `fk_vat_code_equivalences_equivalent` FOREIGN KEY (`equivalent_code_id`) REFERENCES `vat_codes` (`id`),
  CONSTRAINT `chk_vat_code_equivalences_method` CHECK (cast(`method` as char charset binary) in (cast('effective' as char charset binary),cast('net_tax_rate' as char charset binary),cast('flat_rate' as char charset binary))),
  CONSTRAINT `chk_vat_code_equivalences_not_self` CHECK (`code_id` <> `equivalent_code_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `vat_codes`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `vat_codes` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `code` varchar(16) NOT NULL COMMENT 'Code court, unique par société (collation insensible à la casse)',
  `label` varchar(128) NOT NULL COMMENT 'Libellé ou clé i18n (vat-code-std-…) pour le jeu suisse',
  `kind` varchar(16) NOT NULL COMMENT 'sale, purchase, acquisition, outside, correction',
  `form_box` smallint(6) DEFAULT NULL COMMENT 'Chiffre du formulaire AFC ; NULL = vente imposable (chiffre déduit du taux)',
  `rate_category` varchar(32) DEFAULT NULL COMMENT 'Catégorie datée de vat_rates ; NULL = régime sans taux',
  `valid_effective` tinyint(1) NOT NULL DEFAULT 0,
  `valid_net_tax_rate` tinyint(1) NOT NULL DEFAULT 0,
  `valid_flat_rate` tinyint(1) NOT NULL DEFAULT 0,
  `deductible_pct` decimal(5,2) NOT NULL DEFAULT 100.00 COMMENT 'Part déductible (impôt préalable, acquisitions)',
  `active` tinyint(1) NOT NULL DEFAULT 1,
  `version` int(11) NOT NULL DEFAULT 0,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `jurisdiction` char(2) NOT NULL DEFAULT 'CH' COMMENT 'Juridiction du code (ISO 3166-1 alpha-2) : CH = décompte suisse',
  `reverse_charge` tinyint(1) NOT NULL DEFAULT 0 COMMENT 'Autoliquidation par le preneur : propose la case de la facture',
  `activity_id` bigint(20) DEFAULT NULL COMMENT 'Activité dont le taux net de l''année sert au décompte ; le taux de la ligne reste le taux légal de rate_category (code d''activité) ; NULL hors TDFN et taux forfaitaire',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_vat_codes_company_code` (`company_id`,`code`),
  KEY `idx_vat_codes_company_active` (`company_id`,`active`),
  KEY `idx_vat_codes_activity` (`activity_id`),
  CONSTRAINT `fk_vat_codes_activity` FOREIGN KEY (`activity_id`) REFERENCES `vat_activities` (`id`),
  CONSTRAINT `fk_vat_codes_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `chk_vat_codes_code_not_empty` CHECK (char_length(trim(`code`)) > 0),
  CONSTRAINT `chk_vat_codes_label_not_empty` CHECK (char_length(trim(`label`)) > 0),
  CONSTRAINT `chk_vat_codes_kind` CHECK (cast(`kind` as char charset binary) in (cast('sale' as char charset binary),cast('purchase' as char charset binary),cast('acquisition' as char charset binary),cast('outside' as char charset binary),cast('correction' as char charset binary))),
  CONSTRAINT `chk_vat_codes_form_box` CHECK (`form_box` is null or `form_box` between 100 and 999),
  CONSTRAINT `chk_vat_codes_rate_category` CHECK (`rate_category` is null or char_length(trim(`rate_category`)) > 0),
  CONSTRAINT `chk_vat_codes_methods` CHECK (`valid_effective` <> 0 or `valid_net_tax_rate` <> 0 or `valid_flat_rate` <> 0),
  CONSTRAINT `chk_vat_codes_deductible_pct` CHECK (`deductible_pct` >= 0 and `deductible_pct` <= 100),
  CONSTRAINT `chk_vat_codes_jurisdiction` CHECK (cast(`jurisdiction` as char charset binary) regexp '^[A-Z]{2}$')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `vat_instalments`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `vat_instalments` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `year` smallint(6) NOT NULL COMMENT 'Année de TVA (civile) que l''acompte concerne',
  `sequence` tinyint(4) NOT NULL COMMENT 'Numéro de l''acompte dans l''année (1 à 3)',
  `due_date` date NOT NULL COMMENT 'Échéance facturée par l''administration fiscale',
  `amount` decimal(19,4) NOT NULL COMMENT 'Montant facturé, toujours positif',
  `rf_reference` varchar(25) DEFAULT NULL COMMENT 'Référence de paiement RF normalisée',
  `payment_entry_id` bigint(20) DEFAULT NULL COMMENT 'Écriture de paiement posée par le rapprochement bancaire',
  `note` varchar(500) DEFAULT NULL COMMENT 'Note libre',
  `version` int(11) NOT NULL DEFAULT 0 COMMENT 'Verrou optimiste',
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `created_by` bigint(20) NOT NULL,
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_vat_instalments_slot` (`company_id`,`year`,`sequence`),
  UNIQUE KEY `uq_vat_instalments_payment_entry` (`payment_entry_id`),
  KEY `fk_vat_instalments_created_by` (`created_by`),
  KEY `idx_vat_instalments_company_due` (`company_id`,`due_date`),
  CONSTRAINT `fk_vat_instalments_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_vat_instalments_created_by` FOREIGN KEY (`created_by`) REFERENCES `users` (`id`),
  CONSTRAINT `fk_vat_instalments_payment_entry` FOREIGN KEY (`payment_entry_id`) REFERENCES `journal_entries` (`id`),
  CONSTRAINT `chk_vat_instalments_year` CHECK (`year` between 1000 and 9999),
  CONSTRAINT `chk_vat_instalments_sequence` CHECK (`sequence` between 1 and 3),
  CONSTRAINT `chk_vat_instalments_amount` CHECK (`amount` > 0),
  CONSTRAINT `chk_vat_instalments_rf_reference` CHECK (`rf_reference` is null or cast(`rf_reference` as char charset binary) regexp '^RF[0-9]{2}[0-9A-Z]{1,21}$'),
  CONSTRAINT `chk_vat_instalments_note` CHECK (`note` is null or char_length(trim(`note`)) > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `vat_net_rates`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `vat_net_rates` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `activity_id` bigint(20) NOT NULL,
  `year` smallint(6) NOT NULL COMMENT 'Année civile, comme vat_years',
  `method` varchar(16) NOT NULL COMMENT 'net_tax_rate, flat_rate',
  `rate` decimal(5,2) NOT NULL COMMENT 'Taux en pour-cent, tel que l''AFC l''applique',
  `own_rate` tinyint(1) NOT NULL DEFAULT 1 COMMENT 'Taux propre de l''activité (C-0-8)',
  `granted_on` date DEFAULT NULL,
  `afc_reference` varchar(64) DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 0,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_vat_net_rates_activity_year` (`activity_id`,`year`),
  KEY `idx_vat_net_rates_company_year` (`company_id`,`year`),
  CONSTRAINT `fk_vat_net_rates_activity` FOREIGN KEY (`activity_id`) REFERENCES `vat_activities` (`id`),
  CONSTRAINT `fk_vat_net_rates_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `chk_vat_net_rates_year` CHECK (`year` between 1000 and 9999),
  CONSTRAINT `chk_vat_net_rates_method` CHECK (cast(`method` as char charset binary) in (cast('net_tax_rate' as char charset binary),cast('flat_rate' as char charset binary))),
  CONSTRAINT `chk_vat_net_rates_rate` CHECK (`rate` > 0 and `rate` <= 100),
  CONSTRAINT `chk_vat_net_rates_afc_reference` CHECK (`afc_reference` is null or char_length(trim(`afc_reference`)) > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `vat_rates`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `vat_rates` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `label` varchar(64) NOT NULL,
  `rate` decimal(5,2) NOT NULL,
  `valid_from` date NOT NULL,
  `valid_to` date DEFAULT NULL,
  `active` tinyint(1) NOT NULL DEFAULT 1,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `version` int(11) NOT NULL DEFAULT 0,
  `category` varchar(32) NOT NULL DEFAULT 'custom',
  `jurisdiction` char(2) NOT NULL DEFAULT 'CH' COMMENT 'Juridiction du taux (ISO 3166-1 alpha-2) : CH = décompte suisse',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_vat_rates_company_jurisdiction_rate_valid_from` (`company_id`,`jurisdiction`,`rate`,`valid_from`),
  KEY `idx_vat_rates_company_active` (`company_id`,`active`),
  KEY `idx_vat_rates_company_category_active` (`company_id`,`category`,`active`),
  CONSTRAINT `fk_vat_rates_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `chk_vat_rates_rate_range` CHECK (`rate` >= 0 and `rate` <= 100),
  CONSTRAINT `chk_vat_rates_label_not_empty` CHECK (char_length(trim(`label`)) > 0),
  CONSTRAINT `chk_vat_rates_dates` CHECK (`valid_to` is null or `valid_to` > `valid_from`),
  CONSTRAINT `chk_vat_rates_category_not_empty` CHECK (char_length(trim(`category`)) > 0),
  CONSTRAINT `chk_vat_rates_jurisdiction` CHECK (cast(`jurisdiction` as char charset binary) regexp '^[A-Z]{2}$')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `vat_registrations`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `vat_registrations` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `registered_from` date NOT NULL COMMENT 'Premier jour assujetti',
  `registered_to` date DEFAULT NULL COMMENT 'Dernier jour assujetti, inclus ; NULL = en cours',
  `vat_number` varchar(20) NOT NULL COMMENT 'Numéro TVA normalisé : CHE + 9 chiffres pour CH',
  `version` int(11) NOT NULL DEFAULT 0,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `jurisdiction` char(2) NOT NULL DEFAULT 'CH' COMMENT 'Juridiction de l''inscription (ISO 3166-1 alpha-2) : CH = registre suisse',
  `scheme` varchar(20) NOT NULL DEFAULT 'domestic' COMMENT 'Régime : domestic, oss_union, oss_non_union, ioss, foreign_domestic',
  PRIMARY KEY (`id`),
  KEY `idx_vat_registrations_company_from` (`company_id`,`registered_from`),
  CONSTRAINT `fk_vat_registrations_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `chk_vat_registrations_range` CHECK (`registered_to` is null or `registered_to` >= `registered_from`),
  CONSTRAINT `chk_vat_registrations_jurisdiction` CHECK (cast(`jurisdiction` as char charset binary) regexp '^[A-Z]{2}$'),
  CONSTRAINT `chk_vat_registrations_scheme` CHECK (cast(`scheme` as char charset binary) regexp '^[a-z][a-z_]{0,19}$'),
  CONSTRAINT `chk_vat_registrations_vat_number` CHECK (cast(`jurisdiction` as char charset binary) = cast('CH' as char charset binary) and cast(`vat_number` as char charset binary) regexp '^CHE[0-9]{9}$' or cast(`jurisdiction` as char charset binary) <> cast('CH' as char charset binary) and cast(`vat_number` as char charset binary) regexp '^[A-Z0-9]{2,20}$')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `vat_return_documents`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `vat_return_documents` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `vat_return_id` bigint(20) NOT NULL,
  `company_id` bigint(20) NOT NULL,
  `kind` varchar(16) NOT NULL COMMENT 'xml_sent, portal_pdf, other',
  `storage_path` varchar(512) NOT NULL COMMENT 'Chemin relatif au dossier des documents : <sha256>.<ext>',
  `original_filename` varchar(255) NOT NULL,
  `mime_type` varchar(100) NOT NULL,
  `size_bytes` bigint(20) NOT NULL,
  `sha256` char(64) NOT NULL,
  `uploaded_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `uploaded_by` bigint(20) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_vat_return_documents_sha256` (`vat_return_id`,`sha256`),
  KEY `fk_vat_return_documents_company` (`company_id`),
  KEY `fk_vat_return_documents_uploaded_by` (`uploaded_by`),
  CONSTRAINT `fk_vat_return_documents_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_vat_return_documents_return` FOREIGN KEY (`vat_return_id`) REFERENCES `vat_returns` (`id`),
  CONSTRAINT `fk_vat_return_documents_uploaded_by` FOREIGN KEY (`uploaded_by`) REFERENCES `users` (`id`),
  CONSTRAINT `chk_vat_return_documents_kind` CHECK (cast(`kind` as char charset binary) in (cast('xml_sent' as char charset binary),cast('portal_pdf' as char charset binary),cast('other' as char charset binary))),
  CONSTRAINT `chk_vat_return_documents_storage_path` CHECK (char_length(trim(`storage_path`)) > 0),
  CONSTRAINT `chk_vat_return_documents_filename` CHECK (char_length(trim(`original_filename`)) > 0),
  CONSTRAINT `chk_vat_return_documents_size` CHECK (`size_bytes` >= 0),
  CONSTRAINT `chk_vat_return_documents_sha256` CHECK (cast(`sha256` as char charset binary) regexp '^[0-9a-f]{64}$')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `vat_return_lines`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `vat_return_lines` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `vat_return_id` bigint(20) NOT NULL,
  `company_id` bigint(20) NOT NULL,
  `journal_entry_id` bigint(20) NOT NULL COMMENT 'Par valeur, sans clé étrangère',
  `journal_entry_line_id` bigint(20) NOT NULL COMMENT 'Par valeur, sans clé étrangère ; informatif',
  `entry_number` bigint(20) NOT NULL,
  `entry_date` date NOT NULL,
  `account_id` bigint(20) NOT NULL COMMENT 'Par valeur, sans clé étrangère',
  `account_number` varchar(32) NOT NULL,
  `vat_code_id` bigint(20) NOT NULL COMMENT 'Par valeur, sans clé étrangère',
  `vat_code` varchar(32) NOT NULL,
  `rate_category` varchar(32) DEFAULT NULL,
  `vat_role` varchar(16) NOT NULL,
  `line_amount` decimal(19,4) NOT NULL COMMENT 'Montant signé de la ligne d''écriture, débit − crédit',
  `form_box` smallint(6) DEFAULT NULL COMMENT 'Chiffre du décompte ; NULL = ligne comptée sans contribution',
  `rate` decimal(5,2) DEFAULT NULL,
  `amount` decimal(19,4) NOT NULL COMMENT 'Somme des contributions impôt à (chiffre, taux)',
  `base_amount` decimal(19,4) NOT NULL COMMENT 'Somme des contributions base à (chiffre, taux)',
  PRIMARY KEY (`id`),
  KEY `fk_vat_return_lines_return` (`vat_return_id`),
  KEY `idx_vat_return_lines_company_entry` (`company_id`,`journal_entry_id`),
  KEY `idx_vat_return_lines_company_category_date` (`company_id`,`rate_category`,`entry_date`),
  CONSTRAINT `fk_vat_return_lines_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_vat_return_lines_return` FOREIGN KEY (`vat_return_id`) REFERENCES `vat_returns` (`id`),
  CONSTRAINT `chk_vat_return_lines_vat_role` CHECK (cast(`vat_role` as char charset binary) in (cast('base' as char charset binary),cast('tax' as char charset binary),cast('base_deferred' as char charset binary),cast('tax_deferred' as char charset binary))),
  CONSTRAINT `chk_vat_return_lines_form_box` CHECK (`form_box` is null or `form_box` between 100 and 999),
  CONSTRAINT `chk_vat_return_lines_no_box` CHECK (`form_box` is not null or `rate` is null and `amount` = 0 and `base_amount` = 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `vat_return_settlement_cancellations`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `vat_return_settlement_cancellations` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `vat_return_id` bigint(20) NOT NULL,
  `journal_entry_id` bigint(20) NOT NULL COMMENT 'Écriture de décompte annulée',
  `reversal_entry_id` bigint(20) NOT NULL COMMENT 'Sa contre-passation',
  `cancelled_at` datetime(3) NOT NULL COMMENT 'Horloge de l''application',
  `cancelled_by` bigint(20) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_vat_return_settlement_cancellations_entry` (`journal_entry_id`),
  UNIQUE KEY `uq_vat_return_settlement_cancellations_reversal` (`reversal_entry_id`),
  KEY `fk_vat_return_settlement_cancellations_return` (`vat_return_id`),
  KEY `fk_vat_return_settlement_cancellations_cancelled_by` (`cancelled_by`),
  KEY `idx_vat_return_settlement_cancellations_return` (`company_id`,`vat_return_id`),
  CONSTRAINT `fk_vat_return_settlement_cancellations_cancelled_by` FOREIGN KEY (`cancelled_by`) REFERENCES `users` (`id`),
  CONSTRAINT `fk_vat_return_settlement_cancellations_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_vat_return_settlement_cancellations_entry` FOREIGN KEY (`journal_entry_id`) REFERENCES `journal_entries` (`id`),
  CONSTRAINT `fk_vat_return_settlement_cancellations_return` FOREIGN KEY (`vat_return_id`) REFERENCES `vat_returns` (`id`),
  CONSTRAINT `fk_vat_return_settlement_cancellations_reversal` FOREIGN KEY (`reversal_entry_id`) REFERENCES `journal_entries` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `vat_returns`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `vat_returns` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `year` smallint(6) NOT NULL COMMENT 'Année de TVA (civile)',
  `period` smallint(6) NOT NULL COMMENT 'Numéro de la période dans l''année ; 0 = concordance annuelle',
  `period_start` date NOT NULL COMMENT 'Premier jour calendaire de la période',
  `period_end` date NOT NULL COMMENT 'Dernier jour calendaire de la période, inclus',
  `kind` varchar(16) NOT NULL COMMENT 'initial, correction, annual',
  `revision` int(11) NOT NULL COMMENT 'Numéro de version du décompte de la période (1, 2, …)',
  `status` varchar(16) NOT NULL COMMENT 'draft, filed, reopened, superseded',
  `method` varchar(16) NOT NULL COMMENT 'effective, net_tax_rate, flat_rate',
  `periodicity` varchar(16) NOT NULL COMMENT 'monthly, quarterly, half_yearly, yearly',
  `consideration` varchar(16) NOT NULL COMMENT 'agreed, received',
  `figures` longtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL COMMENT 'Instantané des chiffres du décompte (format versionné)' CHECK (json_valid(`figures`)),
  `rounding_5ct` tinyint(1) NOT NULL,
  `xml_sha256` char(64) DEFAULT NULL COMMENT 'Empreinte du XML déposé',
  `rf_reference` varchar(25) DEFAULT NULL COMMENT 'Référence de paiement RF normalisée (écrite hors de l''Epic 84)',
  `amount_due` decimal(19,4) DEFAULT NULL COMMENT 'Montant confirmé, dû positif, remboursement négatif (hors de l''Epic 84)',
  `filed_at` datetime(3) DEFAULT NULL,
  `filed_by` bigint(20) DEFAULT NULL,
  `supersedes_id` bigint(20) DEFAULT NULL COMMENT 'Version remplacée par celle-ci',
  `settlement_entry_id` bigint(20) DEFAULT NULL COMMENT 'Écriture de règlement (hors de l''Epic 84)',
  `payment_entry_id` bigint(20) DEFAULT NULL COMMENT 'Écriture de paiement rapprochée (tva4b-4)',
  `reopened_at` datetime(3) DEFAULT NULL,
  `reopened_by` bigint(20) DEFAULT NULL,
  `reopen_reason` varchar(500) DEFAULT NULL,
  `version` int(11) NOT NULL DEFAULT 0,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `created_by` bigint(20) NOT NULL,
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  `current_slot` varchar(8) GENERATED ALWAYS AS (case when `status` in ('filed','reopened') then 'current' when `status` = 'draft' then 'draft' else NULL end) VIRTUAL COMMENT 'Unicité partielle : une version courante et un brouillon au plus par période',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_vat_returns_supersedes` (`supersedes_id`),
  UNIQUE KEY `uq_vat_returns_slot` (`company_id`,`year`,`period`,`current_slot`),
  UNIQUE KEY `uq_vat_returns_settlement_entry` (`settlement_entry_id`),
  KEY `fk_vat_returns_filed_by` (`filed_by`),
  KEY `fk_vat_returns_reopened_by` (`reopened_by`),
  KEY `fk_vat_returns_created_by` (`created_by`),
  KEY `idx_vat_returns_company_status_period` (`company_id`,`status`,`period_start`,`period_end`),
  KEY `idx_vat_returns_payment_entry` (`payment_entry_id`,`company_id`),
  CONSTRAINT `fk_vat_returns_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_vat_returns_created_by` FOREIGN KEY (`created_by`) REFERENCES `users` (`id`),
  CONSTRAINT `fk_vat_returns_filed_by` FOREIGN KEY (`filed_by`) REFERENCES `users` (`id`),
  CONSTRAINT `fk_vat_returns_payment_entry` FOREIGN KEY (`payment_entry_id`) REFERENCES `journal_entries` (`id`),
  CONSTRAINT `fk_vat_returns_reopened_by` FOREIGN KEY (`reopened_by`) REFERENCES `users` (`id`),
  CONSTRAINT `fk_vat_returns_settlement_entry` FOREIGN KEY (`settlement_entry_id`) REFERENCES `journal_entries` (`id`),
  CONSTRAINT `fk_vat_returns_supersedes` FOREIGN KEY (`supersedes_id`) REFERENCES `vat_returns` (`id`),
  CONSTRAINT `chk_vat_returns_year` CHECK (`year` between 1000 and 9999),
  CONSTRAINT `chk_vat_returns_period` CHECK (`period` between 0 and 12),
  CONSTRAINT `chk_vat_returns_range` CHECK (`period_end` >= `period_start`),
  CONSTRAINT `chk_vat_returns_kind` CHECK (cast(`kind` as char charset binary) in (cast('initial' as char charset binary),cast('correction' as char charset binary),cast('annual' as char charset binary))),
  CONSTRAINT `chk_vat_returns_revision` CHECK (`revision` >= 1),
  CONSTRAINT `chk_vat_returns_status` CHECK (cast(`status` as char charset binary) in (cast('draft' as char charset binary),cast('filed' as char charset binary),cast('reopened' as char charset binary),cast('superseded' as char charset binary))),
  CONSTRAINT `chk_vat_returns_method` CHECK (cast(`method` as char charset binary) in (cast('effective' as char charset binary),cast('net_tax_rate' as char charset binary),cast('flat_rate' as char charset binary))),
  CONSTRAINT `chk_vat_returns_periodicity` CHECK (cast(`periodicity` as char charset binary) in (cast('monthly' as char charset binary),cast('quarterly' as char charset binary),cast('half_yearly' as char charset binary),cast('yearly' as char charset binary))),
  CONSTRAINT `chk_vat_returns_consideration` CHECK (cast(`consideration` as char charset binary) in (cast('agreed' as char charset binary),cast('received' as char charset binary))),
  CONSTRAINT `chk_vat_returns_xml_sha256` CHECK (`xml_sha256` is null or cast(`xml_sha256` as char charset binary) regexp '^[0-9a-f]{64}$'),
  CONSTRAINT `chk_vat_returns_rf_reference` CHECK (`rf_reference` is null or cast(`rf_reference` as char charset binary) regexp '^RF[0-9]{2}[0-9A-Z]{1,21}$'),
  CONSTRAINT `chk_vat_returns_reopen_reason` CHECK (`reopen_reason` is null or char_length(trim(`reopen_reason`)) > 0),
  CONSTRAINT `chk_vat_returns_annual` CHECK (cast(`kind` as char charset binary) = cast('annual' as char charset binary) = (`period` = 0)),
  CONSTRAINT `chk_vat_returns_initial` CHECK (cast(`kind` as char charset binary) <> cast('initial' as char charset binary) or `supersedes_id` is null and `revision` = 1),
  CONSTRAINT `chk_vat_returns_filed` CHECK (if(cast(`status` as char charset binary) = cast('draft' as char charset binary),`filed_at` is null and `filed_by` is null,`filed_at` is not null and `filed_by` is not null)),
  CONSTRAINT `chk_vat_returns_reopened` CHECK (cast(`status` as char charset binary) <> cast('reopened' as char charset binary) or `reopened_at` is not null and `reopened_by` is not null and `reopen_reason` is not null)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
DROP TABLE IF EXISTS `vat_years`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `vat_years` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  `company_id` bigint(20) NOT NULL,
  `year` smallint(6) NOT NULL COMMENT 'Année civile',
  `method` varchar(16) NOT NULL COMMENT 'effective, net_tax_rate, flat_rate',
  `periodicity` varchar(16) NOT NULL COMMENT 'monthly, quarterly, half_yearly, yearly',
  `consideration` varchar(16) NOT NULL COMMENT 'agreed, received',
  `received_authorized_on` date DEFAULT NULL COMMENT 'Autorisation de l''AFC du décompte selon les contre-prestations reçues',
  `afc_reference` varchar(64) DEFAULT NULL,
  `prices_include_vat` tinyint(1) NOT NULL DEFAULT 0 COMMENT 'Convention de saisie, non légale',
  `round_payable_to_5ct` tinyint(1) NOT NULL DEFAULT 0,
  `version` int(11) NOT NULL DEFAULT 0,
  `created_at` datetime(3) NOT NULL DEFAULT current_timestamp(3),
  `updated_at` datetime(3) NOT NULL DEFAULT current_timestamp(3) ON UPDATE current_timestamp(3),
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_vat_years_company_year` (`company_id`,`year`),
  CONSTRAINT `fk_vat_years_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `chk_vat_years_year` CHECK (`year` between 1000 and 9999),
  CONSTRAINT `chk_vat_years_method` CHECK (cast(`method` as char charset binary) in (cast('effective' as char charset binary),cast('net_tax_rate' as char charset binary),cast('flat_rate' as char charset binary))),
  CONSTRAINT `chk_vat_years_periodicity` CHECK (cast(`periodicity` as char charset binary) in (cast('monthly' as char charset binary),cast('quarterly' as char charset binary),cast('half_yearly' as char charset binary),cast('yearly' as char charset binary))),
  CONSTRAINT `chk_vat_years_consideration` CHECK (cast(`consideration` as char charset binary) in (cast('agreed' as char charset binary),cast('received' as char charset binary))),
  CONSTRAINT `chk_vat_years_afc_reference` CHECK (`afc_reference` is null or char_length(trim(`afc_reference`)) > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
/*!40103 SET TIME_ZONE=@OLD_TIME_ZONE */;

/*!40101 SET SQL_MODE=@OLD_SQL_MODE */;
/*!40014 SET FOREIGN_KEY_CHECKS=@OLD_FOREIGN_KEY_CHECKS */;
/*!40014 SET UNIQUE_CHECKS=@OLD_UNIQUE_CHECKS */;
/*!40101 SET CHARACTER_SET_CLIENT=@OLD_CHARACTER_SET_CLIENT */;
/*!40101 SET CHARACTER_SET_RESULTS=@OLD_CHARACTER_SET_RESULTS */;
/*!40101 SET COLLATION_CONNECTION=@OLD_COLLATION_CONNECTION */;
/*!40111 SET SQL_NOTES=@OLD_SQL_NOTES */;


-- Ligne d'installation, RELEVÉE dans la base migrée (jamais codée en dur :
-- chaque bump P2 de kesh_version_min_required la déplace).
INSERT INTO `_kesh_version` (`id`, `kesh_version_min_required`, `kesh_version_last_applied`)
VALUES (1, '0.17.6', '0.1.0');

-- Réglage de la sauvegarde automatique, RELEVÉ dans la base migrée
-- (Story 31-1c : défauts posés par la migration ; dump --no-data).
INSERT INTO `_kesh_backup_schedule` (`id`, `enabled`, `interval_hours`, `retention_count`, `version`)
VALUES (1,1,24,7,1);
