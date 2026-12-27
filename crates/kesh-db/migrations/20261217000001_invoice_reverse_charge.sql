-- Story 85-6b1 (Epic 85, TVA-5) — la case « autoliquidation par le preneur ».
--
-- (a) NON BREAKING au sens de P1 (`CLAUDE.md` § Migration breaking policy) :
--     deux ADD COLUMN, l'une à défaut, l'autre nullable ; aucune opération de
--     la liste P3 (ni DROP, ni RENAME, ni MODIFY COLUMN, ni CHANGE COLUMN).
--     Toute ligne existante prend la valeur qui garde son comportement : un
--     code sans l'attribut, une facture sans case (lue comme décochée).
--     `kesh_version_min_required` inchangé, aucun bump Cargo (P2, P2-bis). Un
--     binaire antérieur ne démarre de toute façon pas sur une base migrée
--     (sqlx : migration appliquée inconnue).
-- (b) P7 : DDL seul, aucune ligne écrite — rien à trier (ni registre de rejeu
--     ni exemption).
-- (c) LE SQL QUI DÉFAIT CETTE MIGRATION (P1) — perd l'attribut des codes et
--     les cases des factures :
--       ALTER TABLE vat_codes DROP COLUMN reverse_charge;
--       ALTER TABLE invoices DROP COLUMN reverse_charge;
--       DELETE FROM _sqlx_migrations WHERE version = 20261217000001;
--     Le retour ordinaire reste la sauvegarde d'avant la mise à jour (base,
--     `.keshbackup` et dossier des documents).
-- (d) Fenêtre d'import : les deux colonnes sont inscrites à la liste close des
--     absences admises de kesh-db::backup ; une sauvegarde antérieure se
--     réimporte sans elles, chaque colonne à son défaut (FALSE, NULL).
-- (e) Le DDL n'est pas transactionnel sous MariaDB : un échec entre les deux
--     instructions laisse la première colonne posée ; un rejeu s'arrête alors
--     sur l'erreur 1060 (colonne déjà présente). Retour par le SQL ci-dessus ou
--     par la sauvegarde d'avant la mise à jour. Pas de IF NOT EXISTS
--     (idempotence tracked-by-sqlx).
--
-- Aucune contrainte CHECK : la règle de l'attribut (vente sans taux aux
-- chiffres 220 ou 221) vit dans kesh-core (`valider_code`), comme celles de
-- `form_box` et `rate_category` (C-6b-4) ; une facture validée avant cette
-- migration garde NULL.
--
-- Ligne ajoutée à docs/migrations-idempotence-audit.md (P5). Idempotence :
-- tracked-by-sqlx.

ALTER TABLE vat_codes
    ADD COLUMN reverse_charge BOOLEAN NOT NULL DEFAULT FALSE
        COMMENT 'Autoliquidation par le preneur : propose la case de la facture';

ALTER TABLE invoices
    ADD COLUMN reverse_charge BOOLEAN NULL
        COMMENT 'Case « autoliquidation par le preneur » : NULL = proposition (brouillon), sinon choix ou valeur figée';
