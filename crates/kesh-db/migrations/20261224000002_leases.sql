-- Story 80-1a (#223) — la fiche de bail : `leases` (une fiche = un locataire et
-- un objet d'un immeuble) et `lease_amounts` (l'historique daté du loyer et du
-- régime de ses charges, « dès le <date> : loyer X, charges comprises »).
--
-- Story 80-1c : la fiche porte un code TVA facultatif (`vat_code_id`, clé vers
-- `vat_codes`, `RESTRICT`) au lieu d'un taux. Cette migration, non publiée, a
-- été modifiée en place le 2026-12-24 par décision du Project Lead.
--
-- Story 80-4a : récrite sur place le 2026-12-26 (toujours non publiée : ni dans
-- `main`, ni dans aucun tag). Elle crée aussi, avant `leases`, `buildings` (les
-- immeubles) et `building_units` (leurs objets, loués ou non).
--
-- Story 80-4b : récrite sur place le 2026-12-26, une seconde et dernière fois
-- (toujours non publiée). `leases` désigne un objet (`unit_id`) au lieu d'un
-- texte libre, porte la périodicité de la facturation et l'ordre permanent ;
-- `lease_amounts` remplace `lease_rents`.
--
-- NON BREAKING (P1, P3 de la Migration breaking policy du CLAUDE.md) : quatre
-- `CREATE TABLE`, aucune table existante touchée. `kesh_version_min_required`
-- reste 0.17.6 ; aucune version Cargo n'est relevée pour elle (P2, P2-bis).
--
-- Comme toute migration, elle empêche le binaire antérieur de démarrer sur une
-- base migrée (« was previously applied but is missing »), et ce binaire refuse
-- une sauvegarde qui porte ces tables. Le retour en arrière passe par la
-- sauvegarde d'avant la mise à jour, ou par le SQL qui la défait :
--
--   DROP TABLE lease_amounts;
--   DROP TABLE leases;
--   DROP TABLE building_units;
--   DROP TABLE buildings;
--   DELETE FROM _sqlx_migrations WHERE version = 20261224000002;
--
-- DDL seul : aucune ligne écrite, rien à trier au registre de rejeu (P7).
-- Ligne tenue à docs/migrations-idempotence-audit.md (P5).
--
-- Fenêtre d'import : les quatre tables sont des absences admises
-- (`ABSENCES_ADMISES_EPIC_37`, `crates/kesh-db/src/backup.rs`) — une sauvegarde
-- antérieure, qui ne les porte pas, s'importe ; elles restent vides.
--
-- `building_units.unit_usage` : `USAGE` est un mot réservé de MariaDB ; l'API
-- nomme ce champ `usage`. L'unicité du nom d'un immeuble (par société) et du
-- libellé d'un objet (par immeuble) vaut archivés compris ; elle suit la
-- collation `utf8mb4_unicode_ci`, qui ne distingue ni la casse ni les accents.
--
-- `leases.billing_anchor_month` : un mois où une période de facturation commence ;
-- sans effet pour un bail mensuel. `lease_amounts.charges_regime` : la base
-- connaît quatre régimes, le serveur n'en admet que deux pour l'instant
-- (`included`, `statement`) ; la liste se compare en `BINARY`, casse comprise.
--
-- Index `idx_leases_unit` : le refus de deux baux qui se chevauchent, et celui
-- d'effacer un objet que cite un bail, cherchent les baux d'un objet.
--
-- Index `idx_leases_rent_account` : les gardes du plan comptable (compte du
-- loyer rendu compte de regroupement, mis en devise, désigné compte de gains ou
-- de pertes de change) cherchent les baux par ce seul index, sans `OR`.

