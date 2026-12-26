-- Story 80-5a (#223) — le lien d'une facture au bail qu'elle facture : quatre
-- colonnes à `invoices` (le bail, le genre, la période), et la nature de chaque
-- ligne à `invoice_lines`.
--
-- NON BREAKING (P1, P3 de la Migration breaking policy du CLAUDE.md) : colonnes
-- neuves, nullables ou engendrée, contraintes neuves sur ces seules colonnes, que
-- toute ligne existante satisfait. `kesh_version_min_required` reste 0.17.6 ; aucune
-- version Cargo n'est relevée pour elle (P2, P2-bis). Comme toute migration, elle
-- empêche le binaire antérieur de démarrer sur une base migrée.
--
-- DDL seul : aucune ligne écrite, rien à trier au registre de rejeu (P7).
-- Ligne tenue à docs/migrations-idempotence-audit.md (P5).
--
-- Fenêtre d'import : les cinq colonnes ordinaires sont des absences admises
-- (`ABSENCES_ADMISES_EPIC_37`, `crates/kesh-db/src/backup.rs`) — une sauvegarde
-- antérieure s'importe, ces colonnes à `NULL`. La colonne engendrée n'est ni
-- sauvegardée ni attendue.
--
-- Le retour en arrière passe par la sauvegarde d'avant la mise à jour, ou par le SQL
-- qui la défait. Il se joue AVANT celui de `20261224000002_leases.sql`, dont cette
-- migration cite la table `leases` ; il perd le lien des factures à leur bail :
--
--   ALTER TABLE invoice_lines
--       DROP CONSTRAINT chk_invoice_lines_lease_nature,
--       DROP CONSTRAINT chk_invoice_lines_unpriced_no_lease_nature;
--   ALTER TABLE invoices
--       DROP FOREIGN KEY fk_invoices_lease,
--       DROP CONSTRAINT chk_invoices_lease_kind,
--       DROP CONSTRAINT chk_invoices_lease_all_or_none,
--       DROP CONSTRAINT chk_invoices_lease_period_order;
--   ALTER TABLE invoices DROP INDEX uq_invoices_lease_rent;
--   ALTER TABLE invoice_lines DROP COLUMN lease_nature;
--   ALTER TABLE invoices
--       DROP COLUMN lease_rent_key,
--       DROP COLUMN lease_period_end,
--       DROP COLUMN lease_period_start,
--       DROP COLUMN lease_kind,
--       DROP COLUMN lease_id;
--   DELETE FROM _sqlx_migrations WHERE version = 20261226000001;
--
-- Les deux listes de valeurs sont complètes d'emblée : le serveur n'écrit pour
-- l'instant que `rent` (genre et nature) ; le décompte de charges, le forfait et
-- l'acompte viennent plus tard. Elles se comparent en `BINARY`, casse comprise.
--
-- `lease_rent_key` : le début de la période d'une facture de loyer, `NULL` pour tout
-- autre genre. `uq_invoices_lease_rent` interdit ainsi deux factures de loyer d'un même
-- bail au même début, quel que soit leur statut, sans gêner une facture de décompte.
-- L'index sert aussi la clé étrangère `lease_id`.

ALTER TABLE invoices
    ADD COLUMN lease_id BIGINT NULL
        COMMENT 'Bail que facture la pièce ; NULL pour toute autre facture',
    ADD COLUMN lease_kind VARCHAR(16) NULL
        COMMENT 'Genre : rent (loyer) ou statement (décompte)',
    ADD COLUMN lease_period_start DATE NULL
        COMMENT 'Premier jour de la période facturée',
    ADD COLUMN lease_period_end DATE NULL
        COMMENT 'Dernier jour de la période facturée',
    ADD COLUMN lease_rent_key DATE
        GENERATED ALWAYS AS (IF(lease_kind = 'rent', lease_period_start, NULL)) VIRTUAL,
    ADD CONSTRAINT uq_invoices_lease_rent UNIQUE (lease_id, lease_rent_key),
    ADD CONSTRAINT fk_invoices_lease
        FOREIGN KEY (lease_id) REFERENCES leases(id) ON DELETE RESTRICT,
    ADD CONSTRAINT chk_invoices_lease_kind
        CHECK (lease_kind IS NULL OR BINARY lease_kind IN ('rent', 'statement')),
    ADD CONSTRAINT chk_invoices_lease_all_or_none CHECK (
        (lease_id IS NULL AND lease_kind IS NULL
            AND lease_period_start IS NULL AND lease_period_end IS NULL)
        OR (lease_id IS NOT NULL AND lease_kind IS NOT NULL
            AND lease_period_start IS NOT NULL AND lease_period_end IS NOT NULL)
    ),
    ADD CONSTRAINT chk_invoices_lease_period_order
        CHECK (lease_period_end IS NULL OR lease_period_end >= lease_period_start);

ALTER TABLE invoice_lines
    ADD COLUMN lease_nature VARCHAR(24) NULL
        COMMENT 'Nature de la ligne d''une facture de bail ; NULL ailleurs',
    ADD CONSTRAINT chk_invoice_lines_lease_nature
        CHECK (lease_nature IS NULL OR BINARY lease_nature IN
            ('rent', 'advance', 'flat', 'statement_charges', 'statement_balance',
             'statement_consumption')),
    ADD CONSTRAINT chk_invoice_lines_unpriced_no_lease_nature
        CHECK (line_type = 'priced' OR lease_nature IS NULL);
