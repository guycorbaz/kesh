#!/bin/bash
# recette.sh — recette des scripts Synology de sauvegarde et de restauration
# (Story 15-14b, #575). Rejoue kesh-dump.sh et kesh-restore.sh TELS QUE LIVRÉS, avec
# les comptes et le fichier d'options écrits comme le manuel d'administration les
# donne, sur des conteneurs et un réseau DE TEST nommés « kesh-recette-synology* »,
# détruits à la fin (et à l'interruption). Ne touche à aucun autre conteneur —
# jamais kesh-mariadb-dev.
#
# Usage, depuis la racine du dépôt : bash scripts/synology/recette.sh
# Prérequis : docker avec le plugin compose v2, sqlx (migrations du dépôt),
# python3, openssl, et l'image mariadb:10.11 (tirée si absente). Hors gate (≈ 2 min) ;
# documentée dans docs/testing.md. Sortie : un compte rendu par étape, puis
# « RECETTE VERTE » (code 0) ou « RECETTE ROUGE » (code 1).
#
# Section 0 seule (Story 26-3, #619) : RECETTE_SECTION=0 bash scripts/synology/recette.sh
# joue la garde de kesh-restore.sh contre un FAUX docker (fonction bash exportée dans le
# sous-shell de chaque cas), puis sort, avant toute mise en place. Prérequis de ce mode :
# bash, coreutils (mktemp, mkdir, rm, rmdir, cat, dirname, sha256sum, wc, head, seq, tr, tail,
# cut), gzip,
# grep, awk — ni
# docker, ni openssl, ni sqlx, ni python3, ni réseau : la seule trap posée avant la
# section 0 efface le dossier de travail, sans appeler docker. C'est le mode des preuves
# de mutation de la garde.
#
# Ce qui n'est PAS rejoué : DSM (Planificateur de tâches, Hyper Backup, Snapshot
# Replication, paquet MariaDB 10) ; root (les scripts tournent ici sous
# l'utilisateur courant ; chown/chmod des .cnf passent par un conteneur root).
set -uo pipefail
RACINE=$(cd "$(dirname "$0")/../.." && pwd -P)
SCRIPTS=$RACINE/scripts/synology
MANUEL=$RACINE/docs/manual/fr/admin-manual.tex
NOM=kesh-recette-synology
NET=$NOM-reseau; DB=$NOM-db; export COMPOSE_PROJECT_NAME=$NOM
IMG=mariadb:10.11
ECHECS=0
case "${RECETTE_SECTION:-}" in ''|0) ;; *) echo "RECETTE_SECTION : seule la valeur 0 est reconnue (« ${RECETTE_SECTION} »)"; exit 2;; esac
ok()  { echo "  OK    $*"; }
ko()  { echo "  ÉCHEC $*"; ECHECS=$((ECHECS+1)); }
verifier() { if [ "$2" = "$3" ]; then ok "$1 ($2)"; else ko "$1 : $2, attendu $3"; fi; }
verdict() { echo; if [ "$ECHECS" -eq 0 ]; then echo "RECETTE VERTE"; exit 0; else echo "RECETTE ROUGE ($ECHECS échec(s))"; exit 1; fi; }
W=$(mktemp -d "${TMPDIR:-/tmp}/$NOM.XXXXXX")
# Trap MINIMALE jusqu'après la section 0 : elle n'appelle pas docker (C-26-3-21).
trap 'rm -rf "$W"' EXIT

