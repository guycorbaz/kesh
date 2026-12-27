-- Non breaking (P1, P3) : ADD COLUMN avec défaut, seulement. Un binaire antérieur
-- lit companies par colonnes nommées et n'écrit pas la neuve ;
-- kesh_version_min_required ne change pas.
--
-- Story 80-6, lot B (refs #223) — le réglage « Gérer des loyers et des baux » de la
-- société. Il décide d'un seul effet : montrer ou cacher le groupe « Loyers et baux »
-- du menu. Il ne garde ni page, ni route, ni donnée.
--
-- Défaut FALSE : une société ne voit pas ce groupe avant qu'un administrateur ne
-- coche la case.
--
-- Aucune écriture de données (P7 : rien à trier). Ligne ajoutée à
-- docs/migrations-idempotence-audit.md (P5).
--
-- Retour en arrière (la sauvegarde d'avant la mise à jour reste la voie normale) :
--   ALTER TABLE companies DROP COLUMN manages_leases;
--   DELETE FROM _sqlx_migrations WHERE version = 20261227000001;
ALTER TABLE companies
    ADD COLUMN manages_leases BOOLEAN NOT NULL DEFAULT FALSE
        COMMENT 'Affiche le groupe « Loyers et baux » du menu ; ne garde ni page ni route';
