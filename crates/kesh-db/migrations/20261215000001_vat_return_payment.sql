-- Story tva4b-1 (Epic TVA-4b, « Comptabiliser et payer le décompte de TVA ») —
-- l'écriture de paiement d'un décompte déposé, l'unicité de son écriture de
-- décompte et l'historique des comptabilisations annulées.
--
-- (a) NON BREAKING au sens de P1 (`CLAUDE.md` § Migration breaking policy) :
--     ADD COLUMN nullable, ADD CONSTRAINT UNIQUE sur une colonne qu'aucune
--     ligne ne porte encore (`settlement_entry_id`, jamais écrite avant cette
--     story ; MariaDB admet plusieurs NULL sous UNIQUE), CREATE TABLE neuve :
--     aucune opération de la liste P3. `kesh_version_min_required` inchangé,
--     aucun bump Cargo (P2, P2-bis). Un binaire antérieur ne démarre de toute
--     façon pas sur une base migrée (sqlx : migration appliquée inconnue).
-- (b) P7 : DDL seul, aucune ligne écrite — rien à trier (ni registre de rejeu
--     ni exemption).
-- (c) LE SQL QUI DÉFAIT CETTE MIGRATION (P1) — perd les écritures de paiement
--     désignées et l'historique des annulations :
--       ALTER TABLE vat_returns DROP FOREIGN KEY fk_vat_returns_payment_entry,
--         DROP INDEX idx_vat_returns_payment_entry, DROP COLUMN payment_entry_id,
--         ADD INDEX fk_vat_returns_settlement_entry (settlement_entry_id),
--         DROP INDEX uq_vat_returns_settlement_entry;
--       DROP TABLE vat_return_settlement_cancellations;
--       DELETE FROM _sqlx_migrations WHERE version = 20261215000001;
--     L'`ADD INDEX` est requis : l'UNIQUE remplace l'index implicite de la clé
--     étrangère `fk_vat_returns_settlement_entry`, et le `DROP INDEX` seul est
--     refusé (errno 150) — après avoir déjà retiré la clé étrangère du paiement.
--     Le retour ordinaire reste la sauvegarde d'avant la mise à jour (base,
--     `.keshbackup` et dossier des documents).
-- (d) Fenêtre d'import : la colonne et la table sont inscrites à la liste close
--     des absences admises de kesh-db::backup ; une sauvegarde antérieure se
--     réimporte sans elles (colonne à NULL, historique vide).
-- (e) Le DDL n'est pas transactionnel sous MariaDB : un échec de la seconde
--     instruction laisse posés la colonne, sa clé, son index et la contrainte
--     unique (retour par le SQL ci-dessus ou par la sauvegarde).
-- (f) T0 : jouée sur une base jetable MariaDB 10.11 avant tout code, puis
--     défaite par le SQL de (c) : `SHOW CREATE TABLE vat_returns` rend les
--     mêmes colonnes, clés et index qu'avant (seul l'ordre d'affichage de
--     l'index recréé change).
--
-- L'historique ne se met jamais à jour ni ne se supprime (insertion seule,
-- `repositories::vat_returns`) ; ses instants viennent de l'horloge de
-- l'application.
--
-- Ligne ajoutée à docs/migrations-idempotence-audit.md (P5). Idempotence :
-- tracked-by-sqlx.

ALTER TABLE vat_returns
    ADD COLUMN payment_entry_id BIGINT NULL
        COMMENT 'Écriture de paiement rapprochée (tva4b-4)' AFTER settlement_entry_id,
    ADD CONSTRAINT fk_vat_returns_payment_entry
        FOREIGN KEY (payment_entry_id) REFERENCES journal_entries(id) ON DELETE RESTRICT,
    ADD INDEX idx_vat_returns_payment_entry (payment_entry_id, company_id),
    ADD CONSTRAINT uq_vat_returns_settlement_entry UNIQUE (settlement_entry_id);

CREATE TABLE vat_return_settlement_cancellations (
    id BIGINT NOT NULL AUTO_INCREMENT,
    company_id BIGINT NOT NULL,
    vat_return_id BIGINT NOT NULL,
    journal_entry_id BIGINT NOT NULL
        COMMENT 'Écriture de décompte annulée',
    reversal_entry_id BIGINT NOT NULL
        COMMENT 'Sa contre-passation',
    cancelled_at DATETIME(3) NOT NULL
        COMMENT 'Horloge de l''application',
    cancelled_by BIGINT NOT NULL,
    PRIMARY KEY (id),
    CONSTRAINT fk_vat_return_settlement_cancellations_company
        FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_return_settlement_cancellations_return
        FOREIGN KEY (vat_return_id) REFERENCES vat_returns(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_return_settlement_cancellations_entry
        FOREIGN KEY (journal_entry_id) REFERENCES journal_entries(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_return_settlement_cancellations_reversal
        FOREIGN KEY (reversal_entry_id) REFERENCES journal_entries(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_return_settlement_cancellations_cancelled_by
        FOREIGN KEY (cancelled_by) REFERENCES users(id) ON DELETE RESTRICT,
    CONSTRAINT uq_vat_return_settlement_cancellations_entry UNIQUE (journal_entry_id),
    CONSTRAINT uq_vat_return_settlement_cancellations_reversal UNIQUE (reversal_entry_id),
    INDEX idx_vat_return_settlement_cancellations_return (company_id, vat_return_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
