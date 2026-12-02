-- Story 70-1a (#1832, au service de #223) — l'historique DATÉ des prix des
-- articles, et le TYPE d'un article.
--
-- F1 : l'historique (`product_prices`) fait foi ; `products.unit_price` reste,
--      miroir tenu par le dépôt égal au prix de l'entrée la plus récemment
--      datée, et ne sert plus qu'à l'export CSV (DP7 : son retrait, breaking,
--      est tracé par #1833).
-- F3 : la reprise date la première entrée de chaque article existant du jour
--      de sa création, `DATE(created_at)` ; le premier prix valant aussi avant
--      sa date (DP4), cette date ne change aucun prix. Un article modifié avant
--      la migration n'a pas d'historique antérieur : seul son prix courant est
--      repris (les factures passées gardent leurs propres prix).
-- F7 : `product_type` est un code texte (`VARCHAR(32)`), sans ENUM ni CHECK de
--      liste : la liste est tenue dans le code (`kesh_core::products::ProductType`),
--      un type neuf ne demande aucune migration. Les articles existants prennent
--      `other`, sans deviner.
--
-- (a) NON BREAKING au sens de P1 (`CLAUDE.md` § Migration breaking policy) :
--     « sans relever `kesh_version_min_required` et sans corrompre le schéma ».
--     Ajouts seuls — une table, une colonne à DEFAULT, une contrainte — ; aucune
--     colonne lue n'est retirée ni retypée. Comme toute migration, elle empêche
--     le binaire antérieur de DÉMARRER (sqlx refuse une migration inconnue), et
--     ce binaire REFUSE une sauvegarde qui porte `product_prices`
--     (`INVALID_BACKUP_STRUCTURE`). `kesh_version_min_required` reste 0.17.6 :
--     pas de bump, ni de bump Cargo lié (P2, P2-bis). P3 sans objet (aucun DROP,
--     RENAME, MODIFY ni CHANGE).
-- (b) P7 : l'`INSERT` de reprise écrit des données. Entrée de CLASSE A au
--     registre `POST_RESTORE_BACKFILLS` (`crates/kesh-db/src/post_restore.rs`),
--     le SQL rejoué étant cet `INSERT`, recopié À L'IDENTIQUE ; la table est
--     inscrite aux absences admises de l'import (`ABSENCES_ADMISES_EPIC_37`).
--     Une sauvegarde antérieure reçoit ainsi, à l'import, une entrée par article.
-- (c) LE SQL QUI DÉFAIT CETTE MIGRATION (P1), dans cet ordre :
--       DROP TABLE IF EXISTS product_prices;
--       ALTER TABLE products DROP CONSTRAINT IF EXISTS chk_products_product_type_not_empty, DROP COLUMN IF EXISTS product_type;
--       DELETE FROM _sqlx_migrations WHERE version = 20261202000001;
--     Le retour ordinaire reste la sauvegarde d'avant la mise à jour. Les prix
--     datés saisis depuis la mise à jour sont alors perdus ; chaque article
--     garde, dans `products.unit_price`, son dernier prix daté.
-- (d) Le DDL n'est pas transactionnel sous MariaDB. Si l'`INSERT` échoue après
--     le DDL (coupure, disque plein), Kesh refuse ensuite de démarrer (migration
--     « dirty ») : la reprise se fait par le SQL du (c), puis un nouveau
--     démarrage. L'`INSERT` est gardé par son `NOT EXISTS` : il ne crée que les
--     entrées MANQUANTES, ce qui le rend rejouable (rejeu après import compris).
--
-- Idempotence (P5) : `tracked-by-sqlx` (docs/migrations-idempotence-audit.md).
-- Ni `CREATE TABLE IF NOT EXISTS` ni `ADD COLUMN IF NOT EXISTS` :
-- `absences_admises_epic_37_sont_gardees` (`backup.rs`) cherche la forme
-- `CREATE TABLE PRODUCT_PRICES`.

CREATE TABLE product_prices (
    id BIGINT NOT NULL AUTO_INCREMENT,
    product_id BIGINT NOT NULL,
    valid_from DATE NOT NULL,
    unit_price DECIMAL(19,4) NOT NULL,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    CONSTRAINT fk_product_prices_product
        FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE RESTRICT,
    CONSTRAINT uq_product_prices_product_date UNIQUE (product_id, valid_from),
    CONSTRAINT chk_product_prices_unit_price_range
        CHECK (unit_price >= 0 AND unit_price <= 1000000000)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

ALTER TABLE products
    ADD COLUMN product_type VARCHAR(32) NOT NULL DEFAULT 'other',
    ADD CONSTRAINT chk_products_product_type_not_empty
        CHECK (CHAR_LENGTH(TRIM(product_type)) > 0);

INSERT INTO product_prices (product_id, valid_from, unit_price)
SELECT p.id, DATE(p.created_at), p.unit_price
FROM products p
WHERE NOT EXISTS (SELECT 1 FROM product_prices pp WHERE pp.product_id = p.id);
