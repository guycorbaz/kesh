-- Non breaking (P1, P3) : ADD COLUMN avec défaut, ADD CONSTRAINT, élargissement
-- de deux CHECK par suppression-repose (précédent : 20261204000001), et
-- remplacement d'une clé unique PAR UNE CLÉ PLUS LARGE (l'ajout d'abord, la
-- suppression ensuite : aucune fenêtre sans clé). `DROP INDEX` et
-- `DROP CONSTRAINT` ne sont pas des opérations listées en P3 ; au fond, tout ce
-- que l'ancienne clé `(company_id, rate, valid_from)` admettait, la nouvelle
-- `(company_id, jurisdiction, rate, valid_from)` l'admet, `jurisdiction` valant
-- `CH` partout. Le SEUL cas de P3 à la lettre est le MODIFY COLUMN vat_number :
--
-- breaking-skip-bump: VARCHAR(12) élargi à VARCHAR(20), même type, NOT NULL et valeurs inchangés ; un binaire antérieur lit et écrit les mêmes numéros (et ne démarre de toute façon pas sur une base migrée, migration inconnue de sqlx)
--
-- kesh_version_min_required inchangé, aucun bump Cargo (P2, P2-bis). Le retour à
-- la version précédente passe par la sauvegarde d'avant la mise à jour, ou par le
-- SQL qui défait la migration (seulement si aucune ligne étrangère n'existe, et
-- si aucun compte ne porte un rôle de TVA étrangère) :
--
--   ALTER TABLE accounts DROP CONSTRAINT chk_accounts_role;
--   ALTER TABLE accounts ADD CONSTRAINT chk_accounts_role CHECK (
--       role IS NULL OR BINARY role IN (BINARY 'Receivable', BINARY 'DefaultRevenue',
--       BINARY 'Payable', BINARY 'VatRecoverable', BINARY 'VatPayable',
--       BINARY 'VatSettlement', BINARY 'EquityCapital', BINARY 'EquityOther',
--       BINARY 'RetainedEarnings', BINARY 'CurrentYearResult',
--       BINARY 'VatPayableDeferred', BINARY 'VatRecoverableDeferred'));
--   ALTER TABLE vat_registrations DROP CONSTRAINT chk_vat_registrations_vat_number;
--   ALTER TABLE vat_registrations
--       DROP CONSTRAINT chk_vat_registrations_scheme,
--       DROP CONSTRAINT chk_vat_registrations_jurisdiction,
--       DROP COLUMN scheme, DROP COLUMN jurisdiction,
--       MODIFY COLUMN vat_number VARCHAR(12) NOT NULL
--           COMMENT 'Numéro TVA normalisé : CHE + 9 chiffres';
--   ALTER TABLE vat_registrations ADD CONSTRAINT chk_vat_registrations_vat_number
--       CHECK (BINARY vat_number REGEXP '^CHE[0-9]{9}$');
--   ALTER TABLE vat_rates ADD CONSTRAINT uq_vat_rates_company_rate_valid_from
--       UNIQUE (company_id, rate, valid_from);
--   ALTER TABLE vat_rates DROP INDEX uq_vat_rates_company_jurisdiction_rate_valid_from;
--   ALTER TABLE vat_rates DROP CONSTRAINT chk_vat_rates_jurisdiction,
--       DROP COLUMN jurisdiction;
--   ALTER TABLE vat_codes DROP CONSTRAINT chk_vat_codes_jurisdiction,
--       DROP COLUMN jurisdiction;
--   DELETE FROM _sqlx_migrations WHERE version = 20261205000002;
--
-- Story 81-1c (Epic 81, refs #394) — la juridiction des codes, des taux et des
-- inscriptions ; structure seulement (note sur la TVA étrangère, TVA-1.1 à
-- TVA-1.4) : aucun code, taux ni inscription étranger ne se crée par l'API ou
-- par l'écran en 81-1c.
--
-- 1. vat_codes.jurisdiction CHAR(2) NOT NULL DEFAULT 'CH' (ISO 3166-1 alpha-2,
--    CH = décompte suisse), contrôlée À L'OCTET (`BINARY … REGEXP`, forme des
--    migrations récentes ; sous utf8mb4_unicode_ci, la forme sans BINARY de
--    companies.country laisse passer `ch`). uq_vat_codes_company_code reste
--    inchangée : un nom de code est unique dans la société, toutes juridictions
--    confondues. form_box reste, pour tout code, le CHIFFRE DU DÉCOMPTE SUISSE
--    (le COMMENT de 20261203000001 ne se modifie pas, P8) : la liste fermée des
--    chiffres ne s'élargit jamais pour une juridiction étrangère.
-- 2. vat_rates.jurisdiction, même forme ; la clé unique devient
--    (company_id, jurisdiction, rate, valid_from) : un taux étranger peut valoir
--    le même nombre qu'un taux suisse à la même date. La clé étrangère
--    fk_vat_rates_company reste servie par idx_vat_rates_company_active.
-- 3. vat_registrations.jurisdiction, même forme ; vat_registrations.scheme
--    (régime : domestic, oss_union, oss_non_union, ioss, foreign_domestic —
--    liste tenue en Rust, VatScheme) contrôlé par la FORME seulement, sans liste
--    fermée : un régime neuf n'élargira aucune contrainte. vat_number s'élargit à
--    20 caractères (un numéro d'un État de l'UE dépasse 12), et son contrôle
--    devient conditionnel : CHE + 9 chiffres pour CH (filet tenu), lettres
--    majuscules et chiffres (2 à 20) sinon.
--    vat_years est le RÉGLAGE DU DÉCOMPTE SUISSE : la périodicité du guichet
--    unique et de l'IOSS, fixée par la loi, n'y vit pas.
-- 4. chk_accounts_role admet quatorze rôles : les douze de 20261204000001 plus
--    ForeignVatPayable et ForeignVatRecoverable (TVA due et récupérable à
--    l'étranger). Non singletons : singleton_role reste inchangée (l'élargir
--    serait un MODIFY COLUMN, P3). La note sur la TVA étrangère (TVA-1.4)
--    demandait le MÊME élargissement que les rôles différés ; 20261204000001
--    étant passée sur des bases persistantes (P8), c'en est un second, par la
--    même suppression-repose.
--
-- MariaDB : un CHECK ne se modifie pas en place, et dans un même ALTER la repose
-- ne repose rien (Story 38-11b) : une instruction par suppression, une par ajout.
-- ADD COLUMN … NOT NULL DEFAULT remplit les lignes existantes sans UPDATE.
--
-- Aucune écriture de données (P7 : rien à trier). Ligne ajoutée à
-- docs/migrations-idempotence-audit.md (P5). Idempotence : tracked-by-sqlx.

