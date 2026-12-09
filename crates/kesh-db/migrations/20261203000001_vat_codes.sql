-- Non breaking (P1, P3) : CREATE TABLE seulement (deux tables applicatives) ;
-- aucune table existante n'est modifiée ; kesh_version_min_required inchangé,
-- aucun bump Cargo (P2, P2-bis). Un binaire antérieur ne démarre de toute façon
-- pas sur une base migrée (sqlx : migration appliquée inconnue) : le retour à la
-- version précédente passe par la sauvegarde d'avant la mise à jour, ou par le
-- SQL qui défait la migration :
--
--   DROP TABLE vat_code_equivalences;
--   DROP TABLE vat_codes;
--   DELETE FROM _sqlx_migrations WHERE version = 20261203000001;
--
-- Story tva1-1a (Epic TVA-1, #394) — les codes TVA.
--
-- Un code n'est pas un taux : il dit ce qu'est l'opération pour le formulaire
-- de l'AFC (kind, form_box) ; le taux en découle à la date de l'opération par la
-- catégorie datée de vat_rates (rate_category).
--
-- 1. vat_codes : un code par (société, code). La liste des genres (kind) est
--    close et déclarée en entier (aucun epic ultérieur n'aura à élargir ce
--    CHECK) ; form_box et rate_category ne sont pas listés en base : leurs règles
--    vivent dans kesh-core (valider_code). Les méthodes de validité sont trois
--    booléens, dont au moins un vrai.
-- 2. vat_code_equivalences : pour une méthode où le code n'est pas valide, le
--    code à employer à sa place (une par méthode au plus).
--
-- Collation : utf8mb4_unicode_ci, comme vat_rates ; code n'est PAS en
-- collation binaire (sqlx refuse de décoder en String une colonne marquée
-- BINARY, cf. C-37-1-1) : l'unicité (company_id, code) est donc insensible à la
-- casse, aux accents et au remplissage par espaces — l'API rogne le code et
-- décide de l'existence d'un code par la base.
--
-- Fenêtre d'import : les deux tables sont inscrites à la liste close des
-- absences admises de kesh-db::backup ; une sauvegarde antérieure se réimporte
-- sans elles, tables vides.
--
-- Aucune écriture de données (P7 : rien à trier). Ligne ajoutée à
-- docs/migrations-idempotence-audit.md (P5). Idempotence : tracked-by-sqlx.

CREATE TABLE vat_codes (
    id BIGINT NOT NULL AUTO_INCREMENT,
    company_id BIGINT NOT NULL,
    code VARCHAR(16) NOT NULL
        COMMENT 'Code court, unique par société (collation insensible à la casse)',
    label VARCHAR(128) NOT NULL
        COMMENT 'Libellé ou clé i18n (vat-code-std-…) pour le jeu suisse',
    kind VARCHAR(16) NOT NULL
        COMMENT 'sale, purchase, acquisition, outside, correction',
    form_box SMALLINT NULL
        COMMENT 'Chiffre du formulaire AFC ; NULL = vente imposable (chiffre déduit du taux)',
    rate_category VARCHAR(32) NULL
        COMMENT 'Catégorie datée de vat_rates ; NULL = régime sans taux',
    valid_effective BOOLEAN NOT NULL DEFAULT FALSE,
    valid_net_tax_rate BOOLEAN NOT NULL DEFAULT FALSE,
    valid_flat_rate BOOLEAN NOT NULL DEFAULT FALSE,
    deductible_pct DECIMAL(5,2) NOT NULL DEFAULT 100.00
        COMMENT 'Part déductible (impôt préalable, acquisitions)',
    active BOOLEAN NOT NULL DEFAULT TRUE,
    version INT NOT NULL DEFAULT 0,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    CONSTRAINT fk_vat_codes_company
        FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT,
    CONSTRAINT uq_vat_codes_company_code UNIQUE (company_id, code),
    CONSTRAINT chk_vat_codes_code_not_empty CHECK (CHAR_LENGTH(TRIM(code)) > 0),
    CONSTRAINT chk_vat_codes_label_not_empty CHECK (CHAR_LENGTH(TRIM(label)) > 0),
    CONSTRAINT chk_vat_codes_kind CHECK (BINARY kind IN (BINARY 'sale', BINARY 'purchase',
        BINARY 'acquisition', BINARY 'outside', BINARY 'correction')),
    CONSTRAINT chk_vat_codes_form_box CHECK (form_box IS NULL OR form_box BETWEEN 100 AND 999),
    CONSTRAINT chk_vat_codes_rate_category
        CHECK (rate_category IS NULL OR CHAR_LENGTH(TRIM(rate_category)) > 0),
    CONSTRAINT chk_vat_codes_methods
        CHECK (valid_effective OR valid_net_tax_rate OR valid_flat_rate),
    CONSTRAINT chk_vat_codes_deductible_pct
        CHECK (deductible_pct >= 0 AND deductible_pct <= 100),
    INDEX idx_vat_codes_company_active (company_id, active)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE vat_code_equivalences (
    id BIGINT NOT NULL AUTO_INCREMENT,
    code_id BIGINT NOT NULL,
    method VARCHAR(16) NOT NULL
        COMMENT 'effective, net_tax_rate, flat_rate',
    equivalent_code_id BIGINT NOT NULL,
    PRIMARY KEY (id),
    CONSTRAINT fk_vat_code_equivalences_code
        FOREIGN KEY (code_id) REFERENCES vat_codes(id) ON DELETE CASCADE,
    CONSTRAINT fk_vat_code_equivalences_equivalent
        FOREIGN KEY (equivalent_code_id) REFERENCES vat_codes(id) ON DELETE RESTRICT,
    CONSTRAINT uq_vat_code_equivalences_code_method UNIQUE (code_id, method),
    CONSTRAINT chk_vat_code_equivalences_method CHECK (BINARY method IN (BINARY 'effective',
        BINARY 'net_tax_rate', BINARY 'flat_rate')),
    CONSTRAINT chk_vat_code_equivalences_not_self CHECK (code_id <> equivalent_code_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
