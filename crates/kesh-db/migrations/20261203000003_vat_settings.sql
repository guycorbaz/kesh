-- Non breaking (P1, P3) : CREATE TABLE seulement (deux tables applicatives) ;
-- aucune table existante n'est modifiée ; kesh_version_min_required inchangé,
-- aucun bump Cargo (P2, P2-bis). Un binaire antérieur ne démarre de toute façon
-- pas sur une base migrée (sqlx : migration appliquée inconnue) : le retour à la
-- version précédente passe par la sauvegarde d'avant la mise à jour, ou par le
-- SQL qui défait la migration :
--
--   DROP TABLE vat_years;
--   DROP TABLE vat_registrations;
--   DELETE FROM _sqlx_migrations WHERE version = 20261203000003;
--
-- Story tva1-3 (Epic TVA-1) — les réglages TVA par année.
--
-- 1. vat_registrations : les inscriptions au registre des assujettis, datées au
--    jour. registered_to est le DERNIER jour assujetti, inclus (NULL = en
--    cours). Le numéro TVA est stocké normalisé (CHE + 9 chiffres) ; le suffixe
--    TVA / MWST / IVA / VAT est d'affichage. Le non-chevauchement de deux
--    inscriptions d'une société n'est pas une contrainte de base (MariaDB n'a pas
--    de contrainte d'exclusion) : il est contrôlé sous le verrou de société.
-- 2. vat_years : le réglage d'une année CIVILE (art. 34 al. 2 LTVA), sans lien
--    avec les exercices comptables (aucune clé vers fiscal_years). Seules les
--    listes d'énumération sont en CHECK, déclarées en entier (aucun epic
--    ultérieur n'aura à élargir ces CHECK) ; les règles croisées (périodicité
--    selon la méthode, champs du reçu, taux forfaitaire) vivent dans kesh-core.
--
-- Fenêtre d'import : les deux tables sont inscrites à la liste close des
-- absences admises de kesh-db::backup ; une sauvegarde antérieure se réimporte
-- sans elles, tables vides (la société est alors non assujettie).
--
-- Aucune écriture de données (P7 : rien à trier). Ligne ajoutée à
-- docs/migrations-idempotence-audit.md (P5). Idempotence : tracked-by-sqlx.

CREATE TABLE vat_registrations (
    id BIGINT NOT NULL AUTO_INCREMENT,
    company_id BIGINT NOT NULL,
    registered_from DATE NOT NULL
        COMMENT 'Premier jour assujetti',
    registered_to DATE NULL
        COMMENT 'Dernier jour assujetti, inclus ; NULL = en cours',
    vat_number VARCHAR(12) NOT NULL
        COMMENT 'Numéro TVA normalisé : CHE + 9 chiffres',
    version INT NOT NULL DEFAULT 0,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    CONSTRAINT fk_vat_registrations_company
        FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT,
    CONSTRAINT chk_vat_registrations_range
        CHECK (registered_to IS NULL OR registered_to >= registered_from),
    CONSTRAINT chk_vat_registrations_vat_number
        CHECK (BINARY vat_number REGEXP '^CHE[0-9]{9}$'),
    INDEX idx_vat_registrations_company_from (company_id, registered_from)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE vat_years (
    id BIGINT NOT NULL AUTO_INCREMENT,
    company_id BIGINT NOT NULL,
    year SMALLINT NOT NULL
        COMMENT 'Année civile',
    method VARCHAR(16) NOT NULL
        COMMENT 'effective, net_tax_rate, flat_rate',
    periodicity VARCHAR(16) NOT NULL
        COMMENT 'monthly, quarterly, half_yearly, yearly',
    consideration VARCHAR(16) NOT NULL
        COMMENT 'agreed, received',
    received_authorized_on DATE NULL
        COMMENT 'Autorisation de l''AFC du décompte selon les contre-prestations reçues',
    afc_reference VARCHAR(64) NULL,
    prices_include_vat BOOLEAN NOT NULL DEFAULT FALSE
        COMMENT 'Convention de saisie, non légale',
    round_payable_to_5ct BOOLEAN NOT NULL DEFAULT FALSE,
    version INT NOT NULL DEFAULT 0,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    CONSTRAINT fk_vat_years_company
        FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT,
    CONSTRAINT uq_vat_years_company_year UNIQUE (company_id, year),
    CONSTRAINT chk_vat_years_year CHECK (year BETWEEN 1000 AND 9999),
    CONSTRAINT chk_vat_years_method CHECK (BINARY method IN (BINARY 'effective',
        BINARY 'net_tax_rate', BINARY 'flat_rate')),
    CONSTRAINT chk_vat_years_periodicity CHECK (BINARY periodicity IN (BINARY 'monthly',
        BINARY 'quarterly', BINARY 'half_yearly', BINARY 'yearly')),
    CONSTRAINT chk_vat_years_consideration CHECK (BINARY consideration IN (BINARY 'agreed',
        BINARY 'received')),
    CONSTRAINT chk_vat_years_afc_reference
        CHECK (afc_reference IS NULL OR CHAR_LENGTH(TRIM(afc_reference)) > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