ALTER TABLE vat_codes
    ADD COLUMN jurisdiction CHAR(2) NOT NULL DEFAULT 'CH'
        COMMENT 'Juridiction du code (ISO 3166-1 alpha-2) : CH = décompte suisse';

ALTER TABLE vat_codes
    ADD CONSTRAINT chk_vat_codes_jurisdiction
        CHECK (BINARY jurisdiction REGEXP '^[A-Z]{2}$');

ALTER TABLE vat_rates
    ADD COLUMN jurisdiction CHAR(2) NOT NULL DEFAULT 'CH'
        COMMENT 'Juridiction du taux (ISO 3166-1 alpha-2) : CH = décompte suisse';

ALTER TABLE vat_rates
    ADD CONSTRAINT chk_vat_rates_jurisdiction
        CHECK (BINARY jurisdiction REGEXP '^[A-Z]{2}$');

ALTER TABLE vat_rates
    ADD CONSTRAINT uq_vat_rates_company_jurisdiction_rate_valid_from
        UNIQUE (company_id, jurisdiction, rate, valid_from);

ALTER TABLE vat_rates
    DROP INDEX uq_vat_rates_company_rate_valid_from;

ALTER TABLE vat_registrations
    ADD COLUMN jurisdiction CHAR(2) NOT NULL DEFAULT 'CH'
        COMMENT 'Juridiction de l''inscription (ISO 3166-1 alpha-2) : CH = registre suisse';

ALTER TABLE vat_registrations
    ADD CONSTRAINT chk_vat_registrations_jurisdiction
        CHECK (BINARY jurisdiction REGEXP '^[A-Z]{2}$');

ALTER TABLE vat_registrations
    ADD COLUMN scheme VARCHAR(20) NOT NULL DEFAULT 'domestic'
        COMMENT 'Régime : domestic, oss_union, oss_non_union, ioss, foreign_domestic';

ALTER TABLE vat_registrations
    ADD CONSTRAINT chk_vat_registrations_scheme
        CHECK (BINARY scheme REGEXP '^[a-z][a-z_]{0,19}$');

ALTER TABLE vat_registrations
    MODIFY COLUMN vat_number VARCHAR(20) NOT NULL
        COMMENT 'Numéro TVA normalisé : CHE + 9 chiffres pour CH';

ALTER TABLE vat_registrations
    DROP CONSTRAINT chk_vat_registrations_vat_number;

ALTER TABLE vat_registrations
    ADD CONSTRAINT chk_vat_registrations_vat_number CHECK (
        (BINARY jurisdiction = BINARY 'CH' AND BINARY vat_number REGEXP '^CHE[0-9]{9}$')
        OR (BINARY jurisdiction <> BINARY 'CH' AND BINARY vat_number REGEXP '^[A-Z0-9]{2,20}$')
    );

ALTER TABLE accounts
    DROP CONSTRAINT chk_accounts_role;

ALTER TABLE accounts
    ADD CONSTRAINT chk_accounts_role CHECK (
        role IS NULL OR BINARY role IN (
            BINARY 'Receivable',
            BINARY 'DefaultRevenue',
            BINARY 'Payable',
            BINARY 'VatRecoverable',
            BINARY 'VatPayable',
            BINARY 'VatSettlement',
            BINARY 'EquityCapital',
            BINARY 'EquityOther',
            BINARY 'RetainedEarnings',
            BINARY 'CurrentYearResult',
            BINARY 'VatPayableDeferred',
            BINARY 'VatRecoverableDeferred',
            BINARY 'ForeignVatPayable',
            BINARY 'ForeignVatRecoverable'
        )
    );
