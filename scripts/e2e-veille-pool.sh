#!/usr/bin/env bash
# e2e-veille-pool.sh — la veille du pool de connexions pendant un E2E complet (story 111-3, #1666).
#
# Relève, chaque seconde, trois choses côté MariaDB et les écrit dans un fichier horodaté :
#   - `information_schema.processlist`  : les sessions de l'utilisateur de la base de l'E2E, une ligne par session :
#       horodatage, `processlist`, ID, USER, DB, HOST, COMMAND, TIME, STATE, INFO (200 premiers caractères) ;
#   - `information_schema.innodb_trx`   : les transactions ouvertes ;
#   - `Threads_connected`               : le nombre de connexions du serveur.
# Elle n'écrit rien dans la base (ses requêtes sont des SELECT), ne touche à aucun code de Kesh, et ne fait QUE lire. Son seul but :
# qu'au premier « pool timed out » d'une cascade, on sache qui tenait les connexions (hypothèses H1 à H4
# de la fiche 111-3). Elle ne conclut sur aucune cause.
#
# Usage :
#   MYSQL_PWD=… scripts/e2e-veille-pool.sh --sortie FICHIER [--pid PID] [--intervalle SECONDES]
#       (--conteneur NOM | --hote HOTE --port PORT) --utilisateur UTILISATEUR
#       [--utilisateur-session UTILISATEUR_DES_SESSIONS_A_RELEVER]
#
#   --sortie              fichier de relevé (créé, jamais écrasé ; son nom, avec le jour et l'heure, est au choix de l'appelant).
#   --pid                 s'arrête quand ce processus n'existe plus (le runner Playwright, par exemple).
#   --conteneur           passe par `docker exec -e MYSQL_PWD NOM mariadb` ; sinon `mariadb -h HOTE -P PORT`.
#   --utilisateur         compte de connexion à la veille. `innodb_trx` exige le privilège PROCESS (que `kesh` n'a
#                         pas : sa requête rend alors ERREUR, les deux autres relevés continuent) ; le serveur
#                         d'exécution se connecte donc en `root` de la base de dev (le compte n'est pas en lecture seule ; ce sont les requêtes du script qui le sont).
#   --utilisateur-session compte dont on relève les sessions (par défaut : le même ; c'est celui de la
#                         `DATABASE_URL` du backend de l'E2E).
# Le mot de passe se prend dans `MYSQL_PWD` : jamais en argument, jamais affiché ni écrit au relevé.
# Arrêt propre : SIGTERM, ou fin du PID donné ; la dernière ligne du relevé dit pourquoi. SIGINT n'est pas garanti :
# lancée en arrière-plan (`&`) depuis un shell non interactif, la veille hérite de SIGINT ignoré ; arrêter par `kill -TERM`.
# Chaque appel du client SQL est enveloppé dans `timeout 10` : un client bloqué (serveur saturé, connexion ou requête
# qui ne rend pas) est tué au bout de 10 s et consigné en ERREUR. Le signal d'arrêt ne coupe pas le tour en cours :
# les trois sources du tour sont encore interrogées, si bien que l'arrêt par `kill -TERM` suivi de `wait` peut
# attendre jusqu'à trois fois la borne (30 s) quand le serveur ne répond plus, une seconde dans le cas ordinaire.
# Variables d'injection (tests) : KESH_VEILLE_CLIENT remplace la commande du client SQL ; KESH_VEILLE_BORNE
# remplace la borne de 10 s (non validée : variable de test ; 0 désactive la borne).

set -euo pipefail

BORNE=${KESH_VEILLE_BORNE:-10}
SORTIE=""; PID=""; INTERVALLE=1; CONTENEUR=""; HOTE=""; PORT=""; UTIL=""; UTIL_SESSION=""

usage() { sed -n '2,30p' "$0" >&2; exit 2; }
while [ $# -gt 0 ]; do
  case "$1" in
    --sortie) SORTIE=${2:?}; shift 2 ;;
    --pid) PID=${2:?}; shift 2 ;;
    --intervalle) INTERVALLE=${2:?}; shift 2 ;;
    --conteneur) CONTENEUR=${2:?}; shift 2 ;;
    --hote) HOTE=${2:?}; shift 2 ;;
    --port) PORT=${2:?}; shift 2 ;;
    --utilisateur) UTIL=${2:?}; shift 2 ;;
    --utilisateur-session) UTIL_SESSION=${2:?}; shift 2 ;;
    -h|--help) usage ;;
    *) echo "argument inconnu : $1" >&2; usage ;;
  esac
done

