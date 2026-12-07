-- NON BREAKING au sens du paragraphe P1 (CLAUDE.md, Migration breaking policy) :
-- colonnes ajoutées, nullables ou à valeur par défaut, et une contrainte CHECK qui
-- admet NULL ; un binaire antérieur lit les tables par colonnes nommées et n'écrit
-- jamais les colonnes neuves. `kesh_version_min_required` reste inchangé ; aucune
-- version Cargo n'est relevée pour elle (P2/P2-bis).
--
-- Story 89-1 (#1873, #1913, P1) — la facture d'un lot téléchargé ne part jamais
-- deux fois à la banque.
--
--   * `payment_batches.pain001_first_downloaded_at` : la date du premier
--     téléchargement du fichier, jamais écrasée.
--   * `payment_batches.pain001_download_tracked` : vrai pour un lot créé par un
--     binaire qui trace ses téléchargements, et non restauré depuis. FALSE par
--     défaut : les lots existants, et ceux d'une sauvegarde sans la colonne,
--     tombent dans l'état sûr (« inconnu », traité comme téléchargé), sans
--     qu'aucune ligne soit écrite.
--   * `payment_batches.pain001_xml` : le fichier remis au premier téléchargement,
--     écrit une fois, rendu tel quel ensuite. `utf8mb4_bin` écarte toute
--     comparaison insensible à la casse ou aux accents.
--   * `payment_batches.cancel_declaration` : le motif d'une annulation par un
--     administrateur (`payments_rejected` ou `debit_on_statement`) ; NULL pour une
--     annulation ordinaire, un lot non annulé ou annulé avant cette migration.
--   * `payment_batch_items.released_at` : la libération de la ligne par un
--     administrateur ; la facture sort alors du lot.
--
-- DDL seul : aucune ligne écrite, ni registre de rejeu ni exemption (P7).
-- Ligne ajoutée à docs/migrations-idempotence-audit.md (P5).
--
-- Ce que la version précédente voit : elle refuse de démarrer sur une base
-- migrée (« was previously applied but is missing ») et refuse toute sauvegarde
-- qui porte les colonnes neuves ; le retour en arrière passe par la sauvegarde
-- d'avant la mise à jour.
ALTER TABLE payment_batches
    ADD COLUMN pain001_first_downloaded_at DATETIME(3) NULL DEFAULT NULL AFTER confirmed_at,
    ADD COLUMN pain001_download_tracked BOOLEAN NOT NULL DEFAULT FALSE AFTER pain001_first_downloaded_at,
    ADD COLUMN pain001_xml MEDIUMTEXT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NULL DEFAULT NULL AFTER pain001_download_tracked,
    ADD COLUMN cancel_declaration VARCHAR(32) NULL DEFAULT NULL AFTER pain001_xml,
    ADD CONSTRAINT chk_payment_batches_cancel_declaration
        CHECK (cancel_declaration IS NULL OR cancel_declaration IN ('payments_rejected', 'debit_on_statement'));

ALTER TABLE payment_batch_items
    ADD COLUMN released_at DATETIME(3) NULL DEFAULT NULL AFTER amount;
