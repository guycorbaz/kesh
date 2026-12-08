#!/usr/bin/env bash
# normaliser-dump-schema.sh — filtre (entrée standard vers sortie standard) qui ramène un
# dump `--no-data` du schéma à la forme VERSIONNÉE du squash de test
# (`crates/kesh-db/test-schema/0001_schema_squash.sql`, produit par le client `mysqldump`
# 8.4 de la station), quel que soit le client qui l'a écrit (#1471). Appelé par
# `scripts/regen-test-schema.sh` ; testé par `scripts/tests/normaliser-dump-schema.test.sh`.
#
# Liste EXACTE de ce qui est retouché (le § 6 de regen-test-schema.sh la reprend) :
#   (a) ` AUTO_INCREMENT=<n>` — volatil ;
#   (b) lignes de commentaire `--` et lignes vides multiples ;
#   (c) un client MariaDB écrit autrement les mêmes directives : elles sont RÉÉCRITES vers
#       la forme versionnée — `/*!40101 SET NAMES utf8mb4 */` et
#       `/*!40101 SET character_set_client = utf8mb4 */` vers `/*!50503 … */`, les deux
#       lignes `NOTE_VERBOSITY` (`/*M!100616 … */`) vers les deux lignes `SQL_NOTES`
#       (`/*!40111 … */`) ;
#   (d) la ligne `/*M!999999\- enable the sandbox mode */`, que seul un client MariaDB
#       récent ajoute, est RETIRÉE (la ligne vide qui la suit tient la place de celle que
#       le client de la station écrit en tête).
# Rien d'autre n'est retouché : les directives `/*!40101 … */` d'en-tête et de pied sont
# CONSERVÉES telles quelles.

set -euo pipefail

sed -E \
  -e 's/ AUTO_INCREMENT=[0-9]+//g' \
  -e '/^\/\*M!999999\\- enable the sandbox mode \*\//d' \
  -e 's|^/\*!40101 SET NAMES utf8mb4 \*/;|/*!50503 SET NAMES utf8mb4 */;|' \
  -e 's|^/\*!40101 SET character_set_client = utf8mb4 \*/;|/*!50503 SET character_set_client = utf8mb4 */;|' \
  -e 's|^/\*M!100616 SET @OLD_NOTE_VERBOSITY=@@NOTE_VERBOSITY, NOTE_VERBOSITY=0 \*/;|/*!40111 SET @OLD_SQL_NOTES=@@SQL_NOTES, SQL_NOTES=0 */;|' \
  -e 's|^/\*M!100616 SET NOTE_VERBOSITY=@OLD_NOTE_VERBOSITY \*/;|/*!40111 SET SQL_NOTES=@OLD_SQL_NOTES */;|' \
  | { grep -vE '^--' || true; } | cat -s
