#!/usr/bin/env bash
# e2e-veille-pool.test.sh — éprouve `scripts/e2e-veille-pool.sh` avec un client SQL factice (aucune base,
# aucun docker). Lançable seul : `bash scripts/tests/e2e-veille-pool.test.sh`.
set -euo pipefail

SCRIPTS_DIR="$(cd "$(dirname "$0")/.." && pwd)"
VEILLE="$SCRIPTS_DIR/e2e-veille-pool.sh"
WORK=$(mktemp -d "${TMPDIR:-/tmp}/e2e-veille-test.XXXXXX")
trap 'rm -rf "$WORK"' EXIT
ECHECS=0
fail() { echo "    ✗ $*"; ECHECS=$((ECHECS + 1)); }
ok() { echo "    ✓ $*"; }

# Client factice : consigne son argv et rend trois lignes de relevé.
cat > "$WORK/client" <<'FACTICE'
#!/usr/bin/env bash
echo "ARGV $*" >> "$STUB_LOG"
if [ -n "${STUB_SANS_PROCESS:-}" ] && [[ "$*" == *innodb_trx* ]]; then echo "ERROR 1227 (42000): Access denied; you need the PROCESS privilege" >&2; exit 1; fi
if [ -n "${STUB_ECHEC:-}" ]; then echo "ERROR 2002 : refus factice" >&2; exit 1; fi
case "$*" in
  *"'processlist'"*) printf 'processlist\t11\tkesh\tSleep\t5\t\t\n' ;;
  *innodb_trx*) printf 'innodb_trx\t12\tRUNNING\t2026-12-22 10:00:00\t\tUPDATE x\n' ;;
  *) printf 'threads_connected\t7\n' ;;
esac
FACTICE
chmod +x "$WORK/client"
export STUB_LOG="$WORK/stub.log"
export KESH_VEILLE_CLIENT="$WORK/client"
SECRET='mdp-distinctif-111-3-Xk9'

echo "cas 1 : arguments manquants et mot de passe absent refusés"
if MYSQL_PWD=x bash "$VEILLE" --hote h --utilisateur u 2>/dev/null; then fail "sans --sortie accepté"; else ok "sans --sortie refusé"; fi
if env -u MYSQL_PWD bash "$VEILLE" --sortie "$WORK/a.tsv" --hote h --utilisateur u 2>/dev/null; then fail "sans MYSQL_PWD accepté"; else ok "sans MYSQL_PWD refusé"; fi
if MYSQL_PWD=x bash "$VEILLE" --sortie "$WORK/a.tsv" --hote h --utilisateur u --utilisateur-session "a'; DROP" 2>/dev/null; then fail "utilisateur injectable accepté"; else ok "utilisateur hors liste blanche refusé"; fi

echo "cas 2 : s'arrête à la fin du PID suivi et relève les trois sources"
sleep 3 & PIDSUIVI=$!
MYSQL_PWD="$SECRET" bash "$VEILLE" --sortie "$WORK/b.tsv" --pid "$PIDSUIVI" --hote h --utilisateur u > "$WORK/b.out" 2>&1 || fail "code de sortie non nul"
grep -q $'\tprocesslist\t11' "$WORK/b.tsv" && ok "processlist relevée" || fail "processlist absente"
grep -q $'\tinnodb_trx\t12' "$WORK/b.tsv" && ok "innodb_trx relevée" || fail "innodb_trx absente"
grep -q $'\tthreads_connected\t7' "$WORK/b.tsv" && ok "Threads_connected relevé" || fail "Threads_connected absent"
tail -n 1 "$WORK/b.tsv" | grep -q "fin du pid $PIDSUIVI" && ok "dernière ligne : fin du pid" || fail "pas de ligne de fin"
[ "$(grep -c $'\tthreads_connected' "$WORK/b.tsv")" -ge 2 ] && ok "au moins deux relevés en 3 s" || fail "moins de deux relevés"

echo "cas 3 : arrêt propre sur SIGTERM"
MYSQL_PWD="$SECRET" bash "$VEILLE" --sortie "$WORK/c.tsv" --hote h --utilisateur u &
V=$!
sleep 2; kill -TERM "$V"; wait "$V" || fail "sortie non nulle sur SIGTERM"
tail -n 1 "$WORK/c.tsv" | grep -q $'\tveille\tfin\tsignal' && ok "fin sur signal consignée" || fail "pas de fin sur signal"

echo "cas 4 : le mot de passe n'apparaît ni dans l'argv ni dans le relevé"
if grep -rqF "$SECRET" "$WORK/b.tsv" "$WORK/c.tsv" "$STUB_LOG" "$WORK/b.out"; then fail "mot de passe divulgué"; else ok "mot de passe absent des traces"; fi

echo "cas 5 : une erreur du client est consignée sans arrêter la veille"
sleep 2 & P2=$!
STUB_ECHEC=1 MYSQL_PWD="$SECRET" bash "$VEILLE" --sortie "$WORK/d.tsv" --pid "$P2" --hote h --utilisateur u >/dev/null 2>&1 || fail "code non nul sur erreur du client"
grep -q $'\tERREUR\t' "$WORK/d.tsv" && ok "erreur consignée" || fail "erreur non consignée"

echo "cas 6 : un relevé existant n'est jamais écrasé"
if MYSQL_PWD=x bash "$VEILLE" --sortie "$WORK/b.tsv" --hote h --utilisateur u 2>/dev/null; then fail "écrasement accepté"; else ok "écrasement refusé"; fi

echo "cas 7 : sans le privilège PROCESS, innodb_trx est en ERREUR mais les deux autres relevés continuent"
sleep 2 & P3=$!
STUB_SANS_PROCESS=1 MYSQL_PWD="$SECRET" bash "$VEILLE" --sortie "$WORK/e.tsv" --pid "$P3" --hote h --utilisateur u >/dev/null 2>&1 || fail "code non nul"
grep -q $'\tERREUR\tinnodb_trx\t' "$WORK/e.tsv" && ok "innodb_trx en ERREUR" || fail "ERREUR innodb_trx absente"
grep -q $'\tprocesslist\t11' "$WORK/e.tsv" && grep -q $'\tthreads_connected\t7' "$WORK/e.tsv" && ok "processlist et Threads_connected relevés" || fail "relevés masqués"

[ "$ECHECS" -eq 0 ] && { echo "OK"; exit 0; } || { echo "$ECHECS échec(s)"; exit 1; }