CREATE TABLE buildings (
    id BIGINT NOT NULL AUTO_INCREMENT,
    company_id BIGINT NOT NULL,
    name VARCHAR(150) NOT NULL,
    address VARCHAR(500) NULL,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    version INT NOT NULL DEFAULT 1,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    CONSTRAINT fk_buildings_company
        FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT,
    CONSTRAINT uq_buildings_company_name UNIQUE (company_id, name),
    CONSTRAINT chk_buildings_name_not_empty CHECK (CHAR_LENGTH(TRIM(name)) > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE building_units (
    id BIGINT NOT NULL AUTO_INCREMENT,
    building_id BIGINT NOT NULL,
    label VARCHAR(150) NOT NULL,
    unit_usage VARCHAR(16) NOT NULL DEFAULT 'dwelling',
    description VARCHAR(500) NULL,
    floor_area DECIMAL(9,2) NULL,
    volume DECIMAL(10,2) NULL,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    version INT NOT NULL DEFAULT 1,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    CONSTRAINT fk_building_units_building
        FOREIGN KEY (building_id) REFERENCES buildings(id) ON DELETE RESTRICT,
    CONSTRAINT uq_building_units_building_label UNIQUE (building_id, label),
    CONSTRAINT chk_building_units_label_not_empty CHECK (CHAR_LENGTH(TRIM(label)) > 0),
    CONSTRAINT chk_building_units_usage
        CHECK (BINARY unit_usage IN ('dwelling', 'commercial', 'annex', 'other')),
    CONSTRAINT chk_building_units_floor_area CHECK (floor_area IS NULL OR floor_area > 0),
    CONSTRAINT chk_building_units_volume CHECK (volume IS NULL OR volume > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE leases (
    id BIGINT NOT NULL AUTO_INCREMENT,
    company_id BIGINT NOT NULL,
    contact_id BIGINT NOT NULL,
    unit_id BIGINT NOT NULL,
    start_date DATE NOT NULL,
    fixed_term BOOLEAN NOT NULL DEFAULT FALSE,
    end_date DATE NULL,
    due_terms VARCHAR(255) NULL,
    notice_months SMALLINT NULL,
    termination_terms VARCHAR(255) NULL,
    reference_rate DECIMAL(4,2) NULL,
    cpi_at_signature VARCHAR(64) NULL,
    last_adjustment_date DATE NULL,
    deposit_held BOOLEAN NOT NULL DEFAULT FALSE,
    deposit_amount DECIMAL(19,2) NULL,
    deposit_bank VARCHAR(255) NULL,
    deposit_date DATE NULL,
    remark TEXT NULL,
    billing_months TINYINT NOT NULL DEFAULT 1,
    billing_anchor_month TINYINT NOT NULL DEFAULT 1,
    standing_order BOOLEAN NOT NULL DEFAULT FALSE,
    rent_account_id BIGINT NOT NULL,
    vat_code_id BIGINT NULL,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    version INT NOT NULL DEFAULT 1,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    CONSTRAINT fk_leases_company
        FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT,
    CONSTRAINT fk_leases_contact
        FOREIGN KEY (contact_id) REFERENCES contacts(id) ON DELETE RESTRICT,
    CONSTRAINT fk_leases_unit
        FOREIGN KEY (unit_id) REFERENCES building_units(id) ON DELETE RESTRICT,
    CONSTRAINT fk_leases_rent_account
        FOREIGN KEY (rent_account_id) REFERENCES accounts(id) ON DELETE RESTRICT,
    CONSTRAINT fk_leases_vat_code
        FOREIGN KEY (vat_code_id) REFERENCES vat_codes(id) ON DELETE RESTRICT,
    CONSTRAINT chk_leases_billing_months CHECK (billing_months IN (1, 3, 6, 12)),
    CONSTRAINT chk_leases_billing_anchor_month CHECK (billing_anchor_month >= 1 AND billing_anchor_month <= 12),
    CONSTRAINT chk_leases_end_after_start CHECK (end_date IS NULL OR end_date >= start_date),
    CONSTRAINT chk_leases_fixed_term_end CHECK (fixed_term = FALSE OR end_date IS NOT NULL),
    CONSTRAINT chk_leases_notice_months CHECK (notice_months IS NULL OR (notice_months >= 0 AND notice_months <= 24)),
    CONSTRAINT chk_leases_reference_rate CHECK (reference_rate IS NULL OR (reference_rate >= 0 AND reference_rate <= 20)),
    CONSTRAINT chk_leases_deposit CHECK (deposit_held = TRUE OR (deposit_amount IS NULL AND deposit_bank IS NULL AND deposit_date IS NULL)),
    CONSTRAINT chk_leases_deposit_amount CHECK (deposit_amount IS NULL OR (deposit_amount >= 0 AND deposit_amount <= 1000000000)),
    INDEX idx_leases_company_active (company_id, active),
    INDEX idx_leases_contact (contact_id),
    INDEX idx_leases_unit (unit_id, active),
    INDEX idx_leases_rent_account (rent_account_id),
    INDEX idx_leases_vat_code (vat_code_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE lease_amounts (
    id BIGINT NOT NULL AUTO_INCREMENT,
    lease_id BIGINT NOT NULL,
    valid_from DATE NOT NULL,
    rent_amount DECIMAL(19,2) NOT NULL,
    charges_regime VARCHAR(16) NOT NULL DEFAULT 'included',
    charges_amount DECIMAL(19,2) NULL,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    CONSTRAINT fk_lease_amounts_lease
        FOREIGN KEY (lease_id) REFERENCES leases(id) ON DELETE RESTRICT,
    CONSTRAINT uq_lease_amounts_lease_date UNIQUE (lease_id, valid_from),
    CONSTRAINT chk_lease_amounts_rent CHECK (rent_amount > 0 AND rent_amount <= 1000000000),
    CONSTRAINT chk_lease_amounts_regime
        CHECK (BINARY charges_regime IN ('included', 'flat', 'advance', 'statement')),
    CONSTRAINT chk_lease_amounts_charges CHECK (
        (BINARY charges_regime IN ('flat', 'advance') AND charges_amount IS NOT NULL AND charges_amount > 0)
        OR (BINARY charges_regime IN ('included', 'statement') AND charges_amount IS NULL)
    )
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
