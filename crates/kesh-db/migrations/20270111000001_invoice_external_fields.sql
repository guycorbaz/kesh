-- Story 115-3b (Epic 115, refs #1609) — la facture émise hors de Kesh et créée
-- par l'API : ses montants, sa référence, l'empreinte de sa demande.
--
-- `external_request_sha256` marque la facture CRÉÉE comme externe : une facture de
-- Kesh qui a seulement reçu son original (115-1) ne la porte pas.
--
-- (a) NON BREAKING au sens de P1 (`CLAUDE.md` § Migration breaking policy) :
--     quatre ADD COLUMN nullables et un CHECK ; aucune opération de la liste P3.
--     `kesh_version_min_required` inchangé, aucun bump Cargo (P2, P2-bis). Un
--     binaire antérieur ne démarre de toute façon pas sur une base migrée
--     (sqlx : migration appliquée inconnue).
-- (b) P7 : DDL seul, aucune ligne écrite — rien à trier.
-- (c) LE SQL QUI DÉFAIT CETTE MIGRATION (P1) — perd ces quatre valeurs :
--       ALTER TABLE invoices DROP CONSTRAINT chk_invoices_external,
--           DROP COLUMN external_request_sha256, DROP COLUMN external_total,
--           DROP COLUMN external_vat_total, DROP COLUMN external_payment_reference;
--       DELETE FROM _sqlx_migrations WHERE version = 20270111000001;
--     Le retour ordinaire reste la sauvegarde d'avant la mise à jour (base,
--     `.keshbackup` et dossier des documents).
-- (d) Fenêtre d'import : les colonnes sont inscrites à la liste close des absences
--     admises de kesh-db::backup ; une sauvegarde antérieure se réimporte sans
--     elles, à NULL.
-- (e) Une seule instruction : un rejeu hors sqlx s'arrête sur l'erreur 1060
--     (colonne déjà présente). Pas de IF NOT EXISTS.
--
-- Ligne ajoutée à docs/migrations-idempotence-audit.md (P5). Idempotence :
-- tracked-by-sqlx.

ALTER TABLE invoices
    ADD COLUMN external_request_sha256 CHAR(64) NULL
        COMMENT 'Empreinte de la demande de création ; NULL : facture de Kesh',
    ADD COLUMN external_total DECIMAL(19,4) NULL
        COMMENT 'Total TVA comprise de l''original',
    ADD COLUMN external_vat_total DECIMAL(19,4) NULL
        COMMENT 'TVA de l''original',
    ADD COLUMN external_payment_reference VARCHAR(140) NULL
        COMMENT 'Référence de paiement de l''original',
    ADD CONSTRAINT chk_invoices_external CHECK (
        (external_request_sha256 IS NULL AND external_total IS NULL
            AND external_vat_total IS NULL AND external_payment_reference IS NULL)
        OR
        (external_request_sha256 IS NOT NULL AND external_total IS NOT NULL
            AND external_vat_total IS NOT NULL AND invoice_number IS NOT NULL
            AND BINARY pdf_origin = BINARY 'external')
    );