# Section 0 — la garde de kesh-restore.sh (étape 1) contre un FAUX docker. Aucun vrai
# conteneur n'est lu ni créé. Le faux est une FONCTION bash exportée, non un exécutable
# du PATH : kesh-restore.sh réécrit son PATH (/usr/local/bin:/usr/bin:/bin en tête), qui
# masquerait un faux placé devant ; une fonction exportée est importée par le bash du
# script et précède toute recherche dans le PATH. Elle n'est DÉFINIE et EXPORTÉE que dans
# le sous-shell d'un cas (faux_docker_installer n'est appelé que là) : jamais au niveau de
# ce script, où elle masquerait le vrai docker pour la mise en place et la trap nettoyer.
faux_docker_installer() {
    docker() {
        printf '%s\n' "$*" >> "$FAUX_JOURNAL"
        case "$*" in
            "ps --all --format {{.State}}|{{.Image}}|{{.Label \"com.docker.compose.service\"}}|{{.Names}}")
                if [ "$FAUX_CODE" -ne 0 ]; then echo "Cannot connect to the Docker daemon (faux docker)" >&2; return "$FAUX_CODE"; fi
                cat "$FAUX_SORTIE" ;;
            # Forme d'origine de la garde (fe162504), pour la seule preuve de mutation (O) :
            # première colonne des lignes dont la troisième vaut le service demandé.
            "ps --all --filter label=com.docker.compose.service="*" --format {{.State}}")
                if [ "$FAUX_CODE" -ne 0 ]; then echo "Cannot connect to the Docker daemon (faux docker)" >&2; return "$FAUX_CODE"; fi
                local s=${4#label=com.docker.compose.service=}
                awk -F'|' -v s="$s" '$3 == s { print $1 }' "$FAUX_SORTIE" ;;
            *)
                echo "FAUX DOCKER : appel inattendu : $*" >&2
                printf 'INATTENDU %s\n' "$*" >> "$FAUX_JOURNAL"
                return 97 ;;
        esac
    }
    export -f docker
}
# Motif présent dans la sortie de la garde pour chaque classe de verdict (AC 6).
motif_de_classe() {
    case "$1" in
        ZERO) grep -qF 'aucun conteneur du service' ;;
        SERVICE) grep -qE '\(service « [^»]* »\) est « ' ;;
        FILET) grep -qF 'image Kesh' ;;
        ILLISIBLE) grep -qF 'ligne de docker ps illisible' ;;
        PASSE) grep -qF 'recrée la base' ;;
    esac
}
# cas <id> <libellé> <classe> <sortie du faux, lignes séparées par \n> [service réglé] [code du faux] [état refusé]
cas() {
    local id=$1 libelle=$2 classe=$3 contenu=$4 service=${5:-} code=${6:-0} etat=${7:-}
    local s=${service:-kesh-api} d="$W/garde/$id" sortie rc pb="" attendu="" m
    mkdir -p "$d"
    if [ -n "$contenu" ]; then printf '%b\n' "$contenu" > "$d/sortie"; else : > "$d/sortie"; fi
    : > "$d/journal"
    sortie=$(
        unset SAUVEGARDE_DOSSIER SAUVEGARDE_BASE SAUVEGARDE_RESEAU SAUVEGARDE_IMAGE SAUVEGARDE_SERVICE
        faux_docker_installer
        export FAUX_SORTIE="$d/sortie" FAUX_JOURNAL="$d/journal" FAUX_CODE="$code"
        if [ -n "$service" ]; then export SAUVEGARDE_SERVICE="$service"; fi
        SAUVEGARDE_DOSSIER="$W/garde/dossier" SAUVEGARDE_BASE=autre bash "$SCRIPTS/kesh-restore.sh" "$W/garde/source" 2>&1
    ); rc=$?
    [ "$rc" -ne 0 ] || pb="$pb code 0 ;"
    case "$classe" in
        ZERO) attendu="aucun conteneur du service « $s »" ;;
        SERVICE) attendu="(service « $s ») est « $etat »" ;;
        FILET) attendu="image Kesh" ;;
        ILLISIBLE) attendu="ligne de docker ps illisible" ;;
        PASSE) attendu="recrée la base" ;;
    esac
    if [ -n "$attendu" ] && ! grep -qF -- "$attendu" <<< "$sortie"; then pb="$pb motif « $attendu » absent ;"; fi
    for m in ZERO SERVICE FILET ILLISIBLE PASSE; do
        [ "$m" = "$classe" ] && continue
        if motif_de_classe "$m" <<< "$sortie"; then pb="$pb motif de la classe $m présent ;"; fi
    done
    if [ "$id" = S5 ] && ! grep -qF 'docker compose up --no-start' <<< "$sortie"; then pb="$pb « up --no-start » absent du message ;"; fi
    if [ "$classe" = ERREUR ] && ! grep -qF 'Cannot connect to the Docker daemon' <<< "$sortie"; then pb="$pb erreur du démon absente de la sortie ;"; fi
    if [ "$(wc -l < "$d/journal")" -ne 1 ] || [ "$(head -c 7 "$d/journal")" != "ps --al" ] || grep -q INATTENDU "$d/journal"; then
        pb="$pb journal du faux ≠ un seul « ps --all » ($(tr '\n' '/' < "$d/journal")) ;"
    fi
    [ ! -e "$W/garde/dossier/dump/.verrou" ] || pb="$pb verrou laissé ;"
    [ ! -e "$W/garde/dossier/avant-restauration" ] || pb="$pb avant-restauration/ créé ;"
    if [ -z "$pb" ]; then ok "$id $libelle → $classe"; else ko "$id $libelle → $classe :$pb sortie : $(tail -1 <<< "$sortie" | cut -c1-160)"; fi
}

