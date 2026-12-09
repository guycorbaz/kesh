#!/usr/bin/env bash
# normaliser-dump-schema.test.sh — éprouve `scripts/normaliser-dump-schema.sh` (#1471) : un
# dump écrit par le client de la station et le même dump écrit par un client MariaDB rendent
# la MÊME sortie, octet pour octet ; la forme de la station reste telle quelle.
# Lancé par le job `backend` de la CI ; lançable seul.
#
# Surcharge, pour la sonde de mutation seulement : KESH_NORMALISER_SCRIPT (le script éprouvé).

set -euo pipefail

SCRIPTS_DIR="$(cd "$(dirname "$0")/.." && pwd)"
SCRIPT="${KESH_NORMALISER_SCRIPT:-$SCRIPTS_DIR/normaliser-dump-schema.sh}"

WORK=$(mktemp -d "${TMPDIR:-/tmp}/normaliser-dump-test.XXXXXX")
trap 'rm -rf "$WORK"' EXIT

ECHECS=0
fail() { echo "    ✗ $*"; ECHECS=$((ECHECS + 1)); }
ok()   { echo "    ✓ $*"; }

# Le corps commun : une table, ses directives de page, un AUTO_INCREMENT volatil.
corps() {
  cat <<'SQL'
DROP TABLE IF EXISTS `t`;
SQL
  echo "$1"
  cat <<'SQL'
/*!40101 SET @saved_cs_client     = @@character_set_client */;
SQL
  echo "$2"
  cat <<'SQL'
CREATE TABLE `t` (
  `id` bigint(20) NOT NULL AUTO_INCREMENT,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB AUTO_INCREMENT=42 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
SQL
}
# En-tête et pied : $1 = SET NAMES, $2 = ouverture des notes, $3 = fermeture des notes.
dump() { # <names> <cs_client> <notes_ouv> <notes_ferm> <sandbox:0|1>
  # Le client de la station écrit une ligne vide en tête ; un client MariaDB récent,
  # la ligne « sandbox » puis la même ligne vide.
  [ "$5" != 1 ] || printf '%s\n' '/*M!999999\- enable the sandbox mode */ '
  echo
  cat <<'SQL'
/*!40101 SET @OLD_CHARACTER_SET_CLIENT=@@CHARACTER_SET_CLIENT */;
/*!40101 SET @OLD_CHARACTER_SET_RESULTS=@@CHARACTER_SET_RESULTS */;
/*!40101 SET @OLD_COLLATION_CONNECTION=@@COLLATION_CONNECTION */;
SQL
  echo "$1"
  cat <<'SQL'
/*!40103 SET @OLD_TIME_ZONE=@@TIME_ZONE */;
/*!40014 SET @OLD_FOREIGN_KEY_CHECKS=@@FOREIGN_KEY_CHECKS, FOREIGN_KEY_CHECKS=0 */;
SQL
  echo "$3"
  echo "-- commentaire résiduel"
  corps "" "$2"
  echo "$4"
}

STATION_NAMES='/*!50503 SET NAMES utf8mb4 */;'
STATION_CS='/*!50503 SET character_set_client = utf8mb4 */;'
STATION_OUV='/*!40111 SET @OLD_SQL_NOTES=@@SQL_NOTES, SQL_NOTES=0 */;'
STATION_FERM='/*!40111 SET SQL_NOTES=@OLD_SQL_NOTES */;'
MARIADB_NAMES='/*!40101 SET NAMES utf8mb4 */;'
MARIADB_CS='/*!40101 SET character_set_client = utf8mb4 */;'
MARIADB_OUV='/*M!100616 SET @OLD_NOTE_VERBOSITY=@@NOTE_VERBOSITY, NOTE_VERBOSITY=0 */;'
MARIADB_FERM='/*M!100616 SET NOTE_VERBOSITY=@OLD_NOTE_VERBOSITY */;'

dump "$STATION_NAMES" "$STATION_CS" "$STATION_OUV" "$STATION_FERM" 0 > "$WORK/station.sql"
dump "$MARIADB_NAMES" "$MARIADB_CS" "$STATION_OUV" "$STATION_FERM" 1 > "$WORK/mariadb-ancien.sql"
dump "$MARIADB_NAMES" "$MARIADB_CS" "$MARIADB_OUV" "$MARIADB_FERM" 1 > "$WORK/mariadb-recent.sql"

for f in station mariadb-ancien mariadb-recent; do
  bash "$SCRIPT" < "$WORK/$f.sql" > "$WORK/$f.sortie" 2>"$WORK/$f.err" || fail "$f : le filtre échoue : $(cat "$WORK/$f.err")"
done

[ -s "$WORK/station.sortie" ] && ok "la sortie de la station n'est pas vide" || fail "sortie vide"
echo "  la même sortie, octet pour octet"
cmp -s "$WORK/station.sortie" "$WORK/mariadb-ancien.sortie" && ok "client MariaDB (SQL_NOTES) : même sortie que la station" || fail "client MariaDB ancien : sortie différente"
cmp -s "$WORK/station.sortie" "$WORK/mariadb-recent.sortie" && ok "client MariaDB (NOTE_VERBOSITY) : même sortie que la station" || fail "client MariaDB récent : sortie différente"

echo "  la forme de la station reste telle quelle"
grep -qxF "$STATION_NAMES" "$WORK/station.sortie" && ok "SET NAMES de la station gardé" || fail "SET NAMES de la station modifié"
grep -qxF "$STATION_OUV" "$WORK/station.sortie" && grep -qxF "$STATION_FERM" "$WORK/station.sortie" && ok "SQL_NOTES gardé" || fail "SQL_NOTES modifié"
grep -qxF '/*!40101 SET @OLD_CHARACTER_SET_CLIENT=@@CHARACTER_SET_CLIENT */;' "$WORK/station.sortie" && ok "directives /*!40101 … */ d'en-tête conservées" || fail "directive d'en-tête perdue"
grep -qxF '/*!40101 SET character_set_client = @saved_cs_client */;' "$WORK/station.sortie" && ok "directive /*!40101 … @saved_cs_client */ conservée" || fail "directive de page perdue"

echo "  ce qui est retiré ou réécrit"
for f in station mariadb-recent; do
  if grep -qE 'sandbox|NOTE_VERBOSITY|AUTO_INCREMENT=|^--' "$WORK/$f.sortie"; then fail "$f : reste sandbox, NOTE_VERBOSITY, AUTO_INCREMENT ou commentaire"; else ok "$f : aucun reste"; fi
done

echo
if [ "$ECHECS" -eq 0 ]; then echo "✅ aucune assertion en échec"; else echo "❌ $ECHECS assertion(s) en échec"; exit 1; fi
