-- Story 86-1a (Epic 86, TVA-6) — les activités TVA, leurs taux nets par année
-- (TDFN et taux forfaitaire) et le code d'activité d'un code TVA.
--
-- (a) NON BREAKING au sens de P1 (`CLAUDE.md` § Migration breaking policy) :
--     deux CREATE TABLE de tables neuves et, sur vat_codes, un ADD COLUMN
--     nullable, un ADD CONSTRAINT (clé étrangère) et un ADD INDEX ; aucune
--     opération de la liste P3 (ni DROP, ni RENAME, ni MODIFY COLUMN, ni CHANGE
--     COLUMN). Un code existant reçoit NULL (aucune activité) : son
--     comportement ne change pas. `kesh_version_min_required` inchangé, aucun
--     bump Cargo (P2, P2-bis). Un binaire antérieur ne démarre de toute façon
--     pas sur une base migrée (sqlx : migration appliquée inconnue).
-- (b) P7 : DDL seul, aucune ligne écrite — rien à trier (ni registre de rejeu
--     ni exemption).
-- (c) LE SQL QUI DÉFAIT CETTE MIGRATION (P1), dans cet ordre — perd les
--     activités, leurs taux nets et le code d'activité des codes TVA. Défaire
--     d'abord 20261218000002, dont une clé étrangère vise vat_activities :
--       ALTER TABLE vat_codes DROP FOREIGN KEY fk_vat_codes_activity,
--           DROP INDEX idx_vat_codes_activity, DROP COLUMN activity_id;
--       DROP TABLE vat_net_rates;
--       DROP TABLE vat_activities;
--       DELETE FROM _sqlx_migrations WHERE version = 20261218000001;
--     Le retour ordinaire reste la sauvegarde d'avant la mise à jour (base,
--     `.keshbackup` et dossier des documents).
-- (d) Fenêtre d'import : les deux tables et la colonne vat_codes.activity_id
--     sont inscrites à la liste close des absences admises de kesh-db::backup ;
--     une sauvegarde antérieure se réimporte sans activité ni taux, codes sans
--     activité.
-- (e) Le DDL n'est pas transactionnel sous MariaDB : un échec de la deuxième
--     ou de la troisième instruction laisse les premières posées ; un rejeu
--     s'arrête alors sur l'erreur 1050 (table déjà présente). Retour par le SQL
--     ci-dessus ou par la sauvegarde d'avant la mise à jour. Pas de IF NOT
--     EXISTS (idempotence tracked-by-sqlx).
-- (f) T0 : chaque contrainte est jouée sur une base éphémère MariaDB par les
--     tests de crates/kesh-db/tests/vat_activities_schema.rs (Story 86-1a,
--     AC-1 f).
--
-- Le numéro d'activité est contrôlé À L'OCTET (BINARY … REGEXP) : cinq
-- chiffres, ou T suivi de quatre chiffres (activityID d'eCH-0217) ; la liste
-- des codes techniques connus n'est pas en CHECK, elle vit dans kesh-vat. Les
-- deux méthodes d'un taux net sont déclarées d'emblée. La règle du code
-- d'activité d'un code TVA vit dans kesh-core (`valider_code`, Story 86-1b),
-- sans CHECK, comme les autres règles des codes. Clés étrangères RESTRICT : la
-- suppression d'une activité supprime ses taux explicitement (dépôt), jamais
-- par CASCADE.
--
-- Ligne ajoutée à docs/migrations-idempotence-audit.md (P5). Idempotence :
-- tracked-by-sqlx.

CREATE TABLE vat_activities (
    id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    company_id BIGINT NOT NULL,
    activity_number VARCHAR(5) NOT NULL
        COMMENT 'activityID eCH-0217 : cinq chiffres, ou T + quatre chiffres',
    label VARCHAR(128) NOT NULL,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    version INT NOT NULL DEFAULT 0,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    CONSTRAINT fk_vat_activities_company FOREIGN KEY (company_id)
        REFERENCES companies(id) ON DELETE RESTRICT,
    CONSTRAINT uq_vat_activities_company_number UNIQUE (company_id, activity_number),
    CONSTRAINT chk_vat_activities_number
        CHECK (BINARY activity_number REGEXP '^([0-9]{5}|T[0-9]{4})$'),
    CONSTRAINT chk_vat_activities_label_not_empty CHECK (CHAR_LENGTH(TRIM(label)) > 0),
    INDEX idx_vat_activities_company_active (company_id, active)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE vat_net_rates (
    id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    company_id BIGINT NOT NULL,
    activity_id BIGINT NOT NULL,
    year SMALLINT NOT NULL
        COMMENT 'Année civile, comme vat_years',
    method VARCHAR(16) NOT NULL
        COMMENT 'net_tax_rate, flat_rate',
    rate DECIMAL(5,2) NOT NULL
        COMMENT 'Taux en pour-cent, tel que l''AFC l''applique',
    own_rate BOOLEAN NOT NULL DEFAULT TRUE
        COMMENT 'Taux propre de l''activité (C-0-8)',
    granted_on DATE NULL,
    afc_reference VARCHAR(64) NULL,
    version INT NOT NULL DEFAULT 0,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    CONSTRAINT fk_vat_net_rates_company FOREIGN KEY (company_id)
        REFERENCES companies(id) ON DELETE RESTRICT,
    CONSTRAINT fk_vat_net_rates_activity FOREIGN KEY (activity_id)
        REFERENCES vat_activities(id) ON DELETE RESTRICT,
    CONSTRAINT uq_vat_net_rates_activity_year UNIQUE (activity_id, year),
    CONSTRAINT chk_vat_net_rates_year CHECK (year BETWEEN 1000 AND 9999),
    CONSTRAINT chk_vat_net_rates_method
        CHECK (BINARY method IN (BINARY 'net_tax_rate', BINARY 'flat_rate')),
    CONSTRAINT chk_vat_net_rates_rate CHECK (rate > 0 AND rate <= 100),
    CONSTRAINT chk_vat_net_rates_afc_reference
        CHECK (afc_reference IS NULL OR CHAR_LENGTH(TRIM(afc_reference)) > 0),
    INDEX idx_vat_net_rates_company_year (company_id, year)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

ALTER TABLE vat_codes
    ADD COLUMN activity_id BIGINT NULL
        COMMENT 'Activité dont le taux net de l''année sert au décompte ; le taux de la ligne reste le taux légal de rate_category (code d''activité) ; NULL hors TDFN et taux forfaitaire',
    ADD CONSTRAINT fk_vat_codes_activity FOREIGN KEY (activity_id)
        REFERENCES vat_activities(id) ON DELETE RESTRICT,
    ADD INDEX idx_vat_codes_activity (activity_id);
