-- Story 85-2 (Epic 85, TVA-5) — les documents codés : schéma.
--
-- (a) NON BREAKING au sens de P1 (`CLAUDE.md` § Migration breaking policy) :
--     ADD COLUMN nullables ou à défaut, ADD CONSTRAINT neuves sur des colonnes
--     neuves, clés étrangères neuves ; aucune opération de la liste P3 (ni
--     DROP, ni RENAME, ni MODIFY COLUMN, ni CHANGE COLUMN). Les valeurs par
--     défaut gardent le comportement actuel ; toute ligne existante les
--     satisfait. `kesh_version_min_required` inchangé, aucun bump Cargo (P2,
--     P2-bis). Un binaire antérieur ne démarre de toute façon pas sur une base
--     migrée (sqlx : migration appliquée inconnue).
-- (b) P7 : DDL seul, aucune ligne écrite — rien à trier (ni registre de rejeu
--     ni exemption).
-- (c) LE SQL QUI DÉFAIT CETTE MIGRATION (P1) — perd les codes TVA des
--     articles et des lignes, les types de prix, les règles d'arrondi, les
--     pays et numéros TVA figés, la TVA saisie des factures fournisseur :
--       ALTER TABLE products DROP FOREIGN KEY fk_products_vat_code,
--           DROP CONSTRAINT chk_products_price_type;
--       ALTER TABLE products DROP INDEX fk_products_vat_code,
--           DROP COLUMN vat_code_id, DROP COLUMN price_type;
--       ALTER TABLE invoice_lines DROP FOREIGN KEY fk_invoice_lines_vat_code,
--           DROP CONSTRAINT chk_invoice_lines_price_type,
--           DROP CONSTRAINT chk_invoice_lines_unpriced_no_vat_code;
--       ALTER TABLE invoice_lines DROP INDEX fk_invoice_lines_vat_code,
--           DROP COLUMN vat_code_id, DROP COLUMN price_type;
--       ALTER TABLE credit_note_lines DROP FOREIGN KEY fk_credit_note_lines_vat_code,
--           DROP CONSTRAINT chk_credit_note_lines_price_type,
--           DROP CONSTRAINT chk_credit_note_lines_unpriced_no_vat_code;
--       ALTER TABLE credit_note_lines DROP INDEX fk_credit_note_lines_vat_code,
--           DROP COLUMN vat_code_id, DROP COLUMN price_type;
--       ALTER TABLE invoices DROP CONSTRAINT chk_invoices_vat_rounding,
--           DROP CONSTRAINT chk_invoices_supply_country,
--           DROP COLUMN vat_rounding, DROP COLUMN supply_country,
--           DROP COLUMN customer_vat_number;
--       ALTER TABLE credit_notes DROP CONSTRAINT chk_credit_notes_vat_rounding,
--           DROP COLUMN vat_rounding;
--       ALTER TABLE supplier_invoices DROP COLUMN prices_include_vat;
--       ALTER TABLE supplier_invoice_lines
--           DROP FOREIGN KEY fk_supplier_invoice_lines_vat_code,
--           DROP CONSTRAINT chk_supplier_invoice_lines_vat_amount,
--           DROP CONSTRAINT chk_supplier_invoice_lines_declared_base;
--       ALTER TABLE supplier_invoice_lines
--           DROP INDEX fk_supplier_invoice_lines_vat_code,
--           DROP COLUMN vat_code_id, DROP COLUMN vat_amount,
--           DROP COLUMN declared_base_amount;
--       ALTER TABLE contacts DROP COLUMN vat_number;
--       ALTER TABLE company_invoice_settings
--           DROP CONSTRAINT chk_cis_default_product_price_type,
--           DROP CONSTRAINT chk_cis_price_display,
--           DROP COLUMN default_product_price_type, DROP COLUMN price_display;
--       DELETE FROM _sqlx_migrations WHERE version = 20261216000001;
--     Le retour ordinaire reste la sauvegarde d'avant la mise à jour (base,
--     `.keshbackup` et dossier des documents).
-- (d) Fenêtre d'import : les dix-sept colonnes sont inscrites à la liste close
--     des absences admises de kesh-db::backup ; une sauvegarde antérieure se
--     réimporte sans elles, chaque colonne à son défaut (`net`, `per_line`,
--     0, NULL) — le comportement des pièces existantes.
-- (e) Le DDL n'est pas transactionnel sous MariaDB : un échec au milieu laisse
--     les premières tables posées ; un rejeu s'arrête alors sur l'erreur 1060
--     (colonne déjà présente). Retour par le SQL ci-dessus ou par la
--     sauvegarde d'avant la mise à jour. Pas de IF NOT EXISTS (patron des
--     migrations récentes, idempotence tracked-by-sqlx).
--
-- Toutes les valeurs d'énumération sont déclarées d'emblée (principe 7) :
-- `price_type` et `price_display` (`net`, `gross`), `vat_rounding`
-- (`per_line`, `per_rate`). Comparaisons À L'OCTET (BINARY) : sous la
-- collation des tables (utf8mb4_unicode_ci), 'NET' ou 'ch' passeraient.
-- Ligne non chiffrée : sans code TVA (contrainte neuve, à côté de
-- chk_*_unpriced_neutral, qui ne se modifie pas). La ligne de TVA seule d'une
-- facture fournisseur (TVA d'importation) s'écrit quantity = 1, unit_price =
-- line_total = TVA (> 0), vat_rate = 0, declared_base_amount = base : aucune
-- contrainte existante n'est assouplie.
--
-- Ligne ajoutée à docs/migrations-idempotence-audit.md (P5). Idempotence :
-- tracked-by-sqlx.

ALTER TABLE products
    ADD COLUMN vat_code_id BIGINT NULL
        COMMENT 'Code TVA proposé à la saisie (défaut suisse), jamais imposé',
    ADD COLUMN price_type VARCHAR(8) NOT NULL DEFAULT 'net'
        COMMENT 'Type du prix de l''article : net (HT), gross (TTC)',
    ADD CONSTRAINT fk_products_vat_code
        FOREIGN KEY (vat_code_id) REFERENCES vat_codes(id) ON DELETE RESTRICT,
    ADD CONSTRAINT chk_products_price_type
        CHECK (BINARY price_type IN (BINARY 'net', BINARY 'gross'));

ALTER TABLE invoice_lines
    ADD COLUMN vat_code_id BIGINT NULL
        COMMENT 'Code TVA copié sur la ligne',
    ADD COLUMN price_type VARCHAR(8) NOT NULL DEFAULT 'net'
        COMMENT 'Type du prix saisi : net (HT), gross (TTC)',
    ADD CONSTRAINT fk_invoice_lines_vat_code
        FOREIGN KEY (vat_code_id) REFERENCES vat_codes(id) ON DELETE RESTRICT,
    ADD CONSTRAINT chk_invoice_lines_price_type
        CHECK (BINARY price_type IN (BINARY 'net', BINARY 'gross')),
    ADD CONSTRAINT chk_invoice_lines_unpriced_no_vat_code
        CHECK (line_type = 'priced' OR vat_code_id IS NULL);

ALTER TABLE credit_note_lines
    ADD COLUMN vat_code_id BIGINT NULL
        COMMENT 'Code TVA hérité de la ligne de facture diminuée',
    ADD COLUMN price_type VARCHAR(8) NOT NULL DEFAULT 'net'
        COMMENT 'Type du prix hérité : net (HT), gross (TTC)',
    ADD CONSTRAINT fk_credit_note_lines_vat_code
        FOREIGN KEY (vat_code_id) REFERENCES vat_codes(id) ON DELETE RESTRICT,
    ADD CONSTRAINT chk_credit_note_lines_price_type
        CHECK (BINARY price_type IN (BINARY 'net', BINARY 'gross')),
    ADD CONSTRAINT chk_credit_note_lines_unpriced_no_vat_code
        CHECK (line_type = 'priced' OR vat_code_id IS NULL);

ALTER TABLE invoices
    ADD COLUMN vat_rounding VARCHAR(10) NOT NULL DEFAULT 'per_line'
        COMMENT 'Arrondi de la TVA figé sur la pièce : per_line, per_rate',
    ADD COLUMN supply_country CHAR(2) NULL
        COMMENT 'Pays du client ou de consommation, figé à la validation',
    ADD COLUMN customer_vat_number VARCHAR(32) NULL
        COMMENT 'Numéro TVA du client, figé à la validation',
    ADD CONSTRAINT chk_invoices_vat_rounding
        CHECK (BINARY vat_rounding IN (BINARY 'per_line', BINARY 'per_rate')),
    ADD CONSTRAINT chk_invoices_supply_country
        CHECK (supply_country IS NULL OR BINARY supply_country REGEXP '^[A-Z]{2}$');

ALTER TABLE credit_notes
    ADD COLUMN vat_rounding VARCHAR(10) NOT NULL DEFAULT 'per_line'
        COMMENT 'Arrondi de la TVA repris de la facture : per_line, per_rate',
    ADD CONSTRAINT chk_credit_notes_vat_rounding
        CHECK (BINARY vat_rounding IN (BINARY 'per_line', BINARY 'per_rate'));

ALTER TABLE supplier_invoices
    ADD COLUMN prices_include_vat TINYINT(1) NOT NULL DEFAULT 0
        COMMENT 'Convention de saisie des prix : 1 = TTC, 0 = HT';

ALTER TABLE supplier_invoice_lines
    ADD COLUMN vat_code_id BIGINT NULL
        COMMENT 'Code TVA de la ligne',
    ADD COLUMN vat_amount DECIMAL(19,4) NULL
        COMMENT 'TVA facturée saisie (positive)',
    ADD COLUMN declared_base_amount DECIMAL(19,4) NULL
        COMMENT 'Base déclarée d''une ligne de TVA seule (TVA d''importation)',
    ADD CONSTRAINT fk_supplier_invoice_lines_vat_code
        FOREIGN KEY (vat_code_id) REFERENCES vat_codes(id) ON DELETE RESTRICT,
    ADD CONSTRAINT chk_supplier_invoice_lines_vat_amount
        CHECK (vat_amount IS NULL OR vat_amount >= 0),
    ADD CONSTRAINT chk_supplier_invoice_lines_declared_base
        CHECK (declared_base_amount IS NULL OR declared_base_amount > 0);

ALTER TABLE contacts
    ADD COLUMN vat_number VARCHAR(32) NULL
        COMMENT 'Numéro TVA du contact (autre pays, ou TVA suisse en entier)';

ALTER TABLE company_invoice_settings
    ADD COLUMN default_product_price_type VARCHAR(8) NOT NULL DEFAULT 'net'
        COMMENT 'Type de prix par défaut des articles neufs : net, gross',
    ADD COLUMN price_display VARCHAR(8) NOT NULL DEFAULT 'net'
        COMMENT 'Affichage des prix HT ou TTC (story 8.3 de l''Epic 88)',
    ADD CONSTRAINT chk_cis_default_product_price_type
        CHECK (BINARY default_product_price_type IN (BINARY 'net', BINARY 'gross')),
    ADD CONSTRAINT chk_cis_price_display
        CHECK (BINARY price_display IN (BINARY 'net', BINARY 'gross'));
