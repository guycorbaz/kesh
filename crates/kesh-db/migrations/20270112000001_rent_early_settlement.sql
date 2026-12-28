-- Story 116-1 (#223) — un loyer réglé jusqu'à un mois avant la date de sa facture :
-- la contrainte `chk_invoices_paid_at_after_date` de
-- `20260419000001_invoice_paid_at.sql` est remplacée, sous le même nom.
--
-- NON BREAKING (P1, P3 de la Migration breaking policy du CLAUDE.md) : la contrainte
-- s'élargit, aucune colonne ne change, toute ligne existante la satisfait déjà.
-- `kesh_version_min_required` reste 0.17.6 ; aucune version Cargo n'est relevée pour elle
-- (P2, P2-bis). Comme toute migration, elle empêche le binaire antérieur de démarrer sur
-- une base migrée.
--
-- DDL seul : aucune ligne écrite, rien à trier au registre de rejeu (P7).
-- Ligne tenue à docs/migrations-idempotence-audit.md (P5).
--
-- UNE instruction : la table n'est jamais sans contrainte, et la rejouer rend le même
-- schéma.
--
-- ⚠️ `<=>`, jamais `=` : `lease_kind` est vide sur toute facture ordinaire. `=` y rendrait
-- NULL, et un CHECK de valeur inconnue PASSE : la contrainte ne protégerait plus que les
-- factures de décompte.
--
-- La base est plus large que le code sur un point : elle ne lit pas les lignes, donc pas
-- la TVA. Un loyer soumis à la TVA garde sa tolérance d'un jour dans le code seulement
-- (`RENT_ADVANCE_ALLOWED_SQL`, `repositories/reconciliation.rs`).
--
-- Le retour en arrière passe par la sauvegarde d'avant la mise à jour, ou par le SQL qui
-- la défait. Il se joue AVANT celui de `20261226000001_invoice_lease_link.sql`, qui retire
-- la colonne `lease_kind` que cette contrainte lit. Il ÉCHOUE, sans rien changer, s'il
-- existe un loyer payé plus d'un jour avant la date de sa facture : annuler d'abord ces
-- règlements :
--
--   ALTER TABLE invoices
--       DROP CONSTRAINT chk_invoices_paid_at_after_date,
--       ADD CONSTRAINT chk_invoices_paid_at_after_date
--           CHECK (paid_at IS NULL OR DATE(paid_at) >= date - INTERVAL 1 DAY);
--   DELETE FROM _sqlx_migrations WHERE version = 20270112000001;

ALTER TABLE invoices
    DROP CONSTRAINT chk_invoices_paid_at_after_date,
    ADD CONSTRAINT chk_invoices_paid_at_after_date
        CHECK (paid_at IS NULL
               OR DATE(paid_at) >= date - INTERVAL 1 DAY
               OR (lease_kind <=> 'rent' AND DATE(paid_at) >= date - INTERVAL 1 MONTH));
