-- Story 41-3 (Epic 41, refs #235) — les pièces jointes aux écritures.
--
-- (a) NON BREAKING au sens de P1 (`CLAUDE.md` § Migration breaking policy) : un
--     CREATE TABLE d'une table neuve, aucune table existante modifiée (P3 :
--     aucune opération de la liste). `kesh_version_min_required` inchangé, aucun
--     bump Cargo (P2, P2-bis). Un binaire antérieur ne démarre de toute façon
--     pas sur une base migrée (sqlx : migration appliquée inconnue).
-- (b) P7 : DDL seul, aucune ligne écrite — rien à trier (ni registre de rejeu
--     ni exemption).
-- (c) LE SQL QUI DÉFAIT CETTE MIGRATION (P1) — perd les références des pièces
--     (à quelle écriture, sous quel nom), non les fichiers, qui restent au
--     dossier des documents :
--       DROP TABLE journal_entry_documents;
--       DELETE FROM _sqlx_migrations WHERE version = 20261225000001;
--     Le retour ordinaire reste la sauvegarde d'avant la mise à jour (base,
--     `.keshbackup` et dossier des documents).
-- (d) Fenêtre d'import : la table est inscrite à la liste close des absences
--     admises de kesh-db::backup ; une sauvegarde antérieure se réimporte sans
--     elle, table vide (aucune pièce jointe).
--
-- Une pièce survit à l'écriture qu'elle justifiait : la clé étrangère la
-- détache (`ON DELETE SET NULL`), et `journal_entry_documents::detach_in_tx`
-- recopie d'abord le numéro, la date et le libellé de l'écriture dans les
-- colonnes `former_…`. Aucun CHECK ne lie `journal_entry_id` à ces colonnes :
-- c'est la clé étrangère qui met la première à NULL ; le dépôt tient la règle.
--
-- `UNIQUE (journal_entry_id, sha256)` : pas deux fois le même fichier sur une
-- écriture ; NULL n'étant pas unique, deux pièces détachées peuvent porter le
-- même contenu. Pas de colonne du type servi : il se déduit de l'extension du
-- chemin.
--
-- Ligne ajoutée à docs/migrations-idempotence-audit.md (P5). Idempotence :
-- tracked-by-sqlx.

CREATE TABLE journal_entry_documents (
    id BIGINT NOT NULL AUTO_INCREMENT,
    company_id BIGINT NOT NULL,
    journal_entry_id BIGINT NULL
        COMMENT 'NULL : pièce à rattacher, son écriture a disparu',
    storage_path VARCHAR(512) NOT NULL
        COMMENT 'Chemin relatif au dossier des documents : <sha256>.<ext>',
    original_filename VARCHAR(255) NOT NULL,
    size_bytes BIGINT NOT NULL,
    sha256 CHAR(64) NOT NULL,
    uploaded_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    uploaded_by BIGINT NOT NULL,
    former_entry_number BIGINT NULL
        COMMENT 'Numéro de l''écriture disparue, à sa suppression',
    former_entry_date DATE NULL,
    former_entry_description VARCHAR(500) NULL,
    PRIMARY KEY (id),
    CONSTRAINT fk_journal_entry_documents_company
        FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT,
    CONSTRAINT fk_journal_entry_documents_entry
        FOREIGN KEY (journal_entry_id) REFERENCES journal_entries(id) ON DELETE SET NULL,
    CONSTRAINT fk_journal_entry_documents_uploaded_by
        FOREIGN KEY (uploaded_by) REFERENCES users(id) ON DELETE RESTRICT,
    CONSTRAINT uq_journal_entry_documents_sha256 UNIQUE (journal_entry_id, sha256),
    CONSTRAINT chk_journal_entry_documents_storage_path
        CHECK (CHAR_LENGTH(TRIM(storage_path)) > 0),
    CONSTRAINT chk_journal_entry_documents_filename
        CHECK (CHAR_LENGTH(TRIM(original_filename)) > 0),
    CONSTRAINT chk_journal_entry_documents_size CHECK (size_bytes > 0),
    CONSTRAINT chk_journal_entry_documents_sha256
        CHECK (BINARY sha256 REGEXP '^[0-9a-f]{64}$')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