echo "== 0. Garde de kesh-restore.sh contre un faux docker (aucun conteneur)"
mkdir -p "$W/garde/dossier" "$W/garde/source"
echo "fichier factice : le script n'en teste que la présence" > "$W/garde/dossier/kesh-restore.cnf"
printf 'CREATE DATABASE \x60kesh\x60;\n' | gzip > "$W/garde/source/kesh_pre_backup.sql.gz"
( cd "$W/garde/source" && sha256sum kesh_pre_backup.sql.gz > kesh_pre_backup.sql.gz.sha256 )
K='gcorbaz/kesh:0.13.0'; ARRETE="exited|$K|kesh-api|kesh-api"
EMPREINTE=$(printf 'a%.0s' $(seq 64))
cas S1  "service renommé, image locale"                    ZERO      "running|kesh-local:dev|kesh|kesh-kesh-1"
cas S2  "idem, réglé"                                      SERVICE   "running|kesh-local:dev|kesh|kesh-kesh-1" kesh 0 running
cas S3  "orphelin arrêté, renommé Kesh en marche"          FILET     "exited|gcorbaz/kesh:0.12.1|kesh-api|kesh-api\nrunning|$K|kesh|kesh-kesh-1"
cas S4  "réglé, orphelin kesh-api en marche"               FILET     "exited|$K|kesh|kesh-kesh-1\nrunning|gcorbaz/kesh:0.12.1|kesh-api|kesh-api" kesh
cas S5  "aucun conteneur"                                  ZERO      ""
cas S6  "created"                                          PASSE     "created|$K|kesh-api|kesh-api"
cas S7  "restarting"                                       SERVICE   "restarting|$K|kesh-api|kesh-api" "" 0 restarting
cas S8  "paused"                                           SERVICE   "paused|$K|kesh-api|kesh-api" "" 0 paused
cas S9  "hors compose (étiquette vide)"                    PASSE     "running|mariadb:10.11||kesh-recette-db\n$ARRETE"
cas S10 "ligne vide intercalée"                            PASSE     "$ARRETE\n\nrunning|mariadb:10.11||x"
cas S11 "ligne incomplète"                                 ILLISIBLE "$ARRETE\nrunning|mariadb:10.11"
cas S12 "cinq champs"                                      ILLISIBLE "$ARRETE\nrunning|mariadb:10.11|a|b|c"
cas S13 "deux projets, même service"                       SERVICE   "exited|$K|kesh-api|p1-kesh-api\nrunning|$K|kesh-api|p2-kesh-api" "" 0 running
cas S14 "image par empreinte, autre service"               FILET     "running|docker.io/gcorbaz/kesh@sha256:$EMPREINTE|autre|x\n$ARRETE"
cas S15 "image affichée par identifiant (angle mort)"      PASSE     "running|407fccb51e71|kesh|kesh-kesh-1\n$ARRETE"
cas S16 "image voisine non Kesh"                           PASSE     "running|gcorbaz/kesh-autre:1|autre|y\n$ARRETE"
cas S17 "démon injoignable"                                ERREUR    "" "" 1
cas S18 "#619 réussi : renommé, arrêté, réglé"             PASSE     "exited|$K|kesh|kesh-kesh-1" kesh
cas S19 "idem, orphelin kesh-api arrêté"                   PASSE     "exited|$K|kesh|kesh-kesh-1\nexited|gcorbaz/kesh:0.12.1|kesh-api|kesh-api" kesh
cas S20 "image Kesh d'un autre service, à l'arrêt"         PASSE     "exited|gcorbaz/kesh:0.12.1|ancien|ancien\n$ARRETE"
cas S21 "dead, image nue"                                  PASSE     "dead|gcorbaz/kesh|kesh-api|kesh-api"
cas S22 "#619 seul, non réglé, en marche"                  FILET     "running|gcorbaz/kesh:latest|kesh|kesh-kesh-1"
cas S23 "image nue d'un autre service, en marche"          FILET     "running|gcorbaz/kesh|autre|z\n$ARRETE"
if [ "${RECETTE_SECTION:-}" = 0 ]; then echo "  (section 0 seule : les sections réelles, 1 à 9, n'ont pas été jouées)"; verdict; fi
verifier "le vrai docker répond après la section 0" "$(type -t docker)" file

