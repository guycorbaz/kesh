-- Non breaking (P1, P3) : ADD COLUMN NULL, ADD CONSTRAINT, ADD INDEX, et la
-- suppression-recréation d'un CHECK qui ÉLARGIT une liste (chk_accounts_role) ;
-- aucune des opérations de P3 (ni DROP TABLE, ni DROP COLUMN, ni RENAME, ni
-- MODIFY COLUMN, ni CHANGE COLUMN). `DROP CONSTRAINT` n'est pas une opération
-- listée en P3 (précédents : 20261001000004_invoice_settlements_write_off.sql,
-- 20261120000001_paypal_import.sql) ; la liste des rôles s'élargit, aucune
-- valeur admise jusqu'ici ne devient refusée. kesh_version_min_required
-- inchangé, aucun bump Cargo (P2, P2-bis). Un binaire antérieur ne démarre de
-- toute façon pas sur une base migrée (sqlx : migration appliquée inconnue) : le
-- retour à la version précédente passe par la sauvegarde d'avant la mise à
-- jour, ou par le SQL qui défait la migration :
--
--   ALTER TABLE journal_entry_lines
--       DROP FOREIGN KEY fk_jel_vat_code,
--       DROP CONSTRAINT chk_jel_vat_role,
--       DROP CONSTRAINT chk_jel_vat_all_or_none,
--       DROP CONSTRAINT chk_jel_vat_group,
--       DROP CONSTRAINT chk_jel_vat_base_amount;
--   ALTER TABLE journal_entry_lines
--       DROP INDEX idx_jel_vat_code,
--       DROP COLUMN vat_code_id, DROP COLUMN vat_role,
--       DROP COLUMN vat_group, DROP COLUMN vat_base_amount;
--   ALTER TABLE accounts DROP FOREIGN KEY fk_accounts_default_vat_code;
--   ALTER TABLE accounts DROP INDEX fk_accounts_default_vat_code,
--       DROP COLUMN default_vat_code_id;
--   -- (aucun compte ne doit plus porter un des deux rôles différés)
--   ALTER TABLE accounts DROP CONSTRAINT chk_accounts_role;
--   ALTER TABLE accounts ADD CONSTRAINT chk_accounts_role CHECK (
--       role IS NULL OR BINARY role IN (BINARY 'Receivable', BINARY 'DefaultRevenue',
--       BINARY 'Payable', BINARY 'VatRecoverable', BINARY 'VatPayable',
--       BINARY 'VatSettlement', BINARY 'EquityCapital', BINARY 'EquityOther',
--       BINARY 'RetainedEarnings', BINARY 'CurrentYearResult'));
--   DELETE FROM _sqlx_migrations WHERE version = 20261204000001;
--
-- Story tva1-4a (Epic 81, #396) — la ligne d'écriture codée.
--
-- 1. journal_entry_lines gagne quatre colonnes, NULL ensemble pour une ligne
--    sans TVA (toutes les lignes existantes, et celles d'une sauvegarde
--    antérieure) :
--      vat_code_id      le code TVA (vat_codes.id), ON DELETE RESTRICT ;
--      vat_role         base, tax, base_deferred, tax_deferred (les quatre
--                       valeurs déclarées dès TVA-1 ; les deux différées
--                       servent le mode « contre-prestations reçues », TVA-7) ;
--      vat_group        petit entier propre à l'écriture, lie une ligne de TVA
--                       à SA base (1 à 999) ;
--      vat_base_amount  base déclarée d'une ligne de TVA sans base dans
--                       l'écriture ; positive, le sens vient du côté de la
--                       ligne ; en CHF même sur une ligne en devise.
--    vat_role comparé À L'OCTET (BINARY), comme rate_source : sous la
--    collation de la table, 'Tax' passerait. Les contraintes sont un FILET : les
--    refus précis viennent de l'API (forme) et du dépôt (tva1-4b).
-- 2. accounts gagne default_vat_code_id (le code proposé à la saisie, jamais
--    imposé), ON DELETE RESTRICT.
-- 3. chk_accounts_role admet douze rôles : les dix de 20260722000001 plus
--    VatPayableDeferred et VatRecoverableDeferred. Ils ne sont PAS des
--    singletons : singleton_role (colonne générée) reste inchangée — l'élargir
--    serait un MODIFY COLUMN (P3).
--    MariaDB : un CHECK ne se modifie pas en place → DROP CONSTRAINT puis ADD
--    CONSTRAINT, chacun dans son instruction (dans un même ALTER, la repose
--    avec IF NOT EXISTS ne repose rien : Story 38-11b).
--
-- Index idx_jel_vat_code (vat_code_id, entry_id) : sert la clé étrangère, le
-- décompte des emplois d'un code et la jointure du formulaire de TVA (TVA-3).
--
-- Aucune écriture de données (P7 : rien à trier). Ligne ajoutée à
-- docs/migrations-idempotence-audit.md (P5). Idempotence : tracked-by-sqlx.

ALTER TABLE journal_entry_lines
    ADD COLUMN vat_code_id BIGINT NULL
        COMMENT 'Code TVA de la ligne (vat_codes.id), NULL = ligne sans TVA',
    ADD COLUMN vat_role VARCHAR(16) NULL
        COMMENT 'Rôle TVA : base, tax, base_deferred, tax_deferred ; NULL = ligne sans TVA',
    ADD COLUMN vat_group SMALLINT NULL
        COMMENT 'Groupe propre à l''écriture qui lie une ligne de TVA à sa base (1-999)',
    ADD COLUMN vat_base_amount DECIMAL(19,4) NULL
        COMMENT 'Base déclarée (CHF, positive) d''une ligne de TVA sans base dans l''écriture',
    ADD INDEX idx_jel_vat_code (vat_code_id, entry_id),
    ADD CONSTRAINT fk_jel_vat_code
        FOREIGN KEY (vat_code_id) REFERENCES vat_codes(id) ON DELETE RESTRICT,
    ADD CONSTRAINT chk_jel_vat_role
        CHECK (vat_role IS NULL OR BINARY vat_role IN (
            BINARY 'base', BINARY 'tax', BINARY 'base_deferred', BINARY 'tax_deferred')),
    ADD CONSTRAINT chk_jel_vat_all_or_none
        CHECK ((vat_code_id IS NULL AND vat_role IS NULL AND vat_group IS NULL
                AND vat_base_amount IS NULL)
            OR (vat_code_id IS NOT NULL AND vat_role IS NOT NULL AND vat_group IS NOT NULL)),
    ADD CONSTRAINT chk_jel_vat_group
        CHECK (vat_group IS NULL OR vat_group BETWEEN 1 AND 999),
    ADD CONSTRAINT chk_jel_vat_base_amount
        CHECK (vat_base_amount IS NULL
            OR (vat_base_amount > 0
                AND BINARY vat_role IN (BINARY 'tax', BINARY 'tax_deferred')));

ALTER TABLE accounts
    ADD COLUMN default_vat_code_id BIGINT NULL
        COMMENT 'Code TVA proposé à la saisie (vat_codes.id), NULL = aucun',
    ADD CONSTRAINT fk_accounts_default_vat_code
        FOREIGN KEY (default_vat_code_id) REFERENCES vat_codes(id) ON DELETE RESTRICT;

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
            BINARY 'VatRecoverableDeferred'
        )
    );
