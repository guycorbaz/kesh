-- NON BREAKING au sens du paragraphe ⚠️ de P1 (CLAUDE.md, Migration breaking
-- policy) : deux colonnes ajoutées, l'une nullable, l'autre à valeur par défaut ;
-- aucune lecture d'un binaire antérieur ne s'y heurte. `kesh_version_min_required`
-- reste inchangé ; aucune version Cargo n'est relevée pour elle (P2/P2-bis).
--
-- Story 67-1a (#401, P1) — frais de rappel encaissés.
--
--   * `company_dunning_settings.fee_income_account_id` : le compte de produit où
--     va la part de frais d'un paiement (D2). NULL = non désigné ; l'écriture
--     d'un règlement qui porte des frais est alors refusée
--     (`DUNNING_FEE_ACCOUNT_NOT_CONFIGURED`). Clé étrangère vers `accounts(id)`
--     sans cascade : un compte désigné ne se supprime pas (précédent des comptes
--     désignés de `company_invoice_settings`).
--   * `invoice_settlements.fee_amount` : la part de frais d'un règlement, au
--     centime (M5). 0 pour tout règlement existant : aucun rattrapage (D7).
--     N'entre pas dans `amount`, que le reste dû lit.
--
-- DDL seul : aucune ligne écrite, ni registre de rejeu ni exemption (P7).
-- Ligne ajoutée à docs/migrations-idempotence-audit.md (P5).
--
-- Ce que la version précédente voit : elle refuse de démarrer sur une base
-- migrée (« was previously applied but is missing ») et refuse toute sauvegarde
-- qui porte les colonnes neuves ; le retour en arrière passe par la sauvegarde
-- d'avant la mise à jour.
--
-- Ordre à l'intégration : cette migration est datée après la dernière de `main`
-- (v0.22.0) ; celle de l'Epic 47 (même release) passe avant elle si sa date est
-- antérieure, sinon après — sqlx applique une migration plus ancienne arrivée
-- après de plus récentes.
ALTER TABLE company_dunning_settings
    ADD COLUMN fee_income_account_id BIGINT NULL,
    ADD CONSTRAINT fk_cds_fee_income_account
        FOREIGN KEY (fee_income_account_id) REFERENCES accounts (id);

ALTER TABLE invoice_settlements
    ADD COLUMN fee_amount DECIMAL(19,2) NOT NULL DEFAULT 0,
    ADD CONSTRAINT chk_invoice_settlements_fee_nonneg CHECK (fee_amount >= 0);
