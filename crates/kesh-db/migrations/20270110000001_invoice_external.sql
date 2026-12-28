-- Story 115-1 (Epic 115, refs #1609) — l'origine du PDF d'une facture.
--
-- `kesh` : le PDF est rendu et figé par Kesh. `external` : la facture a été
-- émise hors de Kesh, son PDF est celui que le client a reçu ; Kesh le garde
-- tel quel et ne rend jamais le sien.
--
-- (a) NON BREAKING au sens de P1 (`CLAUDE.md` § Migration breaking policy) :
--     un ADD COLUMN à défaut et son CHECK ; aucune opération de la liste P3.
--     Toute facture existante prend `kesh`, son comportement d'avant.
--     `kesh_version_min_required` inchangé, aucun bump Cargo (P2, P2-bis). Un
--     binaire antérieur ne démarre de toute façon pas sur une base migrée
--     (sqlx : migration appliquée inconnue).
-- (b) P7 : DDL seul, aucune ligne écrite — rien à trier.
-- (c) LE SQL QUI DÉFAIT CETTE MIGRATION (P1) — perd l'origine des PDF :
--       ALTER TABLE invoices DROP CONSTRAINT chk_invoices_pdf_origin,
--           DROP COLUMN pdf_origin;
--       DELETE FROM _sqlx_migrations WHERE version = 20270110000001;
--     Le retour ordinaire reste la sauvegarde d'avant la mise à jour (base,
--     `.keshbackup` et dossier des documents).
-- (d) Fenêtre d'import : la colonne est inscrite à la liste close des absences
--     admises de kesh-db::backup ; une sauvegarde antérieure se réimporte sans
--     elle, à son défaut.
-- (e) Une seule instruction : un rejeu hors sqlx s'arrête sur l'erreur 1060
--     (colonne déjà présente). Pas de IF NOT EXISTS.
--
-- Le CHECK compare en BINARY, comme `pdf_language` : la collation ignore la
-- casse, et `External` serait lu comme une valeur inconnue.
--
-- Ligne ajoutée à docs/migrations-idempotence-audit.md (P5). Idempotence :
-- tracked-by-sqlx.

ALTER TABLE invoices
    ADD COLUMN pdf_origin VARCHAR(8) NOT NULL DEFAULT 'kesh'
        COMMENT 'Origine du PDF : kesh (rendu par Kesh), external (émis hors de Kesh)',
    ADD CONSTRAINT chk_invoices_pdf_origin
        CHECK (BINARY pdf_origin IN (BINARY 'kesh', BINARY 'external'));