[ -n "$SORTIE" ] || { echo "--sortie est obligatoire" >&2; usage; }
[ -n "$UTIL" ] || { echo "--utilisateur est obligatoire" >&2; usage; }
[ -n "$CONTENEUR" ] || [ -n "$HOTE" ] || [ -n "${KESH_VEILLE_CLIENT:-}" ] || { echo "--conteneur ou --hote est obligatoire" >&2; usage; }
[ -n "${MYSQL_PWD:-}" ] || { echo "MYSQL_PWD est vide : le mot de passe se pose dans l'environnement" >&2; exit 2; }
[ -e "$SORTIE" ] && { echo "le fichier de relevé existe déjà : $SORTIE" >&2; exit 2; }
[[ "$INTERVALLE" =~ ^[0-9]+$ ]] && [ "$INTERVALLE" -ge 1 ] || { echo "--intervalle : entier >= 1" >&2; exit 2; }
[ -z "$PID" ] || [[ "$PID" =~ ^[0-9]+$ ]] || { echo "--pid : entier" >&2; exit 2; }
[ -n "$UTIL_SESSION" ] || UTIL_SESSION=$UTIL
# L'utilisateur entre dans une requête : liste blanche de caractères.
[[ "$UTIL_SESSION" =~ ^[A-Za-z0-9_.-]+$ ]] || { echo "--utilisateur-session : caractères [A-Za-z0-9_.-] seulement" >&2; exit 2; }

CLIENT=()
if [ -n "${KESH_VEILLE_CLIENT:-}" ]; then
  read -r -a CLIENT <<< "$KESH_VEILLE_CLIENT"
elif [ -n "$CONTENEUR" ]; then
  CLIENT=(docker exec -e MYSQL_PWD "$CONTENEUR" mariadb --connect-timeout=5 -u "$UTIL")
else
  CLIENT=(mariadb --connect-timeout=5 -h "$HOTE" -P "${PORT:-3306}" -u "$UTIL")
fi

# Une requête par appel : l'échec de l'une (innodb_trx exige le privilège PROCESS, que `kesh` n'a pas)
# ne masque pas les deux autres. Pour `innodb_trx` et les sessions des AUTRES comptes, se connecter en `root`.
REQ_PROCESSLIST="SELECT 'processlist', ID, USER, IFNULL(DB,''), HOST, COMMAND, TIME, IFNULL(STATE,''), IFNULL(LEFT(REPLACE(INFO,'\n',' '),200),'') FROM information_schema.processlist WHERE USER = '${UTIL_SESSION}' ORDER BY ID"
REQ_TRX="SELECT 'innodb_trx', trx_mysql_thread_id, trx_state, trx_started, IFNULL(trx_wait_started,''), IFNULL(LEFT(REPLACE(trx_query,'\n',' '),200),'') FROM information_schema.innodb_trx ORDER BY trx_started"
REQ_THREADS="SELECT 'threads_connected', VARIABLE_VALUE FROM information_schema.global_status WHERE VARIABLE_NAME = 'THREADS_CONNECTED'"

MOTIF="signal"
ARRET=0
trap 'ARRET=1; MOTIF="signal"' TERM INT HUP

: > "$SORTIE"
horodatage() { date -u +%Y-%m-%dT%H:%M:%S.%3NZ; }
echo "$(horodatage)	veille	debut	intervalle=${INTERVALLE}s	sessions_de=${UTIL_SESSION}	pid_suivi=${PID:-aucun}" >> "$SORTIE"

while [ "$ARRET" -eq 0 ]; do
  if [ -n "$PID" ] && ! kill -0 "$PID" 2>/dev/null; then MOTIF="fin du pid ${PID}"; break; fi
  TS=$(horodatage)
  for REQ in "$REQ_PROCESSLIST" "$REQ_TRX" "$REQ_THREADS"; do
    NOM=${REQ#SELECT \'}; NOM=${NOM%%\'*}
    if SORTIE_SQL=$(timeout "$BORNE" "${CLIENT[@]}" --batch --skip-column-names -e "$REQ" 2>&1); then
      if [ -n "$SORTIE_SQL" ]; then
        while IFS= read -r ligne; do printf '%s\t%s\n' "$TS" "$ligne"; done <<< "$SORTIE_SQL" >> "$SORTIE"
      else
        printf '%s\tvide\t%s\n' "$TS" "$NOM" >> "$SORTIE"
      fi
    else
      RC=$?
      [ "$RC" -ne 124 ] || SORTIE_SQL="délai de ${BORNE} s dépassé, client tué"
      # Le message du client peut citer l'hôte ; jamais le mot de passe (MYSQL_PWD n'est pas dans l'argv).
      printf '%s\tERREUR\t%s\t%s\n' "$TS" "$NOM" "$(printf '%s' "$SORTIE_SQL" | grep -v '^-' | head -n 2 | tr '\n\t' '  ')" >> "$SORTIE"
    fi
  done
  sleep "$INTERVALLE" & wait $! 2>/dev/null || true
done

echo "$(horodatage)	veille	fin	${MOTIF}" >> "$SORTIE"
