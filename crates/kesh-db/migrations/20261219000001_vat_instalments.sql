-- Story 87-5a (Epic 87, TVA-7) — les acomptes du décompte annuel.
--
-- (a) NON BREAKING au sens de P1 (`CLAUDE.md` § Migration breaking policy) :
--     un CREATE TABLE d'une table neuve, aucune table existante modifiée (P3 :
--     aucune opération de la liste). `kesh_version_min_required` inchangé,
--     aucun bump Cargo (P2, P2-bis). Un binaire antérieur ne démarre de toute
--     façon pas sur une base migrée (sqlx : migration appliquée inconnue).
-- (b) P7 : DDL seul, aucune ligne écrite — rien à trier (ni registre de rejeu
--     ni exemption).
-- (c) LE SQL QUI DÉFAIT CETTE MIGRATION (P1) — perd les acomptes saisis et le
--     lien vers leurs écritures de paiement :
--       DROP TABLE vat_instalments;
--       DELETE FROM _sqlx_migrations WHERE version = 20261219000001;
--     Le retour ordinaire reste la sauvegarde d'avant la mise à jour (base,
--     `.keshbackup` et dossier des documents).
-- (d) Fenêtre d'import : la table est inscrite à la liste close des absences
--     admises de kesh-db::backup ; une sauvegarde antérieure se réimporte sans
--     elle, table vide (aucun acompte).
-- (e) Le DDL n'est pas transactionnel sous MariaDB : une seule instruction ici,
--     un échec ne laisse rien de posé. Pas de IF NOT EXISTS (idempotence
--     tracked-by-sqlx).
-- (f) T0 : chaque contrainte a été jouée sur une base jetable MariaDB 10.11
--     avant tout code (Story 87-5a, AC-1 bis ; résultat au Change Log de la
--     fiche).
--
-- Toutes les colonnes sont déclarées d'emblée. La référence RF suit à l'octet
-- la forme de chk_vat_returns_rf_reference. Une écriture paie un acompte au
-- plus (uq_vat_instalments_payment_entry) ; l'écriture de paiement ne se
-- supprime pas tant qu'elle paie un acompte (clé étrangère RESTRICT).
--
-- Ligne ajoutée à docs/migrations-idempotence-audit.md (P5). Idempotence :
-- tracked-by-sqlx.

CREATE TABLE vat_instalments (
    id BIGINT NOT NULL AUTO_INCREMENT,
    company_id BIGINT NOT NULL,
    year SMALLINT NOT NULL
        COMMENT 'Année de TVA (civile) que l''acompte concerne',
    sequence TINYINT NOT NULL
        COMMENT 'Numéro de l''acompte dans l''année (1 à 3)',
    due_date DATE NOT NULL
        COMMENT 'Échéance facturée par l''administration fiscale',
    amount DECIMAL(19,4) NOT NULL
        COMMENT 'Montant facturé, toujours positif',
    rf_reference VARCHAR(25) NULL
        COMMENT 'Référence de paiement RF normalisée',
    payment_entry_id BIGINT NULL
        COMMENT 'Écriture de paiement posée par le rapprochement bancaire',
    note VARCHAR(500) NULL
        COMMENT 'Note libre',
    version INT NOT NULL DEFAULT 0
        COMMENT 'Verrou optimiste',
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    created_by BIGINT NOT NULL,
    updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    CONSTRAINT fk_vat_instalments_company
        FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_instalments_payment_entry
        FOREIGN KEY (payment_entry_id) REFERENCES journal_entries(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_instalments_created_by
        FOREIGN KEY (created_by) REFERENCES users(id) ON DELETE RESTRICT,
    CONSTRAINT uq_vat_instalments_slot UNIQUE (company_id, year, sequence),
    CONSTRAINT uq_vat_instalments_payment_entry UNIQUE (payment_entry_id),
    CONSTRAINT chk_vat_instalments_year CHECK (year BETWEEN 1000 AND 9999),
    CONSTRAINT chk_vat_instalments_sequence CHECK (sequence BETWEEN 1 AND 3),
    CONSTRAINT chk_vat_instalments_amount CHECK (amount > 0),
    CONSTRAINT chk_vat_instalments_rf_reference
        CHECK (rf_reference IS NULL OR BINARY rf_reference REGEXP '^RF[0-9]{2}[0-9A-Z]{1,21}$'),
    CONSTRAINT chk_vat_instalments_note
        CHECK (note IS NULL OR CHAR_LENGTH(TRIM(note)) > 0),
    INDEX idx_vat_instalments_company_due (company_id, due_date)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
