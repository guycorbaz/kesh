-- EXTRAIT de `crates/kesh-db/migrations/20261202000001_product_prices.sql`
-- (Story 70-1a, #1832), rejoué après un restore d'installation.
--
-- POURQUOI UN EXTRAIT ET PAS LE FICHIER ENTIER : la migration source mêle DDL et
-- données. La rejouer en bloc échouerait dès son `CREATE TABLE` (erreur MariaDB
-- 1050, table déjà présente). Seul l'`INSERT` de reprise est rejouable ; il est
-- recopié ci-dessous VERBATIM.
--
-- CLASSE A — rejeu INCONDITIONNEL. L'unique instruction est un `INSERT` qui
-- n'écrit que pour un article SANS AUCUNE entrée d'historique, état que
-- l'invariant de F2 interdit sur toute base cohérente (`remove_price` refuse de
-- retirer la dernière entrée). Elle ne modifie ni ne supprime aucune ligne, donc
-- n'écrase jamais une valeur de l'utilisateur ; sur une sauvegarde complète, son
-- rejeu est sans effet. Une sauvegarde antérieure (sans la table, ou avec la
-- colonne `products.product_type` mais sans la table) reçoit une entrée par
-- article, au prix de `products.unit_price`, datée de `DATE(created_at)`.

INSERT INTO product_prices (product_id, valid_from, unit_price)
SELECT p.id, DATE(p.created_at), p.unit_price
FROM products p
WHERE NOT EXISTS (SELECT 1 FROM product_prices pp WHERE pp.product_id = p.id);