ROOTPW=$(openssl rand -hex 16)
KESHPW='Pa@ss#;w"0rd\x/ %q'          # @ # ; " \ / espace : guillemets, échappements
BKPPW=$(openssl rand -hex 32)
for n in "$NET" "$DB"; do case "$n" in *kesh-mariadb-dev*) echo "refus : $n"; exit 1;; esac; done
nettoyer() {
    ( cd "$W/kesh" 2>/dev/null && docker compose down --remove-orphans >/dev/null 2>&1 )
    docker rm -f "$DB" >/dev/null 2>&1; docker network rm "$NET" >/dev/null 2>&1
    docker run --rm -v "$W:/w" "$IMG" rm -rf /w/kesh /w/restaure >/dev/null 2>&1; rm -rf "$W"
}
trap nettoyer EXIT
sql()  { docker exec -i "$DB" mariadb -uroot -p"$ROOTPW" --default-character-set=utf8mb4 -N "$@"; }
# Empreinte de la base, par son CONTENU : schéma (CREATE TABLE : colonnes, index, clés étrangères, jeu de
# caractères) et lignes de toutes les tables de base, par mariadb-dump trié par clé primaire, sans date ni
# commentaire, haché. Non CHECKSUM TABLE : mesuré le 2026-10-09, CHECKSUM TABLE d'une table vivante diffère
# parfois de celle de la même table rechargée, lignes identiques — il lit la représentation stockée.
# Les vues sont exclues (la recette en crée une, invalide, pour simuler une base illisible).
tables_de_base() { sql -e "SELECT TABLE_NAME FROM information_schema.TABLES WHERE TABLE_SCHEMA = 'kesh' AND TABLE_TYPE = 'BASE TABLE' ORDER BY TABLE_NAME" 2>/dev/null; }
contenu() {
    local t; t=$(tables_de_base | tr '\n' ' ')
    [ -n "$t" ] || return 0
    # shellcheck disable=SC2086
    docker exec "$DB" mariadb-dump -uroot -p"$ROOTPW" --default-character-set=utf8mb4 \
        --skip-dump-date --skip-comments --order-by-primary --skip-extended-insert kesh $t 2>/dev/null
}
empreinte() {
    local t; t=$(tables_de_base | tr '\n' ',')
    [ -z "$t" ] && { echo absente; return; }
    { echo "$t"; contenu; } | sha256sum | cut -c1-16
}
detail() { contenu; }   # lignes de toutes les tables (diagnostic d'un écart d'empreinte)
tables() { sql -e "SELECT COUNT(*) FROM information_schema.TABLES WHERE TABLE_SCHEMA = 'kesh'" 2>/dev/null; }
NONASCII='Compte é € 😀'
hex_nonascii() { sql -e "SELECT HEX(name) FROM kesh.accounts WHERE number = '9998'" 2>/dev/null; }
compter() { sql -e "SELECT COUNT(*) FROM kesh.accounts" 2>/dev/null || echo absente; }
kesh_api() { ( cd "$W/kesh" && docker compose ps --status running --services 2>/dev/null | grep -cx kesh-api ); }
lancer() { SAUVEGARDE_DOSSIER="$W/kesh" SAUVEGARDE_RESEAU="$NET" bash "$@"; }
etat_kesh_api() { docker ps -a --filter "label=com.docker.compose.project=$NOM" --filter label=com.docker.compose.service=kesh-api --format '{{.State}}'; }
compose_factice() {  # $1 : commande du service kesh-api factice ; $2 : politique de redémarrage
    printf 'services:\n  kesh-api:\n    image: %s\n    command: %s\n    restart: "%s"\n' "$IMG" "$1" "$2" > "$W/kesh/docker-compose.yml"
    ( cd "$W/kesh" && docker compose up -d --force-recreate >/dev/null 2>&1 )
}
vue_cassee() { sql -e "CREATE TABLE kesh.t_casse (x INT); CREATE VIEW kesh.v_casse AS SELECT x FROM kesh.t_casse; DROP TABLE kesh.t_casse"; }
arreter() { ( cd "$W/kesh" && docker compose stop kesh-api >/dev/null 2>&1 ); }
demarrer() { ( cd "$W/kesh" && docker compose start kesh-api >/dev/null 2>&1 ); }
vides() { find "$W/kesh" -type f -empty 2>/dev/null | wc -l; }
listing() {  # contenu du lstlisting du manuel qui contient $1
    # Le manuel est coupé en chapitres (story 77-0) : on lit le texte assemblé.
    python3 -I "$RACINE/scripts/manuel-decoupe.py" assembler "$MANUEL" > "$W/manuel-assemble.tex" \
        || { echo "assemblage du manuel impossible" >&2; return 1; }
    python3 - "$W/manuel-assemble.tex" "$1" <<'PY'
import re, sys
t = open(sys.argv[1], encoding='utf-8').read()
b = [x for x in re.findall(r'\\begin\{lstlisting\}(?:\[[^\]]*\])?\n(.*?)\\end\{lstlisting\}', t, re.S) if sys.argv[2] in x]
assert len(b) == 1, (sys.argv[2], len(b)); sys.stdout.write(b[0])
PY
}
cnf() {  # fichier d'options écrit comme le manuel le dit : mot de passe décodé, entre guillemets, \" et \\ échappés
    local e; e=$(printf '%s' "$2" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g')
    listing '[client]' | python3 -c 'import sys
t=sys.stdin.read(); h,u,p=sys.argv[1:4]
t=t.replace("\"192.168.1.10\"","\"%s\""%h).replace("port = 3307","port = 3306").replace("\"kesh_backup\"","\"%s\""%u)
sys.stdout.write(t.replace("\"<mot de passe en clair, décodé>\"","\"%s\""%p))' "$DB" "$1" "$e"
}

echo "== Mise en place (réseau, base, comptes du manuel, schéma Kesh, seed)"
docker network create "$NET" >/dev/null
docker run -d --name "$DB" --network "$NET" -p 127.0.0.1::3306 -e MARIADB_ROOT_PASSWORD="$ROOTPW" "$IMG" >/dev/null
for _ in $(seq 120); do
    [ "$(docker logs "$DB" 2>&1 | grep -c 'ready for connections')" -ge 2 ] && sql -e 'SELECT 1' >/dev/null 2>&1 && break; sleep 1
done
PORT=$(docker port "$DB" 3306/tcp | head -1 | sed 's/.*://')
# Compte Kesh : les lignes de l'« Initialisation manuelle de la base », placeholders remplacés.
listing "CREATE USER 'kesh'@'%'" | sed -n '/^CREATE DATABASE/,/^FLUSH/p' \
  | python3 -c 'import sys; pw=sys.argv[1].replace("\\","\\\\").replace("'"'"'","\\'"'"'"); sys.stdout.write(sys.stdin.read().replace("<sortie de openssl rand -hex 32>", pw))' "$KESHPW" | sql
listing "TO 'kesh_backup'" | sed "s#<sortie de openssl rand -hex 32>#$BKPPW#" | sql
sql -e "SHOW GRANTS FOR 'kesh_backup'@'%'" | sed 's/^/  /'
ENC=$(python3 -c 'import urllib.parse,sys;print(urllib.parse.quote(sys.argv[1],safe=""))' "$KESHPW")
( cd "$RACINE" && DATABASE_URL="mysql://kesh:$ENC@127.0.0.1:$PORT/kesh" sqlx migrate run --source crates/kesh-db/migrations >/dev/null ) && ok "schéma Kesh (compte Kesh, mot de passe à \" et \\)" || ko "migrations"
sql kesh < "$RACINE/scripts/seed-dev-db.sql"
mkdir -p "$W/kesh" "$W/restaure"
cnf kesh_backup "$BKPPW" > "$W/kesh/kesh-dump.cnf"; cnf kesh "$KESHPW" > "$W/kesh/kesh-restore.cnf"
docker run --rm -v "$W/kesh:/k" "$IMG" sh -c 'chown root:root /k/kesh-dump.cnf /k/kesh-restore.cnf && chmod 600 /k/kesh-dump.cnf /k/kesh-restore.cnf'
compose_factice '["sleep", "infinity"]' "no"; verifier "kesh-api factice en marche" "$(kesh_api)" 1
sql -e "INSERT INTO kesh.accounts (company_id, number, name, account_type) SELECT company_id, '9998', '$NONASCII', account_type FROM kesh.accounts ORDER BY id LIMIT 1"
HEXA=$(printf '%s' "$NONASCII" | od -An -tx1 | tr -d ' \n' | tr a-f A-F)
verifier "ligne non ASCII écrite telle quelle (« $NONASCII »)" "$(hex_nonascii)" "$HEXA"
A=$(empreinte); detail > "$W/A.detail"; NA=$(compter); NT=$(tables); echo "  état A : $NT tables, empreinte $A, $NA comptes"

echo "== 1. Dump"
verifier "le vrai docker répond (montage de la section 1)" "$(type -t docker)" file
lancer "$SCRIPTS/kesh-dump.sh" && ok "kesh-dump.sh sort en 0" || ko "kesh-dump.sh"
( cd "$W/kesh/dump" && sha256sum -c --quiet kesh_pre_backup.sql.gz.sha256 ) && ok "empreinte vérifiée" || ko "empreinte"
verifier "droits de dump/" "$(stat -c %a "$W/kesh/dump")" 700
verifier "droits du dump" "$(stat -c %a "$W/kesh/dump/kesh_pre_backup.sql.gz")" 600
verifier "droits de l'empreinte" "$(stat -c %a "$W/kesh/dump/kesh_pre_backup.sql.gz.sha256")" 600
# shellcheck disable=SC2010 # compte des résidus `.tmp` / `.verrou` par motif sur `ls -A` (fichiers cachés compris) ; noms fixes, sans caractère exotique
verifier ".tmp et verrou restants" "$(ls -A "$W/kesh/dump" | grep -cE '\.tmp$|^\.verrou$')" 0
verifier "tables dans le dump" "$(gzip -dc "$W/kesh/dump/kesh_pre_backup.sql.gz" | grep -c '^CREATE TABLE')" "$NT"
cp -a "$W/kesh/dump" "$W/restaure/dump"      # « Restaurer dans un nouveau dossier » : l'état A
H=$(sha256sum "$W/kesh/dump/kesh_pre_backup.sql.gz" | cut -d' ' -f1)

echo "== 1-bis. --defaults-extra-file placé après une autre option : refusé"
docker run --rm --network "$NET" -v "$W/kesh/kesh-dump.cnf:/etc/x.cnf:ro" "$IMG" mariadb-dump --single-transaction --defaults-extra-file=/etc/x.cnf --databases kesh >/dev/null 2>&1
verifier "code de sortie" "$?" 7

echo "== 2. Dump raté (réseau absent, mot de passe faux, base vide, verrou pris) : la copie de la veille reste, aucun fichier laissé"
SAUVEGARDE_DOSSIER="$W/kesh" SAUVEGARDE_RESEAU=$NOM-absent bash "$SCRIPTS/kesh-dump.sh" >/dev/null 2>&1 && ko "dump raté sorti en 0" || ok "réseau absent : sortie non nulle"
docker run --rm -v "$W/kesh:/k" "$IMG" sh -c 'cp -p /k/kesh-dump.cnf /k/kesh-dump.cnf.vrai && sed -i "s/^password = .*/password = \"faux\"/" /k/kesh-dump.cnf'
lancer "$SCRIPTS/kesh-dump.sh" >/dev/null 2>&1 && ko "dump raté sorti en 0" || ok "mot de passe faux : sortie non nulle"
docker run --rm -v "$W/kesh:/k" "$IMG" sh -c 'mv /k/kesh-dump.cnf.vrai /k/kesh-dump.cnf'
sql -e "CREATE DATABASE vide; GRANT SELECT ON vide.* TO 'kesh_backup'@'%'"
SORTIE=$(SAUVEGARDE_BASE=vide lancer "$SCRIPTS/kesh-dump.sh" 2>&1) && ko "dump d'une base vide sorti en 0" || ok "base sans table : refusée ($(echo "$SORTIE" | tail -1))"
mkdir "$W/kesh/dump/.verrou"
SORTIE=$(lancer "$SCRIPTS/kesh-dump.sh" 2>&1) && ko "dump sous verrou sorti en 0" || ok "verrou pris : refusé ($(echo "$SORTIE" | tail -1))"
rmdir "$W/kesh/dump/.verrou"
verifier "dump de la veille intact" "$(sha256sum "$W/kesh/dump/kesh_pre_backup.sql.gz" | cut -d' ' -f1)" "$H"
# shellcheck disable=SC2010 # compte des résidus `.tmp` / `.verrou` par motif sur `ls -A` (fichiers cachés compris) ; noms fixes, sans caractère exotique
verifier ".tmp restants" "$(ls -A "$W/kesh/dump" | grep -c '\.tmp$')" 0
verifier "fichiers vides" "$(vides)" 0

echo "== 3. Dump vivant B, puis base modifiée C"
sql -e "SET FOREIGN_KEY_CHECKS=0; DELETE FROM kesh.accounts WHERE id % 2 = 0 AND number <> '9998'"
lancer "$SCRIPTS/kesh-dump.sh" >/dev/null && ok "dump vivant B ($(compter) comptes)"
B=$(empreinte)
sql -e "SET FOREIGN_KEY_CHECKS=0; DELETE FROM kesh.accounts WHERE number <> '9998' ORDER BY id LIMIT 1"
C=$(empreinte); echo "  état C : $(compter) comptes, empreinte $C"

echo "== 4. Refus avant toute écriture"
SORTIE=$(lancer "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" 2>&1) && ko "Kesh en marche : sorti en 0" || { echo "$SORTIE" | grep -qF "(service « kesh-api ») est « running »" && ok "Kesh en marche → refus ($(echo "$SORTIE" | tail -1 | cut -c1-80)…)" || ko "refus, mais pas sur l'état running : $(echo "$SORTIE" | tail -1)"; }
compose_factice '["sh", "-c", "exit 1"]' "always"
# L'état alterne running / restarting à chaque redémarrage ; le délai entre deux redémarrages double à
# chaque fois : attendre trois lectures « restarting » consécutives (0,5 s d'écart) avant de lancer.
STABLE=0; for _ in $(seq 80); do if [ "$(etat_kesh_api)" = restarting ]; then STABLE=$((STABLE+1)); [ $STABLE -ge 3 ] && break; else STABLE=0; fi; sleep 0.5; done
verifier "kesh-api factice en boucle de redémarrage (3 lectures stables)" "$STABLE" 3
SORTIE=$(lancer "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" 2>&1) && ko "Kesh « restarting » : sorti en 0" || { echo "$SORTIE" | grep -qF "(service « kesh-api ») est « restarting »" && ok "Kesh « restarting » → refus ($(echo "$SORTIE" | tail -1 | cut -c1-70)…)" || ko "refus, mais pas sur l'état restarting : $(echo "$SORTIE" | tail -1)"; }
compose_factice '["sleep", "infinity"]' "no"; ( cd "$W/kesh" && docker compose pause kesh-api >/dev/null 2>&1 )
verifier "kesh-api factice en pause" "$(etat_kesh_api)" paused
SORTIE=$(lancer "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" 2>&1) && ko "Kesh « paused » : sorti en 0" || { echo "$SORTIE" | grep -qF "(service « kesh-api ») est « paused »" && ok "Kesh « paused » → refus ($(echo "$SORTIE" | tail -1 | cut -c1-70)…)" || ko "refus, mais pas sur l'état paused : $(echo "$SORTIE" | tail -1)"; }
( cd "$W/kesh" && docker compose unpause kesh-api >/dev/null 2>&1 )
arreter; verifier "kesh-api arrêté par l'exploitant (factice)" "$(etat_kesh_api)" exited
mkdir "$W/kesh/dump/.verrou"
SORTIE=$(lancer "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" 2>&1) && ko "verrou d'une autre restauration : sorti en 0" || ok "verrou déjà pris (autre restauration) → refus"
rmdir "$W/kesh/dump/.verrou"
SORTIE=$(SAUVEGARDE_BASE=autre lancer "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" 2>&1) && ko "nom de base ≠ : sorti en 0" || ok "nom de base du dump ≠ SAUVEGARDE_BASE → refus ($(echo "$SORTIE" | tail -1))"
mkdir -p "$W/faux"; cp "$W/restaure/dump/kesh_pre_backup.sql.gz" "$W/faux/"
echo "$(printf '0%.0s' $(seq 64))  kesh_pre_backup.sql.gz" > "$W/faux/kesh_pre_backup.sql.gz.sha256"
lancer "$SCRIPTS/kesh-restore.sh" "$W/faux" >/dev/null 2>&1 && ko "empreinte fausse sortie en 0" || ok "empreinte fausse : refus"
head -c 4000 "$W/restaure/dump/kesh_pre_backup.sql.gz" > "$W/faux/kesh_pre_backup.sql.gz"; ( cd "$W/faux" && sha256sum kesh_pre_backup.sql.gz > kesh_pre_backup.sql.gz.sha256 )
lancer "$SCRIPTS/kesh-restore.sh" "$W/faux" >/dev/null 2>&1 && ko "archive tronquée sortie en 0" || ok "archive tronquée : refus"
lancer "$SCRIPTS/kesh-restore.sh" "$W/inexistant" >/dev/null 2>&1 && ko "dossier inexistant sorti en 0" || ok "dossier inexistant : refus"
SAUVEGARDE_DOSSIER="$W/kesh" SAUVEGARDE_RESEAU=$NOM-absent bash "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" >/dev/null 2>&1 && ko "serveur injoignable sorti en 0" || ok "serveur injoignable (sonde) : refus"
verifier "base inchangée (aucun DROP)" "$(empreinte)" "$C"
verifier "aucun dump de sécurité pris" "$(ls "$W/kesh/avant-restauration" 2>/dev/null | wc -l)" 0
# shellcheck disable=SC2010 # compte des résidus `.tmp` / `.verrou` par motif sur `ls -A` (fichiers cachés compris) ; noms fixes, sans caractère exotique
verifier "verrou libéré" "$(ls -A "$W/kesh/dump" | grep -c '^\.verrou$')" 0

echo "== 5. Contrôle négatif : rechargement par le compte de sauvegarde (kesh-dump.cnf à la place de kesh-restore.cnf)"
docker run --rm -v "$W/kesh:/k" "$IMG" sh -c 'cp -p /k/kesh-restore.cnf /k/kesh-restore.cnf.vrai && cp -p /k/kesh-dump.cnf /k/kesh-restore.cnf'
SORTIE=$(lancer "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" 2>&1); RC=$?
docker run --rm -v "$W/kesh:/k" "$IMG" sh -c 'mv /k/kesh-restore.cnf.vrai /k/kesh-restore.cnf'
[ $RC -ne 0 ] && ok "sortie non nulle ($RC)" || ko "contrôle négatif sorti en 0"
echo "$SORTIE" | grep -q "ERROR 1044 .* to database 'kesh'" && ok "refus de privilège : $(echo "$SORTIE" | grep -m1 'ERROR 1044')" || ko "ERROR 1044 attendu"
verifier "base intacte" "$(empreinte)" "$C"
# shellcheck disable=SC2010 # compte des résidus `.tmp` / `.verrou` par motif sur `ls -A` (fichiers cachés compris) ; noms fixes, sans caractère exotique
verifier "verrou libéré" "$(ls -A "$W/kesh/dump" | grep -c '^\.verrou$')" 0
docker run --rm -v "$W/kesh:/k" "$IMG" rm -rf /k/avant-restauration

echo "== 5-bis. Dump de sécurité impossible, base présente avec tables (base illisible : vue invalide) : rien n'est rechargé"
vue_cassee
SORTIE=$(lancer "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" 2>&1); RC=$?
[ $RC -ne 0 ] && ok "sortie non nulle ($RC)" || ko "sorti en 0"
echo "$SORTIE" | grep -q "ÉCHEC — dump de sécurité impossible alors que la base kesh porte" && ok "échec dit : $(echo "$SORTIE" | grep -m1 'ÉCHEC' | cut -c1-120)…" || ko "message d'échec absent"
verifier "base intacte (tables de base, aucun DROP)" "$(empreinte)" "$C"
verifier "aucun fichier dans avant-restauration/" "$(find "$W/kesh/avant-restauration" -type f 2>/dev/null | wc -l)" 0
# shellcheck disable=SC2010 # compte des résidus `.tmp` / `.verrou` par motif sur `ls -A` (fichiers cachés compris) ; noms fixes, sans caractère exotique
verifier "verrou libéré" "$(ls -A "$W/kesh/dump" | grep -c '^\.verrou$')" 0
sql -e "DROP VIEW kesh.v_casse"

echo "== 6. Dump nocturne lancé pendant une restauration : bloqué par le verrou"
( cd "$W/restaure" && lancer "$SCRIPTS/kesh-restore.sh" dump > "$W/restore-6.log" 2>&1; echo $? > "$W/restore-6.rc" ) &
for _ in $(seq 200); do [ -d "$W/kesh/dump/.verrou" ] && break; sleep 0.05; done
SORTIE=$(lancer "$SCRIPTS/kesh-dump.sh" 2>&1) && ko "dump pendant la restauration : sorti en 0" || ok "dump pendant la restauration → refusé ($(echo "$SORTIE" | tail -1 | cut -c1-90)…)"
wait
verifier "restauration par CHEMIN RELATIF : code de sortie" "$(cat "$W/restore-6.rc")" 0
sed 's/^/  | /' "$W/restore-6.log"
verifier "base = dump RESTAURÉ (A), toutes tables" "$(empreinte)" "$A"
[ "$(empreinte)" = "$A" ] || { echo "  écart avec A, table par table :"; detail | diff "$W/A.detail" - | head -20 | sed 's/^/    /'; }
[ "$(empreinte)" != "$B" ] && ok "base ≠ dump vivant (B)" || ko "le dump vivant a été rechargé"
verifier "ligne non ASCII rechargée telle quelle" "$(hex_nonascii)" "$HEXA"
SECU1=$(sed -n 's/.*dump de sécurité de la base courante : //p' "$W/restore-6.log")
[ -n "$SECU1" ] && ok "dump de sécurité : ${SECU1#$W/}" || ko "dump de sécurité non annoncé"
verifier "droits du dossier de sécurité" "$(stat -c %a "$SECU1")" 700
verifier "droits du dump de sécurité" "$(stat -c %a "$SECU1/kesh_pre_backup.sql.gz")" 600
( cd "$SECU1" && sha256sum -c --quiet kesh_pre_backup.sql.gz.sha256 ) && ok "empreinte du dump de sécurité" || ko "empreinte du dump de sécurité"
# shellcheck disable=SC2010 # compte des résidus `.tmp` / `.verrou` par motif sur `ls -A` (fichiers cachés compris) ; noms fixes, sans caractère exotique
verifier "verrou libéré" "$(ls -A "$W/kesh/dump" | grep -c '^\.verrou$')" 0
verifier "kesh-api non redémarré par le script" "$(kesh_api)" 0

echo "== 7. Reprise après un rechargement interrompu (base à moitié rechargée)"
sql -e "SET FOREIGN_KEY_CHECKS=0; DROP TABLE kesh.accounts, kesh.journal_entries"
echo "  base à moitié rechargée : $(tables) tables"
lancer "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" >/dev/null 2>&1; verifier "« terminer » (même dossier) : code" "$?" 0
verifier "« terminer » : base = A, toutes tables" "$(empreinte)" "$A"
lancer "$SCRIPTS/kesh-restore.sh" "$SECU1" >/dev/null 2>&1; verifier "« revenir » (dump de sécurité du 1er passage) : code" "$?" 0
verifier "« revenir » : base = état C d'avant la restauration" "$(empreinte)" "$C"

echo "== 7-bis. Interruption réelle (SIGTERM pendant la restauration) : verrou libéré, puis « terminer »"
SAUVEGARDE_DOSSIER="$W/kesh" SAUVEGARDE_RESEAU="$NET" bash "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" > "$W/restore-sig.log" 2>&1 &
PID=$!   # le processus du script lui-même (non un sous-shell)
for _ in $(seq 200); do [ -d "$W/kesh/dump/.verrou" ] && break; sleep 0.05; done
kill -TERM $PID; wait $PID; RC=$?
[ $RC -ne 0 ] && ok "interrompu : sortie non nulle ($RC)" || ko "interrompu : sorti en 0"
# shellcheck disable=SC2010 # compte des résidus `.tmp` / `.verrou` par motif sur `ls -A` (fichiers cachés compris) ; noms fixes, sans caractère exotique
verifier "verrou libéré après le signal" "$(ls -A "$W/kesh/dump" | grep -c '^\.verrou$')" 0
lancer "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" >/dev/null 2>&1; verifier "« terminer » après le signal : code" "$?" 0
verifier "« terminer » après le signal : base = A" "$(empreinte)" "$A"

echo "== 7-quater. Deux passages qui échouent à l'étape 6 : « revenir » cite le dossier du PREMIER passage"
# Dump intègre (empreinte, gzip, une seule base) qui échoue au milieu du rechargement.
mkdir -p "$W/casse"
gzip -dc "$W/restaure/dump/kesh_pre_backup.sql.gz" \
    | awk '/^CREATE TABLE/ { n++; if (n == 20) print "SELECT * FROM table_absente_recette;" } { print }' \
    | gzip > "$W/casse/kesh_pre_backup.sql.gz"
( cd "$W/casse" && sha256sum kesh_pre_backup.sql.gz > kesh_pre_backup.sql.gz.sha256 )
lancer "$SCRIPTS/kesh-restore.sh" "$W/casse" > "$W/casse-1.log" 2>&1 && ko "1er passage sorti en 0" || ok "1er passage : échec du rechargement"
X1=$(sed -n 's/.*dump de sécurité de la base courante : //p' "$W/casse-1.log")
[ -n "$X1" ] && ok "1er passage : dump de sécurité ${X1#$W/}" || ko "1er passage : dump de sécurité non annoncé"
sleep 1   # horodatage à la seconde : deux passages distincts
echo "  base à moitié rechargée : $(tables) tables"
lancer "$SCRIPTS/kesh-restore.sh" "$W/casse" > "$W/casse-2.log" 2>&1 && ko "2e passage sorti en 0" || ok "2e passage : échec du rechargement"
X2=$(sed -n 's/.*dump de sécurité de la base courante : //p' "$W/casse-2.log")
[ -n "$X2" ] && [ "$X2" != "$X1" ] && ok "2e passage : nouveau dump de sécurité ${X2#$W/}" || ko "2e passage : dump de sécurité attendu, distinct du premier"
sed -n '/ÉCHEC du rechargement/,$p' "$W/casse-2.log" | sed 's/^/  | /'
L1=$(grep -nxF "      $X1" "$W/casse-2.log" | cut -d: -f1); L2=$(grep -nxF "      $X2" "$W/casse-2.log" | cut -d: -f1)
[ -n "$L1" ] && [ -n "$L2" ] && [ "$L1" -lt "$L2" ] && ok "message du 2e passage : dossier du 1er listé, avant celui du 2e" || ko "message du 2e passage : dossiers ${X1#$W/} puis ${X2#$W/} attendus dans la liste ($L1, $L2)"
grep -q "revenir  : relancez-le sur le PLUS ANCIEN dossier de avant-restauration/ pris depuis le début de cette restauration" "$W/casse-2.log" && ok "« revenir » : le plus ancien depuis le début de la restauration" || ko "« revenir » : consigne attendue"
grep "revenir" "$W/casse-2.log" | grep -qF "$X2" && ko "« revenir » désigne le dossier du 2e passage" || ok "« revenir » ne désigne pas le dossier du 2e passage"
grep -qF "ce passage : $X2" "$W/casse-2.log" && ok "dossier du 2e passage rappelé pour information" || ko "dossier du passage en cours non rappelé"
# shellcheck disable=SC2010 # compte des résidus `.tmp` / `.verrou` par motif sur `ls -A` (fichiers cachés compris) ; noms fixes, sans caractère exotique
verifier "verrou libéré" "$(ls -A "$W/kesh/dump" | grep -c '^\.verrou$')" 0
lancer "$SCRIPTS/kesh-restore.sh" "$X1" >/dev/null 2>&1; verifier "« revenir » sur le dossier du 1er passage : code" "$?" 0
verifier "« revenir » : base = A, l'état d'avant les deux passages" "$(empreinte)" "$A"

echo "== 7-ter. Base présente mais VIDE (aucune table) : rien à protéger, rechargement"
sql -e "DROP DATABASE kesh; CREATE DATABASE kesh CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci"
SORTIE=$(lancer "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" 2>&1); RC=$?
verifier "code de sortie" "$RC" 0
echo "$SORTIE" | grep -q "existe mais ne porte aucune table" && ok "base vide dite" || ko "message « aucune table » attendu"
verifier "base rechargée (A)" "$(empreinte)" "$A"

echo "== 8. Base absente : pas de dump de sécurité, le rechargement continue"
sql -e "DROP DATABASE kesh"
SORTIE=$(lancer "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" 2>&1); RC=$?
verifier "code de sortie" "$RC" 0
echo "$SORTIE" | grep -q "la base kesh n'existe pas sur le serveur" && ok "absence dite" || ko "message d'absence attendu"
verifier "base rechargée (A), toutes tables" "$(empreinte)" "$A"
verifier "ligne non ASCII rechargée telle quelle" "$(hex_nonascii)" "$HEXA"

echo "== 9. Base présente mais illisible : refus, puis la procédure du manuel (DROP par le compte Kesh, puis rechargement)"
vue_cassee
lancer "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" >/dev/null 2>&1 && ko "base illisible : sorti en 0" || ok "base illisible : refus"
listing "DROP DATABASE <base>" | sed -e "s#--network frontend#--network $NET#" -e "s#/volume1/docker/kesh#$W/kesh#g" -e "s#<base>#kesh#" > "$W/drop.run"
bash "$W/drop.run" && ok "commande du manuel exécutée (DROP DATABASE kesh, compte Kesh)" || ko "commande DROP du manuel"
verifier "base supprimée" "$(empreinte)" absente
lancer "$SCRIPTS/kesh-restore.sh" "$W/restaure/dump" >/dev/null 2>&1; verifier "rechargement ensuite : code" "$?" 0
verifier "base rechargée (A)" "$(empreinte)" "$A"
demarrer; verifier "kesh-api redémarré par l'exploitant (factice)" "$(kesh_api)" 1

verdict
