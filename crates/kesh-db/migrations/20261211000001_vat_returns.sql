-- Story 84-1 (Epic 84, TVA-4) — les décomptes de TVA déposés : décomptes,
-- lignes comptées et pièces du dépôt.
--
-- (a) NON BREAKING au sens de P1 (`CLAUDE.md` § Migration breaking policy) :
--     trois CREATE TABLE de tables neuves, aucune table existante modifiée (P3 :
--     aucune opération de la liste). `kesh_version_min_required` inchangé, aucun
--     bump Cargo (P2, P2-bis). Un binaire antérieur ne démarre de toute façon
--     pas sur une base migrée (sqlx : migration appliquée inconnue).
-- (b) P7 : DDL seul, aucune ligne écrite — rien à trier (ni registre de rejeu
--     ni exemption).
-- (c) LE SQL QUI DÉFAIT CETTE MIGRATION (P1) — perd les décomptes déposés et
--     les références des pièces :
--       DROP TABLE vat_return_documents;
--       DROP TABLE vat_return_lines;
--       DROP TABLE vat_returns;
--       DELETE FROM _sqlx_migrations WHERE version = 20261211000001;
--     Le retour ordinaire reste la sauvegarde d'avant la mise à jour (base,
--     `.keshbackup` et dossier des documents).
-- (d) Fenêtre d'import : les trois tables sont inscrites à la liste close des
--     absences admises de kesh-db::backup ; une sauvegarde antérieure se
--     réimporte sans elles, tables vides (aucun décompte déposé).
-- (e) Le DDL n'est pas transactionnel sous MariaDB : un échec de la deuxième ou
--     de la troisième instruction laisse les premières tables posées (retour par
--     le SQL ci-dessus ou par la sauvegarde d'avant la mise à jour).
-- (f) T0 : chaque contrainte a été jouée sur une base jetable MariaDB 10.11
--     avant tout code (Story 84-1, AC-1 bis) ; aucune n'a été refusée.
--
-- Toutes les valeurs d'énumération sont déclarées d'emblée : aucun epic
-- ultérieur n'aura à élargir ces CHECK. Un décompte déposé ne se réécrit jamais
-- (inventaire clos des écritures : doc-comment de
-- kesh-db/src/repositories/vat_returns.rs) ; une correction crée une version
-- nouvelle. Les lignes sont un instantané PAR VALEUR, sans clé étrangère vers
-- les écritures, les comptes ni les codes TVA. Les pièces ne se suppriment pas
-- (art. 70 LTVA) : clés étrangères RESTRICT.
--
-- Ligne ajoutée à docs/migrations-idempotence-audit.md (P5). Idempotence :
-- tracked-by-sqlx.

CREATE TABLE vat_returns (
    id BIGINT NOT NULL AUTO_INCREMENT,
    company_id BIGINT NOT NULL,
    year SMALLINT NOT NULL
        COMMENT 'Année de TVA (civile)',
    period SMALLINT NOT NULL
        COMMENT 'Numéro de la période dans l''année ; 0 = concordance annuelle',
    period_start DATE NOT NULL
        COMMENT 'Premier jour calendaire de la période',
    period_end DATE NOT NULL
        COMMENT 'Dernier jour calendaire de la période, inclus',
    kind VARCHAR(16) NOT NULL
        COMMENT 'initial, correction, annual',
    revision INT NOT NULL
        COMMENT 'Numéro de version du décompte de la période (1, 2, …)',
    status VARCHAR(16) NOT NULL
        COMMENT 'draft, filed, reopened, superseded',
    method VARCHAR(16) NOT NULL
        COMMENT 'effective, net_tax_rate, flat_rate',
    periodicity VARCHAR(16) NOT NULL
        COMMENT 'monthly, quarterly, half_yearly, yearly',
    consideration VARCHAR(16) NOT NULL
        COMMENT 'agreed, received',
    figures JSON NOT NULL
        COMMENT 'Instantané des chiffres du décompte (format versionné)',
    rounding_5ct BOOLEAN NOT NULL,
    xml_sha256 CHAR(64) NULL
        COMMENT 'Empreinte du XML déposé',
    rf_reference VARCHAR(25) NULL
        COMMENT 'Référence de paiement RF normalisée (écrite hors de l''Epic 84)',
    amount_due DECIMAL(19,4) NULL
        COMMENT 'Montant confirmé, dû positif, remboursement négatif (hors de l''Epic 84)',
    filed_at DATETIME(3) NULL,
    filed_by BIGINT NULL,
    supersedes_id BIGINT NULL
        COMMENT 'Version remplacée par celle-ci',
    settlement_entry_id BIGINT NULL
        COMMENT 'Écriture de règlement (hors de l''Epic 84)',
    reopened_at DATETIME(3) NULL,
    reopened_by BIGINT NULL,
    reopen_reason VARCHAR(500) NULL,
    version INT NOT NULL DEFAULT 0,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    created_by BIGINT NOT NULL,
    updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    current_slot VARCHAR(8) GENERATED ALWAYS AS (CASE WHEN status IN ('filed', 'reopened')
        THEN 'current' WHEN status = 'draft' THEN 'draft' ELSE NULL END) VIRTUAL
        COMMENT 'Unicité partielle : une version courante et un brouillon au plus par période',
    PRIMARY KEY (id),
    CONSTRAINT fk_vat_returns_company
        FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_returns_filed_by
        FOREIGN KEY (filed_by) REFERENCES users(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_returns_supersedes
        FOREIGN KEY (supersedes_id) REFERENCES vat_returns(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_returns_settlement_entry
        FOREIGN KEY (settlement_entry_id) REFERENCES journal_entries(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_returns_reopened_by
        FOREIGN KEY (reopened_by) REFERENCES users(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_returns_created_by
        FOREIGN KEY (created_by) REFERENCES users(id) ON DELETE RESTRICT,
    CONSTRAINT uq_vat_returns_supersedes UNIQUE (supersedes_id),
    CONSTRAINT uq_vat_returns_slot UNIQUE (company_id, year, period, current_slot),
    CONSTRAINT chk_vat_returns_year CHECK (year BETWEEN 1000 AND 9999),
    CONSTRAINT chk_vat_returns_period CHECK (period BETWEEN 0 AND 12),
    CONSTRAINT chk_vat_returns_range CHECK (period_end >= period_start),
    CONSTRAINT chk_vat_returns_kind CHECK (BINARY kind IN (BINARY 'initial',
        BINARY 'correction', BINARY 'annual')),
    CONSTRAINT chk_vat_returns_revision CHECK (revision >= 1),
    CONSTRAINT chk_vat_returns_status CHECK (BINARY status IN (BINARY 'draft',
        BINARY 'filed', BINARY 'reopened', BINARY 'superseded')),
    CONSTRAINT chk_vat_returns_method CHECK (BINARY method IN (BINARY 'effective',
        BINARY 'net_tax_rate', BINARY 'flat_rate')),
    CONSTRAINT chk_vat_returns_periodicity CHECK (BINARY periodicity IN (BINARY 'monthly',
        BINARY 'quarterly', BINARY 'half_yearly', BINARY 'yearly')),
    CONSTRAINT chk_vat_returns_consideration CHECK (BINARY consideration IN (BINARY 'agreed',
        BINARY 'received')),
    CONSTRAINT chk_vat_returns_xml_sha256
        CHECK (xml_sha256 IS NULL OR BINARY xml_sha256 REGEXP '^[0-9a-f]{64}$'),
    CONSTRAINT chk_vat_returns_rf_reference
        CHECK (rf_reference IS NULL OR BINARY rf_reference REGEXP '^RF[0-9]{2}[0-9A-Z]{1,21}$'),
    CONSTRAINT chk_vat_returns_reopen_reason
        CHECK (reopen_reason IS NULL OR CHAR_LENGTH(TRIM(reopen_reason)) > 0),
    CONSTRAINT chk_vat_returns_annual CHECK ((BINARY kind = BINARY 'annual') = (period = 0)),
    CONSTRAINT chk_vat_returns_initial
        CHECK (BINARY kind <> BINARY 'initial' OR (supersedes_id IS NULL AND revision = 1)),
    CONSTRAINT chk_vat_returns_filed CHECK (IF(BINARY status = BINARY 'draft',
        filed_at IS NULL AND filed_by IS NULL,
        filed_at IS NOT NULL AND filed_by IS NOT NULL)),
    CONSTRAINT chk_vat_returns_reopened CHECK (BINARY status <> BINARY 'reopened'
        OR (reopened_at IS NOT NULL AND reopened_by IS NOT NULL AND reopen_reason IS NOT NULL)),
    INDEX idx_vat_returns_company_status_period (company_id, status, period_start, period_end)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE vat_return_lines (
    id BIGINT NOT NULL AUTO_INCREMENT,
    vat_return_id BIGINT NOT NULL,
    company_id BIGINT NOT NULL,
    journal_entry_id BIGINT NOT NULL
        COMMENT 'Par valeur, sans clé étrangère',
    journal_entry_line_id BIGINT NOT NULL
        COMMENT 'Par valeur, sans clé étrangère ; informatif',
    entry_number BIGINT NOT NULL,
    entry_date DATE NOT NULL,
    account_id BIGINT NOT NULL
        COMMENT 'Par valeur, sans clé étrangère',
    account_number VARCHAR(32) NOT NULL,
    vat_code_id BIGINT NOT NULL
        COMMENT 'Par valeur, sans clé étrangère',
    vat_code VARCHAR(32) NOT NULL,
    rate_category VARCHAR(32) NULL,
    vat_role VARCHAR(16) NOT NULL,
    line_amount DECIMAL(19,4) NOT NULL
        COMMENT 'Montant signé de la ligne d''écriture, débit − crédit',
    form_box SMALLINT NULL
        COMMENT 'Chiffre du décompte ; NULL = ligne comptée sans contribution',
    rate DECIMAL(5,2) NULL,
    amount DECIMAL(19,4) NOT NULL
        COMMENT 'Somme des contributions impôt à (chiffre, taux)',
    base_amount DECIMAL(19,4) NOT NULL
        COMMENT 'Somme des contributions base à (chiffre, taux)',
    PRIMARY KEY (id),
    CONSTRAINT fk_vat_return_lines_return
        FOREIGN KEY (vat_return_id) REFERENCES vat_returns(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_return_lines_company
        FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT,
    CONSTRAINT chk_vat_return_lines_vat_role CHECK (BINARY vat_role IN (BINARY 'base',
        BINARY 'tax', BINARY 'base_deferred', BINARY 'tax_deferred')),
    CONSTRAINT chk_vat_return_lines_form_box
        CHECK (form_box IS NULL OR form_box BETWEEN 100 AND 999),
    CONSTRAINT chk_vat_return_lines_no_box
        CHECK (form_box IS NOT NULL OR (rate IS NULL AND amount = 0 AND base_amount = 0)),
    INDEX idx_vat_return_lines_company_entry (company_id, journal_entry_id),
    INDEX idx_vat_return_lines_company_category_date (company_id, rate_category, entry_date)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE vat_return_documents (
    id BIGINT NOT NULL AUTO_INCREMENT,
    vat_return_id BIGINT NOT NULL,
    company_id BIGINT NOT NULL,
    kind VARCHAR(16) NOT NULL
        COMMENT 'xml_sent, portal_pdf, other',
    storage_path VARCHAR(512) NOT NULL
        COMMENT 'Chemin relatif au dossier des documents : <sha256>.<ext>',
    original_filename VARCHAR(255) NOT NULL,
    mime_type VARCHAR(100) NOT NULL,
    size_bytes BIGINT NOT NULL,
    sha256 CHAR(64) NOT NULL,
    uploaded_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    uploaded_by BIGINT NOT NULL,
    PRIMARY KEY (id),
    CONSTRAINT fk_vat_return_documents_return
        FOREIGN KEY (vat_return_id) REFERENCES vat_returns(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_return_documents_company
        FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_return_documents_uploaded_by
        FOREIGN KEY (uploaded_by) REFERENCES users(id) ON DELETE RESTRICT,
    CONSTRAINT uq_vat_return_documents_sha256 UNIQUE (vat_return_id, sha256),
    CONSTRAINT chk_vat_return_documents_kind CHECK (BINARY kind IN (BINARY 'xml_sent',
        BINARY 'portal_pdf', BINARY 'other')),
    CONSTRAINT chk_vat_return_documents_storage_path
        CHECK (CHAR_LENGTH(TRIM(storage_path)) > 0),
    CONSTRAINT chk_vat_return_documents_filename
        CHECK (CHAR_LENGTH(TRIM(original_filename)) > 0),
    CONSTRAINT chk_vat_return_documents_size CHECK (size_bytes >= 0),
    CONSTRAINT chk_vat_return_documents_sha256 CHECK (BINARY sha256 REGEXP '^[0-9a-f]{64}$')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
