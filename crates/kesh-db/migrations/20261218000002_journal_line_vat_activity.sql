-- Story 86-3b (Epic 86, TVA-6) — l'activité d'une ligne d'exportation (TDFN et
-- taux forfaitaire) : une ligne de base d'une vente au chiffre 220 peut porter
-- l'activité dont elle relève, pour compter à la part de cette activité
-- (art. 86 OTVA ; décision du décideur TVA sur Q-3-8). NULL = non ventilée.
--
-- (a) NON BREAKING au sens de P1 (`CLAUDE.md` § Migration breaking policy) :
--     sur journal_entry_lines, un ADD COLUMN nullable, une clé étrangère, un
--     CHECK et un index ; aucune opération de la liste P3 (ni DROP, ni RENAME,
--     ni MODIFY COLUMN, ni CHANGE COLUMN). Une ligne existante reçoit NULL (non
--     ventilée) : son comportement ne change pas, et elle satisfait le CHECK.
--     `kesh_version_min_required` inchangé, aucun bump Cargo (P2, P2-bis). Un
--     binaire antérieur ne démarre de toute façon pas sur une base migrée
--     (sqlx : migration appliquée inconnue).
-- (b) P7 : DDL seul, aucune ligne écrite — rien à trier (ni registre de rejeu
--     ni exemption).
-- (c) LE SQL QUI DÉFAIT CETTE MIGRATION (P1), dans cet ordre — perd l'activité
--     des lignes d'exportation (elles redeviennent non ventilées). MariaDB n'a
--     pas DROP CHECK (erreur 1064) :
--       ALTER TABLE journal_entry_lines DROP FOREIGN KEY fk_jel_vat_activity,
--           DROP CONSTRAINT chk_jel_vat_activity_on_base,
--           DROP INDEX idx_jel_vat_activity, DROP COLUMN vat_activity_id;
--       DELETE FROM _sqlx_migrations WHERE version = 20261218000002;
--     Le retour ordinaire reste la sauvegarde d'avant la mise à jour (base,
--     `.keshbackup` et dossier des documents).
-- (d) Fenêtre d'import : la colonne journal_entry_lines.vat_activity_id est
--     inscrite à la liste close des absences admises de kesh-db::backup ; une
--     sauvegarde antérieure se réimporte, ses lignes non ventilées (NULL).
-- (e) Le DDL n'est pas transactionnel sous MariaDB, mais l'instruction est
--     unique : un rejeu hors sqlx s'arrête sur l'erreur 1060 (colonne déjà
--     présente). Pas de IF NOT EXISTS (idempotence tracked-by-sqlx).
-- (f) Chaque contrainte est jouée sur une base éphémère MariaDB par
--     crates/kesh-db/tests/journal_lines_vat_schema.rs (Story 86-3b, AC-1).
--
-- Le CHECK garde la base ; la règle elle-même (vente au chiffre 220, année en
-- TDFN ou au taux forfaitaire) vit dans kesh-core
-- (`controler_activites_d_exportation`), qui refuse proprement, ligne nommée,
-- avant d'atteindre le CHECK. Clé étrangère RESTRICT : une activité employée par
-- une ligne ne se supprime pas (dépôt : 409 VAT_ACTIVITY_IN_USE).
--
-- Ligne ajoutée à docs/migrations-idempotence-audit.md (P5). Idempotence :
-- tracked-by-sqlx.

ALTER TABLE journal_entry_lines
    ADD COLUMN vat_activity_id BIGINT NULL
        COMMENT 'Activité d''une ligne d''exportation (TDFN, taux forfaitaire), NULL = non ventilée',
    ADD CONSTRAINT fk_jel_vat_activity FOREIGN KEY (vat_activity_id)
        REFERENCES vat_activities(id) ON DELETE RESTRICT,
    ADD CONSTRAINT chk_jel_vat_activity_on_base
        CHECK (vat_activity_id IS NULL
            OR (vat_code_id IS NOT NULL AND BINARY vat_role = BINARY 'base')),
    ADD INDEX idx_jel_vat_activity (vat_activity_id);
