-- Non breaking (P1, P3) : une table neuve et deux ADD COLUMN, l'une pourvue d'un
-- défaut, l'autre facultative. Un binaire antérieur ne lit pas la table, lit leases
-- par colonnes nommées et n'écrit pas les neuves ; kesh_version_min_required ne
-- change pas.
--
-- Story 116-3 (refs #223) — les personnes du bail : cotitulaires, conjoint, garant et
-- occupants, et deux aide-mémoire de la fiche. Aucune facture, aucun rappel, aucun
-- rapprochement ne les lit : le destinataire reste leases.contact_id.
--
-- lease_parties.role : comparé en binaire, la collation ignorant la casse ;
-- « tenant » est un cotitulaire, non le destinataire des factures. Ni part, ni montant.
-- Pas de created_at : la liste se remplace en bloc à chaque modification de la fiche,
-- et les dates se lisent au journal d'audit.
--
-- leases.joint_liability : NULL = non renseigné, distinct de FALSE.
--
-- Aucune écriture de données (P7 : rien à trier). Ligne ajoutée à
-- docs/migrations-idempotence-audit.md (P5).
--
-- Retour en arrière (la sauvegarde d'avant la mise à jour reste la voie normale), à
-- jouer avant celui de 20261224000002, la table citant leases :
--   DROP TABLE lease_parties;
--   ALTER TABLE leases DROP COLUMN joint_liability, DROP COLUMN family_home;
--   DELETE FROM _sqlx_migrations WHERE version = 20261227000002;
CREATE TABLE lease_parties (
    id BIGINT NOT NULL AUTO_INCREMENT,
    lease_id BIGINT NOT NULL,
    contact_id BIGINT NOT NULL,
    role VARCHAR(16) NOT NULL,
    PRIMARY KEY (id),
    CONSTRAINT fk_lease_parties_lease
        FOREIGN KEY (lease_id) REFERENCES leases(id) ON DELETE RESTRICT,
    CONSTRAINT fk_lease_parties_contact
        FOREIGN KEY (contact_id) REFERENCES contacts(id) ON DELETE RESTRICT,
    CONSTRAINT uq_lease_parties_lease_contact UNIQUE (lease_id, contact_id),
    CONSTRAINT chk_lease_parties_role
        CHECK (BINARY role IN ('tenant', 'spouse', 'guarantor', 'occupant')),
    INDEX idx_lease_parties_contact (contact_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

ALTER TABLE leases
    ADD COLUMN family_home BOOLEAN NOT NULL DEFAULT FALSE
        COMMENT 'Logement de la famille ; aide-mémoire, sans effet',
    ADD COLUMN joint_liability BOOLEAN NULL
        COMMENT 'Solidarité entre locataires ; NULL = non renseigné ; aide-mémoire, sans effet';
