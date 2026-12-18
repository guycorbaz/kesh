-- Story 101-9a (#2050, P1) — le seuil du compte d'arrondi, réglage de la société
-- (décision de Guy du 2026-12-11).
--
-- `company_invoice_settings.difference_rounding_threshold` : jusqu'à ce montant,
-- l'écran propose le compte de différences d'arrondi pour l'écart d'un règlement
-- par le relevé ; au-delà, un autre traitement ou aucun compte (Story 101-9b).
-- De 0 à 1, 0.05 par défaut. Le serveur ne lit jamais ce seuil : il ne choisit
-- jamais le compte de l'écart, qu'il reçoit de l'utilisateur.
--
-- NON BREAKING au sens du paragraphe P1 (CLAUDE.md, Migration breaking policy) :
-- une colonne pourvue d'un DEFAULT et une contrainte CHECK ; un binaire antérieur
-- lit la table par colonnes nommées et n'écrit jamais la colonne neuve.
-- `kesh_version_min_required` reste inchangé (0.17.6) ; aucune version Cargo
-- n'est relevée pour elle (P2/P2-bis).
--
-- DDL seul, aucune donnée écrite : le DEFAULT d'un ADD COLUMN est du DDL ; ni
-- registre de rejeu ni exemption (P7). Une sauvegarde d'avant cette migration
-- s'importe : la colonne reçoit son défaut. Ligne ajoutée à
-- docs/migrations-idempotence-audit.md (P5).
--
-- Ce que la version précédente voit : elle refuse de démarrer sur une base
-- migrée (sqlx refuse une migration appliquée qu'il ne connaît pas).
--
-- LE SQL QUI DÉFAIT CETTE MIGRATION (P1) :
--   ALTER TABLE company_invoice_settings DROP CONSTRAINT chk_company_invoice_settings_rounding_threshold, DROP COLUMN difference_rounding_threshold;
--   DELETE FROM _sqlx_migrations WHERE version = 20261212000002;
-- Le retour ordinaire reste la sauvegarde d'avant la mise à jour.

ALTER TABLE company_invoice_settings
    ADD COLUMN difference_rounding_threshold DECIMAL(19,4) NOT NULL DEFAULT 0.0500
        COMMENT 'Seuil du compte d''arrondi (0 à 1) : jusqu''à ce montant, l''écran propose le compte de différences d''arrondi pour l''écart d''un règlement ; jamais lu par le serveur',
    ADD CONSTRAINT chk_company_invoice_settings_rounding_threshold
        CHECK (difference_rounding_threshold >= 0 AND difference_rounding_threshold <= 1);
